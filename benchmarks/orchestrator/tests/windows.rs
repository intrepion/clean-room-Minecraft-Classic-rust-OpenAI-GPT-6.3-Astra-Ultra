#![cfg(windows)]

use std::process::Command;
use windkiln_bench::observe;

#[test]
fn exited_child_has_cpu_and_peak_working_set_even_after_stdout_reaches_eof() {
    let report = observe(Command::new("cmd.exe").args(["/D", "/C", "echo hash=abc"])).unwrap();
    assert_eq!(report["stdout"], "hash=abc");
    // Very short commands may finish within one scheduler accounting tick.
    assert!(report["cpu_ms"].as_f64().is_some_and(|ms| ms >= 0.));
    assert!(
        report["peak_rss_bytes"]
            .as_u64()
            .is_some_and(|bytes| bytes > 0)
    );
    assert!(observe(Command::new("cmd.exe").args(["/D", "/C", "exit 2"])).is_err());
}
