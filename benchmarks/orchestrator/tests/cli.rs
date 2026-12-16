use std::process::Command;

#[test]
fn invalid_runs_and_missing_hashes_cannot_enter_the_comparison() {
    let bench = env!("CARGO_BIN_EXE_windkiln-bench");
    for args in [
        &["run", "0", "600", "bad"][..],
        &["run", "1", "0", "bad"],
        &["compare"],
        &["run", "1", "10", "echo"],
    ] {
        assert!(!Command::new(bench).args(args).status().unwrap().success());
    }
}

#[cfg(unix)]
#[test]
fn replay_comparisons_keep_each_pair_balanced_and_reject_divergence() {
    use std::{env, fs, os::unix::fs::PermissionsExt};
    let dir = env::temp_dir().join(format!("windkiln-check-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let bench = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_windkiln-bench"))
            .current_dir(&dir)
            .env("WINDKILN_RIG", "fixture")
            .args(args)
            .output()
            .unwrap()
    };
    let script = |name: &str, hash: &str| {
        let path = dir.join(name);
        fs::write(
            &path,
            format!("#!/bin/sh\necho seed=\"$2\" ticks=\"$4\" hash={hash}\n"),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    };
    script("a", "0000aaaaffff0000");
    script("b", "0000aaaaffff0000");
    let run = || bench(&["run", "10", "50", "./a", "./b"]);
    let out = run();
    let mut report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        report["variants"][0]["samples"].as_array().unwrap().len(),
        10
    );
    for block in report["variants"][0]["samples"]
        .as_array()
        .unwrap()
        .chunks(2)
    {
        assert_ne!(block[0]["order"], block[1]["order"]);
    }
    for v in report["variants"].as_array_mut().unwrap() {
        for s in v["samples"].as_array_mut().unwrap() {
            s["wall_ms"] = 1.into();
            s["cpu_ms"] = 1.into();
        }
    }
    let save =
        |path: &str, data: &serde_json::Value| fs::write(dir.join(path), data.to_string()).unwrap();
    save("ref", &report);
    assert!(bench(&["compare", "ref", "ref"]).status.success());
    let rejected = |head: &serde_json::Value| {
        save("after", head);
        assert!(!bench(&["compare", "ref", "after"]).status.success());
    };
    let mut bigger = report.clone();
    bigger["variants"][0]["bytes"] = 100_000.into();
    rejected(&bigger);
    let mut slower = report.clone();
    for s in slower["variants"][0]["samples"].as_array_mut().unwrap() {
        s["wall_ms"] = 2.into();
    }
    rejected(&slower);
    report["rig"] = "different".into();
    rejected(&report);
    script("b", "abcdabcdffff0000");
    assert!(!run().status.success());
    script("b", "bad");
    assert!(!run().status.success());
    fs::write(dir.join("trace"), "1\n2\n3").unwrap();
    let frames = bench(&["frames", "trace"]);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&frames.stdout).unwrap()["median"],
        2.
    );
    fs::write(dir.join("trace"), "0").unwrap();
    assert!(!bench(&["frames", "trace"]).status.success());
    fs::remove_dir_all(dir).unwrap();
}
