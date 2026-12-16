//! The window thread waits only during the initial join. Bounded queues
//! disconnect slow receivers rather than silently dropping world edits.
use super::{
    Garden,
    api::{ClaimRequest, Command, GardenClient, Update},
};
use connectrpc::{
    client::{ClientConfig, HttpClient},
    rustls,
};
use std::{sync::mpsc, time::Duration};
use tokio::sync::mpsc as channel;

pub struct Stream {
    pub commands: channel::Sender<Command>,
    pub updates: mpsc::Receiver<Result<Update, String>>,
}

impl Garden {
    pub(super) fn open(&self, invitation: String) -> Result<(Stream, bool, Update), String> {
        let (commands, outbound) = channel::channel(180);
        let (inbound, updates) = mpsc::sync_channel(2048);
        let (ready, start) = mpsc::sync_channel(1);
        let garden = self.clone();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        std::thread::Builder::new()
            .name("windkiln-garden".into())
            .spawn(move || {
                if let Err(message) =
                    runtime.block_on(garden.run(invitation, &ready, outbound, &inbound))
                {
                    // Exactly one channel still has a reader after the initial join.
                    if ready.try_send(Err(message.clone())).is_err() {
                        let _ = inbound.try_send(Err(message));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let (visitor, initial) = start.recv().map_err(|_| "Garden worker stopped")??;
        Ok((Stream { commands, updates }, visitor, initial))
    }

    fn http(&self) -> HttpClient {
        if self.origin.scheme_str() == Some("http") {
            return HttpClient::plaintext_http2_only();
        }
        let roots =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let config = rustls::ClientConfig::builder_with_provider(
            rustls::crypto::aws_lc_rs::default_provider().into(),
        )
        .with_safe_default_protocol_versions()
        .expect("AWS-LC supports TLS 1.2 and 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
        HttpClient::with_tls(config.into())
    }

    async fn run(
        self,
        invitation: String,
        ready: &mpsc::SyncSender<Result<(bool, Update), String>>,
        mut outbound: channel::Receiver<Command>,
        inbound: &mpsc::SyncSender<Result<Update, String>>,
    ) -> Result<(), String> {
        let http = self.http();
        let config = ClientConfig::new(self.origin);
        let login = GardenClient::new(http.clone(), config.clone());
        let connect = async {
            let identity = login
                .claim(ClaimRequest {
                    label: "Windkiln desktop".into(),
                    invitation,
                    ..Default::default()
                })
                .await
                .map_err(|e| format!("Invitation failed ({:?})", e.code))?
                .into_owned();
            let auth =
                config.with_default_header("authorization", format!("Bearer {}", identity.token));
            let client = GardenClient::new(http, auth);
            let mut stream = client.play().await.map_err(rpc)?;
            stream
                .send(Command {
                    world_id: self.world,
                    ..Default::default()
                })
                .await
                .map_err(rpc)?;
            let hello = stream
                .message::<Update>()
                .await
                .map_err(rpc)?
                .ok_or("No garden snapshot")?
                .to_owned_message();
            Ok::<_, String>((identity.role == "visitor", hello, stream))
        };
        let (visitor, hello, stream) = tokio::time::timeout(Duration::from_secs(15), connect)
            .await
            .map_err(|_| "Garden connection timed out")??;
        ready
            .send(Ok((visitor, hello)))
            .map_err(|_| "Join canceled")?;
        let (mut sender, mut receiver) = stream.into_split();
        let write = async {
            while let Some(frame) = outbound.recv().await {
                sender.send(frame).await.map_err(rpc)?;
            }
            Ok(())
        };
        let read = async {
            while let Some(update) = receiver.message::<Update>().await.map_err(rpc)? {
                inbound
                    .try_send(Ok(update.to_owned_message()))
                    .map_err(|_| "World updates fell behind")?;
            }
            Err("The host closed the game".into())
        };
        tokio::select! {
            result = write => result,
            result = read => result,
        }
    }
}

fn rpc(error: connectrpc::ConnectError) -> String {
    format!("Garden stream failed ({:?})", error.code)
}
