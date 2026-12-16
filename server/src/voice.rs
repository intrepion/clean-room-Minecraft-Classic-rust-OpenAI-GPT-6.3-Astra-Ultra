//! Optional LiveKit join grants. No API secret or application bearer token
//! crosses the boundary to the voice client.
use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Voice {
    url: String,
    key: String,
    secret: String,
}

impl Server {
    pub fn with_voice(mut self, url: String, key: String, secret: String) -> Outcome<Self> {
        let invalid = || Error::invalid_argument("Invalid LiveKit URL or credentials");
        let uri = url.parse::<axum::http::Uri>().map_err(|_| invalid())?;
        let local = matches!(uri.host(), Some("127.0.0.1" | "localhost" | "[::1]"));
        if !(uri.scheme_str() == Some("wss") || (local && uri.scheme_str() == Some("ws")))
            || uri.host().is_none()
            || url.contains('@')
            || uri.query().is_some()
            || key.trim().is_empty()
            || secret.trim().len() < 32
        {
            return Err(invalid());
        }
        self.voice = Some(Arc::new(Voice { url, key, secret }));
        Ok(self)
    }
}

impl Voice {
    pub(super) fn grant(&self, device: i64, world: &str) -> Outcome<VoiceGrant> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::internal("Invalid clock"))?
            .as_secs();
        // LiveKit records room names. Keep player-chosen world names private.
        let room = format!("windkiln-{}", hex::encode(&digest(world)[..16]));
        let claims = json!({
            "iss":self.key, "sub":device.to_string(),"nbf":now,"exp":now+120,
            "video":{"room":room,"roomJoin":true,"canPublish":true,"canSubscribe":true,
                     "canPublishSources":["microphone"],"canPublishData":false}
        });
        let header = B64.encode(br#"{"alg":"HS256","typ":"JWT"}"#);
        let message = format!("{header}.{}", B64.encode(claims.to_string()));
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes())
            .map_err(|_| Error::internal("Invalid signing key"))?;
        mac.update(message.as_bytes());
        let token = format!("{message}.{}", B64.encode(mac.finalize().into_bytes()));
        Ok(VoiceGrant {
            url: self.url.clone(),
            token,
            ..Default::default()
        })
    }
}
