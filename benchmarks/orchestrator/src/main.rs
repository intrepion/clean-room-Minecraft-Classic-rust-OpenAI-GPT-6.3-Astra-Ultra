//! Measure independent processes. Use the same seed and route for each launch.
use serde_json::{Value, json};
use std::{env, fs, path::Path, process::Command};
use windkiln_bench::{observe, regression, summary};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "run REPETITIONS TICKS EXECUTABLE... | compare BEFORE.json AFTER.json | frames INTERVALS_MS.txt";

fn output(program: &str, args: &[&str]) -> Option<String> {
    let data = Command::new(program).args(args).output().ok()?;
    data.status
        .success()
        .then(|| String::from_utf8_lossy(&data.stdout).trim().to_owned())
}

fn measure(reps: usize, ticks: u64, paths: &[String]) -> Outcome<Value> {
    if !(1..=10000).contains(&reps) || ticks == 0 || paths.is_empty() {
        return Err(USAGE.into());
    }
    let mut variants = Vec::new();
    for path in paths {
        let exe = Path::new(path);
        variants.push(json!({"binary":exe.file_name().ok_or(USAGE)? .to_string_lossy(),"bytes":exe.metadata()?.len(),"samples":[]}));
    }
    let mut reference = None;
    let mut order = (0..paths.len()).collect::<Vec<_>>();
    let mut rng = 42u64;
    for round in 0..=reps {
        // Each complete block rotates a new permutation through all positions.
        if round > 0 && (round - 1).is_multiple_of(paths.len()) {
            for i in (1..order.len()).rev() {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                order.swap(i, ((rng >> 32) as usize) % (i + 1));
            }
        }
        order.rotate_left(1);
        for (position, &i) in order.iter().enumerate() {
            let mut sample = observe(Command::new(&paths[i]).args([
                "--seed",
                "42",
                "--ticks",
                &ticks.to_string(),
            ]))?;
            let line = sample["stdout"].as_str().ok_or("no digest")?;
            let digest = line
                .strip_prefix(&format!("seed=42 ticks={ticks} hash="))
                .ok_or("unexpected replay output")?;
            if digest.len() != 16 || u64::from_str_radix(digest, 16).is_err() {
                return Err("invalid digest".into());
            }
            if *reference.get_or_insert_with(|| digest.to_owned()) != digest {
                return Err("replay divergence".into());
            }
            if round > 0 {
                sample["order"] = json!(position);
                variants[i]["samples"].as_array_mut().unwrap().push(sample);
            }
        }
    }
    for v in &mut variants {
        for metric in ["wall_ms", "cpu_ms", "peak_rss_bytes"] {
            let values = series(v, metric)?;
            v["summary"][metric] = json!(summary(&values));
        }
    }
    Ok(
        json!({"schema":1,"workload":"garden-v1","seed":42,"ticks":ticks,"hash":reference,
        "commit":output("git",&["rev-parse","HEAD"]),"rustc":output("rustc",&["-V"]),
        "host":[env::consts::OS,env::consts::ARCH],"rig":env::var("WINDKILN_RIG").ok(),
        "variants":variants}),
    )
}

fn series(v: &Value, key: &str) -> Outcome<Vec<f64>> {
    v["samples"]
        .as_array()
        .ok_or("missing observations")?
        .iter()
        .filter(|s| !s[key].is_null())
        .map(|s| s[key].as_f64().ok_or_else(|| "invalid measurement".into()))
        .collect()
}

// Each launch contributes one percentile. Treating every frame as an
// independent trial would overstate confidence for correlated stalls.
fn frames(v: &Value, percentile: &str) -> Outcome<Vec<f64>> {
    let samples = v["samples"].as_array().ok_or("missing observations")?;
    if samples.iter().all(|s| s.get("submit_ms").is_none()) {
        return Ok(Vec::new());
    }
    samples
        .iter()
        .map(|s| {
            let values = s["submit_ms"]
                .as_array()
                .ok_or("incomplete frame trace")?
                .iter()
                .map(|t| t.as_f64().filter(|n| *n > 0.).ok_or("invalid interval"))
                .collect::<Result<Vec<_>, _>>()?;
            let stats = summary(&values).ok_or("empty trace")?;
            Ok(stats[percentile].as_f64().unwrap())
        })
        .collect()
}

fn compare(base: Value, head: Value) -> Outcome<()> {
    if base["display"] != head["display"] || base["sway"] != head["sway"] {
        return Err("incomparable display or compositor".into());
    }
    for key in [
        "schema", "workload", "seed", "ticks", "hash", "host", "rig", "rustc",
    ] {
        if base[key].is_null() || base[key] != head[key] {
            return Err(format!("incomparable {key}").into());
        }
    }
    let newer = head["variants"].as_array().ok_or("no variants")?;
    for old in base["variants"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or("no baseline")?
    {
        let new = newer
            .iter()
            .find(|v| v["binary"] == old["binary"])
            .ok_or("missing variant")?;
        for (metric, floor) in [
            ("wall_ms", 0.2),
            ("cpu_ms", 0.2),
            ("peak_rss_bytes", 1048576.),
        ] {
            let a = series(old, metric)?;
            let b = series(new, metric)?;
            if a.is_empty() && b.is_empty() {
                continue;
            }
            if regression(&a, &b, 0.05, floor).ok_or("missing data or fewer than ten runs")? {
                return Err(format!("{} regressed on {metric}", old["binary"]).into());
            }
        }
        for percentile in ["median", "p95"] {
            let a = frames(old, percentile)?;
            let b = frames(new, percentile)?;
            if a.is_empty() && b.is_empty() {
                continue;
            }
            if regression(&a, &b, 0.05, 0.2).ok_or("missing trace or fewer than ten runs")? {
                return Err(format!(
                    "{} regressed on {percentile} submission interval",
                    old["binary"]
                )
                .into());
            }
        }
        if new["bytes"].as_f64().ok_or("missing size")?
            > 1.05 * old["bytes"].as_f64().ok_or("missing size")?
        {
            return Err(format!("{} grew by over 5%", old["binary"]).into());
        }
    }
    Ok(())
}

fn main() -> Outcome<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let report = match args.as_slice() {
        [cmd, reps, ticks, paths @ ..] if cmd == "run" => {
            measure(reps.parse()?, ticks.parse()?, paths)?
        }
        [cmd, a, b] if cmd == "compare" => {
            return compare(
                serde_json::from_slice(&fs::read(a)?)?,
                serde_json::from_slice(&fs::read(b)?)?,
            );
        }
        [cmd, path] if cmd == "frames" => {
            let times = fs::read_to_string(path)?
                .lines()
                .map(str::parse::<f64>)
                .collect::<Result<Vec<_>, _>>()?;
            if times.iter().any(|t| *t <= 0.) {
                return Err("nonpositive frame interval".into());
            }
            summary(&times).ok_or("missing frame intervals")?
        }
        _ => return Err(USAGE.into()),
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
