use std::process::Command;

#[test]
fn reject_an_incomplete_turn_before_starting_a_host() {
    let result = Command::new(env!("CARGO_BIN_EXE_windkiln-group"))
        .args(["--samples", "3"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("multiple of 32"));
}

#[test]
#[ignore = "requires a separately built release host as documented in README.md"]
fn every_confirmed_edit_reaches_every_subscriber() {
    let result = Command::new(env!("CARGO_BIN_EXE_windkiln-group"))
        .args(["--samples", "32"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let row: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(row["players"], 16);
    assert_eq!(row["samples"], 32);
    assert_eq!(row["revision"], 65);
    assert_eq!(row["verified_deliveries"], 1024);
    assert_eq!(row["digest"], row["initial_digest"]);
    for key in ["ack_us", "publish_us"] {
        let q = &row[key];
        assert!(q["p50"].as_u64().unwrap() > 0);
        assert!(q["p50"].as_u64() <= q["p95"].as_u64());
        assert!(q["p95"].as_u64() <= q["p99"].as_u64());
    }
}
