//! Loopback benchmark driven through the generated Garden client.
mod host;
mod workload;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let mut samples = 320usize;
    let mut binary = std::env::current_exe()?
        .with_file_name(format!("windkiln-server{}", std::env::consts::EXE_SUFFIX));
    let mut args = std::env::args_os().skip(1);
    while let Some(option) = args.next() {
        match option.to_str() {
            Some("--server") => binary = args.next().ok_or("missing server path")?.into(),
            Some("--samples") => {
                samples = args
                    .next()
                    .ok_or("missing sample count")?
                    .to_string_lossy()
                    .parse()?
            }
            Some("--help") => {
                println!("windkiln-group [--server PATH] [--samples 320]");
                return Ok(());
            }
            _ => return Err("expected --server or --samples".into()),
        }
    }
    if !(32..=32000).contains(&samples) || !samples.is_multiple_of(32) {
        return Err("samples must be a multiple of 32 in 32..=32000".into());
    }
    let server = host::Host::launch(&binary)?;
    println!("{}", workload::run(&server, samples).await?);
    Ok(())
}
