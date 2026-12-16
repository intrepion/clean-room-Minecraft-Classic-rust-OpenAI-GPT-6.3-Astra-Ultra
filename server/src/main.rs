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
            let server = Server::open(db)?;
            let listener = tokio::net::TcpListener::bind(bind).await?;
            eprintln!("Windkiln listening on {}", listener.local_addr()?);
            axum::serve(listener, server.router_with_origin(origin)).await?;
        }
        _ => return Err("Expected serve or invite-owner".into()),
    }
    Ok(())
}
