use windkiln_bench::summary;
#[test]
fn reports_nearest_rank_tail_and_robust_center_without_discarding_stalls() {
    let s = summary(&[2., 3., 1., 101.]).unwrap();
    assert_eq!(s["median"], 2.5);
    assert_eq!(s["mad"], 1.0);
    assert_eq!(s["p99"], 101.);
    assert!(summary(&[]).is_none());
    assert!(summary(&[f64::NAN]).is_none());
}

#[test]
fn a_repeatable_slowdown_must_exceed_the_noise_floor_and_relative_limit() {
    use windkiln_bench::regression;
    let base = [10.; 10];
    assert_eq!(regression(&base, &[10.6; 10], 0.05, 0.1), Some(true));
    assert_eq!(regression(&base, &[10.6; 10], 0.05, 1.), Some(false));
    assert_eq!(regression(&base, &[10.4; 10], 0.05, 0.1), Some(false));
    assert_eq!(regression(&base, &[11.; 3], 0.05, 0.1), None);
    assert_eq!(
        regression(
            &base,
            &[9., 9., 9., 10., 10., 12., 12., 12., 12., 12.],
            0.05,
            0.1
        ),
        Some(false)
    );
}

#[cfg(unix)]
#[test]
fn external_measurements_reject_failed_commands_and_preserve_child_output() {
    use windkiln_bench::observe;
    let ok = observe(std::process::Command::new("echo").arg("hash=abc")).unwrap();
    assert_eq!(ok["stdout"], "hash=abc");
    assert!(ok["wall_ms"].as_f64().unwrap() > 0.);
    assert!(ok["cpu_ms"].as_f64().is_some());
    assert!(ok["peak_rss_bytes"].as_u64().is_some());
    assert!(observe(&mut std::process::Command::new("false")).is_err());
}
