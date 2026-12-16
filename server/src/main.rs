use std::env;
use windkiln_server::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = env::var_os("WINDKILN_DB").unwrap_or_else(|| "windkiln.db".into());
    let command = env::args().nth(1);
    match command.as_deref() {
        Some("invite-owner") => {
            let server = Server::open(db)?;
            println!("{}", server.owner_invitation().await?);
        }
        None | Some("serve") => {
            let origin = env::var("WINDKILN_ORIGIN")
                .ok()
                .map(|s| -> Result<_, Box<dyn std::error::Error>> {
                    let url = s.parse::<axum::http::Uri>()?;
                    if !matches!(url.scheme_str(), Some("http" | "https"))
                        || url.host().is_none()
                        || url.path() != "/"
                        || s.ends_with('/')
                        || url.query().is_some()
                    {
                        return Err("Use a single browser origin without a trailing slash".into());
                    }
                    Ok(s.parse::<axum::http::HeaderValue>()?)
                })
                .transpose()?;
            let bind = env::var("WINDKILN_BIND").unwrap_or_else(|_| "127.0.0.1:8787".into());
            let mut server = Server::open(db)?;
            match (
                env::var("WINDKILN_LIVEKIT_URL").ok(),
                env::var("WINDKILN_LIVEKIT_KEY").ok(),
                env::var("WINDKILN_LIVEKIT_SECRET").ok(),
            ) {
                (Some(url), Some(key), Some(secret)) => {
                    server = server.with_voice(url, key, secret)?
                }
                (None, None, None) => {}
                _ => return Err("Set all three LiveKit variables or leave voice disabled".into()),
            }
            let listener = tokio::net::TcpListener::bind(bind).await?;
            eprintln!("Windkiln listening on {}", listener.local_addr()?);
            axum::serve(listener, server.router_with_origin(origin)).await?;
        }
        _ => return Err("Expected serve or invite-owner".into()),
    }
    Ok(())
}
