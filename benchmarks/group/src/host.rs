//! The production binary is a separate process. Only the driver reads clocks.
use crate::Result;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

pub struct Host {
    child: Child,
    _database: tempfile::TempDir,
    hz: Option<f64>,
    pub url: String,
    pub invitation: String,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Host {
    pub fn launch(binary: &Path) -> Result<Self> {
        let database = tempfile::tempdir()?;
        let command = || {
            let mut command = Command::new(binary);
            command
                .env("WINDKILN_DB", database.path().join("group.db"))
                .env("WINDKILN_BIND", "127.0.0.1:0")
                .env_remove("WINDKILN_ORIGIN")
                .env_remove("WINDKILN_LIVEKIT_URL")
                .env_remove("WINDKILN_LIVEKIT_KEY")
                .env_remove("WINDKILN_LIVEKIT_SECRET")
                .stdin(Stdio::null());
            command
        };
        let ticket = command().arg("invite-owner").output()?;
        if !ticket.status.success() {
            return Err("operator bootstrap failed".into());
        }
        let invitation = String::from_utf8(ticket.stdout)?.trim().to_owned();
        let child = command()
            .arg("serve")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut host = Self {
            child,
            _database: database,
            invitation,
            url: String::new(),
            hz: clock_ticks(),
        };
        let pipe = host.child.stderr.take().ok_or("missing server stderr")?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe)
                .lines()
                .map_while(std::result::Result::ok)
            {
                if let Some(port) = line.strip_prefix("Windkiln listening on 127.0.0.1:") {
                    let _ = tx.send(port.parse::<u16>());
                }
            }
        });
        let port = rx.recv_timeout(Duration::from_secs(15))??;
        host.url = format!("http://127.0.0.1:{port}");
        Ok(host)
    }

    pub fn cpu_seconds(&self) -> Option<f64> {
        let stat = std::fs::read_to_string(format!("/proc/{}/stat", self.child.id())).ok()?;
        // Strip pid and parenthesized comm, then read fields 14 and 15.
        let fields = stat
            .rsplit_once(") ")?
            .1
            .split_whitespace()
            .collect::<Vec<_>>();
        let user = fields.get(11)?.parse::<u64>().ok()?;
        let system = fields.get(12)?.parse::<u64>().ok()?;
        Some((user + system) as f64 / self.hz?)
    }
}

fn clock_ticks() -> Option<f64> {
    let output = Command::new("getconf").arg("CLK_TCK").output().ok()?;
    let hz = std::str::from_utf8(&output.stdout)
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()?;
    (hz > 0).then_some(hz as f64)
}
