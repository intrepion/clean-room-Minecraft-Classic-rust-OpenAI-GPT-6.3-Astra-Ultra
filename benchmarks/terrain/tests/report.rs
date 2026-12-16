#![cfg(not(debug_assertions))]

use std::{collections::BTreeMap, process::Command};

/// Exercise the actual executable and the checked-in observation file. Timings
/// can vary freely. Comparing payload and face counts catches fixture drift.
#[test]
fn release_report_matches_the_recorded_work_and_recomputes_each_summary() {
    let run = Command::new(env!("CARGO_BIN_EXE_windkiln-terrain-bench"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let report = String::from_utf8(run.stdout).unwrap();
    assert_eq!(
        observations(&report),
        observations(include_str!("../arm64-linux.csv"))
    );
}

fn observations(csv: &str) -> BTreeMap<(&str, &str, &str), u64> {
    let mut values = BTreeMap::new();
    let mut rows = csv.lines();
    let header = rows.next().unwrap();
    assert!(header.starts_with("world,operation,method,bytes_or_quads,median_ns,mad_ns,"));
    for row in rows {
        let mut fields = row.split(',');
        let key = (
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
        );
        let mut nums = fields.map(|n| n.parse::<u64>().unwrap());
        assert!(values.insert(key, nums.next().unwrap()).is_none());
        let median = nums.next().unwrap();
        let mad = nums.next().unwrap();
        let mut samples: Vec<_> = nums.collect();
        assert_eq!(samples.len(), 11);
        samples.sort_unstable();
        assert_eq!(samples[5], median);
        for n in &mut samples {
            *n = n.abs_diff(median);
        }
        samples.sort_unstable();
        assert_eq!(samples[5], mad);
    }
    assert_eq!(values.len(), 4 * (6 * 3 + 3));
    values
}
