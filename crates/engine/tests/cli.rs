use std::process::Command;

#[test]
fn replay_cli_verifies_an_expected_digest_and_rejects_a_different_digest() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_windkiln-replay"))
            .args(args)
            .output()
            .unwrap()
    };
    let result = run(&["--seed", "42", "--ticks", "600"]);
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    let hash = output
        .trim()
        .strip_prefix("seed=42 ticks=600 hash=")
        .unwrap();
    assert_eq!(hash.len(), 16);
    assert!(run(&["--expect", hash]).status.success());
    assert!(!run(&["--expect", "0000000000000000"]).status.success());
    assert!(!run(&["--seed", "not-a-number"]).status.success());
    assert!(!run(&["--unknown"]).status.success());
    assert!(!run(&["--unknown", "1"]).status.success());
    assert!(!run(&["--ticks", "-1"]).status.success());
    assert!(!run(&["--expect", "foo"]).status.success());
    assert!(run(&["--help"]).status.success());
}
