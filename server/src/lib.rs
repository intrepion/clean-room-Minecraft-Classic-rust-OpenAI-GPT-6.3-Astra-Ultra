//! Private group server. All persistence and authorization decisions pass
//! through one SQLite connection. CPU and DB work stay off Tokio workers.
use connectrpc::{ConnectError as Error, RequestContext, Response, ServiceRequest, ServiceResult};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

mod play;
mod score;
mod voice;
mod world;
pub mod proto {
    connectrpc::include_generated!();
}
use api::*;
pub use proto::windkiln::v1 as api;

type Outcome<T> = Result<T, Error>;
type Key = [u8; 32];

fn fresh() -> Outcome<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| Error::internal("Random generator unavailable"))?;
    Ok(hex::encode(bytes))
}

fn digest(token: &str) -> Key {
    Sha256::digest(token.as_bytes()).into()
}

fn denied() -> Error {
    Error::unauthenticated("A valid invitation or device session is required")
}

fn storage(_: rusqlite::Error) -> Error {
    Error::internal("Database operation failed")
}

#[derive(Clone)]
pub struct Server {
    db: Arc<Mutex<Connection>>,
    active: Arc<Mutex<std::collections::BTreeMap<i64, Update>>>,
    voice: Option<Arc<voice::Voice>>,
    events: tokio::sync::broadcast::Sender<Update>,
    capacity: Arc<tokio::sync::Semaphore>,
}

impl Server {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > 1 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        db.execute_batch(include_str!("schema.sql"))?;
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
            active: Default::default(),
            voice: None,
            events: tokio::sync::broadcast::channel(512).0,
            capacity: Arc::new(tokio::sync::Semaphore::new(16)),
        })
    }

    pub fn router(self) -> axum::Router {
        self.router_with_origin(None)
    }

    pub fn router_with_origin(self, origin: Option<axum::http::HeaderValue>) -> axum::Router {
        use axum::http::{Method, header};
        let mut ws =
            connectrpc::websocket::WebSocketConfig::new().with_allowed_headers(["authorization"]);
        if let Some(value) = origin.as_ref().and_then(|v| v.to_str().ok()) {
            ws = ws.with_allowed_origins([value]);
        }
        let rpc = connectrpc::Router::new()
            .add_service(Arc::new(self))
            .into_axum_service()
            .with_limits(
                connectrpc::Limits::default()
                    .with_max_request_body_size(1_200_000)
                    .with_max_message_size(1_200_000),
            )
            .with_websocket(ws);
        let app = axum::Router::new()
            .route("/health", axum::routing::get(|| async { "OK" }))
            .fallback_service(rpc);
        if let Some(value) = origin {
            app.layer(
                tower_http::cors::CorsLayer::new()
                    .allow_origin(value)
                    .allow_methods([Method::POST, Method::OPTIONS])
                    .allow_headers([
                        header::CONTENT_TYPE,
                        header::AUTHORIZATION,
                        header::HeaderName::from_static("connect-protocol-version"),
                    ]),
            )
        } else {
            app
        }
    }

    async fn transaction<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Transaction<'_>) -> Outcome<T> + Send + 'static,
    ) -> Outcome<T> {
        self.commit(move |tx| Ok((f(tx)?, None))).await
    }

    // Send under the same lock as commit. Subscribers observe only durable
    // edits in revision order, including when an RPC is cancelled mid-write.
    async fn commit<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Transaction<'_>) -> Outcome<(T, Option<Update>)> + Send + 'static,
    ) -> Outcome<T> {
        let db = self.db.clone();
        let events = self.events.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = db
                .lock()
                .map_err(|_| Error::unavailable("Writer unavailable"))?;
            let tx = db
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(storage)?;
            let (res, event) = f(&tx)?;
            tx.commit().map_err(storage)?;
            if let Some(event) = event {
                let _ = events.send(event);
            }
            Ok(res)
        })
        .await
        .map_err(|_| Error::internal("Database worker stopped"))?
    }

    /// Operator-only bootstrap, intentionally absent from the remote API.
    pub async fn owner_invitation(&self) -> Outcome<String> {
        self.transaction(|tx| invite(tx, "owner", None, None)).await
    }
}

fn invite(
    tx: &Transaction<'_>,
    role: &str,
    user: Option<i64>,
    issued_by: Option<i64>,
) -> Outcome<String> {
    let ticket = fresh()?;
    tx.execute("INSERT INTO invitations(digest,role,user_id,issued_by,expires) VALUES(?,?,?,?,unixepoch()+86400)",
        params![digest(&ticket),role,user,issued_by]).map_err(storage)?;
    Ok(ticket)
}

struct Identity {
    user: i64,
    device: i64,
    role: String,
}

fn bearer(ctx: &RequestContext) -> Outcome<Key> {
    let token = ctx
        .header("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .filter(|s| s.len() == 64)
        .ok_or_else(denied)?;
    Ok(digest(token))
}

fn identity(tx: &Transaction<'_>, key: Key) -> Outcome<Identity> {
    tx.query_row("SELECT user_id,devices.id,role FROM devices JOIN users ON users.id=devices.user_id WHERE devices.digest=? AND devices.expires>unixepoch()",
        [key], |r|Ok(Identity {user:r.get(0)?,device:r.get(1)?,role:r.get(2)?})).optional().map_err(storage)?.ok_or_else(denied)
}

fn forbidden() -> Error {
    Error::permission_denied("Your group role does not permit this action")
}

impl Server {
    async fn authenticated<T: Send + 'static>(
        &self,
        ctx: &RequestContext,
        op: impl FnOnce(&Transaction<'_>, Identity) -> Outcome<T> + Send + 'static,
    ) -> ServiceResult<T> {
        let key = bearer(ctx)?;
        let result = self
            .transaction(move |tx| op(tx, identity(tx, key)?))
            .await?;
        Response::ok(result)
    }
}

// The generated service accepts owned messages or borrowed views. The public
// handlers always return owned values so they can cross the SQLite boundary.
#[allow(refining_impl_trait)]
impl Garden for Server {
    async fn voice(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, VoiceRequest>,
    ) -> ServiceResult<VoiceGrant> {
        let world = r.world_id.to_owned();
        let host = self.clone();
        self.authenticated(&ctx, move |_, me| {
            let voice = host
                .voice
                .ok_or_else(|| Error::failed_precondition("Voice is off on this server"))?;
            let members = host
                .active
                .lock()
                .map_err(|_| Error::unavailable("Presence unavailable"))?;
            if members.get(&me.device).map(|peer| &peer.world_id) != Some(&world) {
                return Err(forbidden());
            }
            voice.grant(me.device, &world)
        })
        .await
    }

    async fn play(
        &self,
        ctx: RequestContext,
        stream: connectrpc::InboundStream<Command>,
    ) -> ServiceResult<connectrpc::ServiceStream<Update>> {
        self.open_stream(bearer(&ctx)?, stream).await
    }

    async fn leaderboard(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, LeaderboardRequest>,
    ) -> ServiceResult<Times> {
        let challenge = r.challenge.to_owned();
        self.authenticated(&ctx, move |tx, me| {
            score::leaderboard(tx, me.user, &challenge)
        })
        .await
    }

    async fn submit(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, Replay>,
    ) -> ServiceResult<Score> {
        let key = bearer(&ctx)?;
        self.transaction(move |tx| identity(tx, key)).await?;
        let replay = r.to_owned_message();
        let ticks = tokio::task::spawn_blocking(move || score::verify(replay))
            .await
            .map_err(|_| Error::internal("Replay worker stopped"))??;
        self.authenticated(&ctx, move |tx, me| score::record(tx, me.user, ticks))
            .await
    }

    async fn save(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, SaveRequest>,
    ) -> ServiceResult<Saved> {
        let req = r.to_owned_message();
        let key = bearer(&ctx)?;
        let result = self
            .commit(move |tx| {
                let saved = world::save(tx, identity(tx, key)?, req)?;
                let event = Update {
                    world_id: saved.world_id.clone(),
                    revision: saved.revision,
                    kind: "reset".into(),
                    ..Default::default()
                };
                Ok((saved, Some(event)))
            })
            .await?;
        Response::ok(result)
    }

    async fn load(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, LoadRequest>,
    ) -> ServiceResult<Snapshot> {
        let req = r.to_owned_message();
        self.authenticated(&ctx, move |tx, _| {
            world::load(tx, &req.world_id, req.revision)
        })
        .await
    }

    async fn invite(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, InviteRequest>,
    ) -> ServiceResult<Ticket> {
        let role = r.role.to_owned();
        self.authenticated(&ctx, move |tx, me| {
            let (role, user) = match (me.role.as_str(), role.as_str()) {
                (own, "device") => (own, Some(me.user)),
                ("owner", "moderator") => ("moderator", None),
                ("owner" | "moderator", goal @ ("builder" | "visitor")) => (goal, None),
                _ => return Err(forbidden()),
            };
            let invitation = invite(tx, role, user, Some(me.device))?;
            Ok(Ticket {
                invitation,
                ..Default::default()
            })
        })
        .await
    }

    async fn revoke(
        &self,
        ctx: RequestContext,
        r: ServiceRequest<'_, RevokeRequest>,
    ) -> ServiceResult<Done> {
        let id = r.device_id;
        let key = bearer(&ctx)?;
        self.commit(move |tx| {
            let me=identity(tx,key)?;
            let removed=tx.execute("DELETE FROM devices WHERE id=?1 AND (user_id=?2 OR ?3='owner' OR (?3='moderator' AND user_id IN (SELECT id FROM users WHERE role IN ('builder','visitor'))))",
                params![id,me.user,me.role]).map_err(storage)?;
            if removed==0 {return Err(forbidden());}
            Ok(((),Some(Update {kind:"revoked".into(), device_id:id,..Default::default()})))
        }).await?;
        Response::ok(Done::default())
    }

    async fn claim(
        &self,
        _: RequestContext,
        request: ServiceRequest<'_, ClaimRequest>,
    ) -> ServiceResult<Session> {
        let label = request.label.trim();
        if label.is_empty() || label.len() > 64 || label.chars().any(char::is_control) {
            return Err(Error::invalid_argument("Provide a short device label"));
        }
        let label = label.to_owned();
        let key = digest(request.invitation);
        let session=self.transaction(move |tx| {
            let (role,existing):(String,Option<i64>)=tx.query_row(
                "DELETE FROM invitations WHERE digest=? AND expires>unixepoch() RETURNING role,user_id",
                [key], |r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(storage)?.ok_or_else(denied)?;
            let user_id=match existing {
                Some(id)=>id,
                None => {
                    tx.execute("INSERT INTO users(role) VALUES(?)",[&role]).map_err(storage)?;
                    tx.last_insert_rowid()
                }
            };
            let token=fresh()?;
            tx.execute("INSERT INTO devices(user_id,label,digest,expires) VALUES(?,?,?,unixepoch()+2592000)",
                params![user_id,label,digest(&token)]).map_err(storage)?;
            Ok(Session {token,user_id,device_id:tx.last_insert_rowid(),role,..Default::default()})
        }).await?;
        Response::ok(session)
    }
}
