//! Public observations only. The game is launched without profiling hooks.
use serde_json::{Value, json};

fn median(sorted: &[f64]) -> f64 {
    let middle = sorted.len() / 2;
    f64::midpoint(sorted[middle], sorted[(sorted.len() - 1) / 2])
}

pub fn summary(values: &[f64]) -> Option<Value> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut data = values.to_owned();
    data.sort_by(f64::total_cmp);
    let mid = median(&data);
    let rank = |per_mille: usize| data[(per_mille * data.len()).div_ceil(1000) - 1];
    let mut deviation: Vec<_> = data.iter().map(|x| (x - mid).abs()).collect();
    deviation.sort_by(f64::total_cmp);
    Some(
        json!({"n":data.len(),"median":mid,"mad":median(&deviation),"p95":rank(950),"p99":rank(990),"p999":rank(999)}),
    )
}

/// Independent bootstrap of the median difference. The lower confidence
/// bound must clear both the relative threshold and a calibrated floor.
pub fn regression(base: &[f64], head: &[f64], threshold: f64, floor: f64) -> Option<bool> {
    if base.len().min(head.len()) < 10 {
        return None;
    }
    let boundary = (summary(base)?["median"].as_f64()? * threshold).max(floor);
    summary(head)?;
    let mut state = 0x9d38_1070_52cc_c19du64;
    let mut sample = |values: &[f64]| {
        let mut v: Vec<_> = (0..values.len())
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                values[(state % values.len() as u64) as usize]
            })
            .collect();
        v.sort_by(f64::total_cmp);
        median(&v)
    };
    let mut diffs: Vec<_> = (0..4000).map(|_| sample(head) - sample(base)).collect();
    diffs.sort_by(f64::total_cmp);
    Some(diffs[99] > boundary)
}

use std::{
    io::{self, Read},
    process::{Child, Command, Stdio},
    time::Instant,
};

pub fn observe(cmd: &mut Command) -> io::Result<Value> {
    let start = Instant::now();
    let mut child = cmd.stdout(Stdio::piped()).spawn()?;
    let mut text = String::new();
    let capture = child.stdout.take().unwrap().read_to_string(&mut text);
    let (status, cpu, rss) = finish(&mut child)?;
    let wall = start.elapsed().as_secs_f64() * 1000.;
    capture?;
    if !status.success() {
        return Err(io::Error::other(format!("replay exited with {status}")));
    }
    Ok(json!({"wall_ms":wall,"cpu_ms":cpu,"peak_rss_bytes":rss,"stdout":text.trim()}))
}

type Usage = (std::process::ExitStatus, Option<f64>, Option<u64>);

#[cfg(unix)]
fn finish(child: &mut Child) -> io::Result<Usage> {
    use std::os::unix::process::ExitStatusExt;
    let mut status = 0;
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    loop {
        // SAFETY: this process owns the spawned PID and is its only waiter.
        // Both output pointers refer to writable storage until wait4 returns.
        let pid = unsafe { libc::wait4(child.id() as i32, &mut status, 0, usage.as_mut_ptr()) };
        if pid < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        // SAFETY: a successful blocking wait4 initialized the full rusage.
        let usage = unsafe { usage.assume_init() };
        let ms = |time: libc::timeval| time.tv_sec as f64 * 1000. + time.tv_usec as f64 / 1000.;
        let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
        return Ok((
            std::process::ExitStatus::from_raw(status),
            Some(ms(usage.ru_utime) + ms(usage.ru_stime)),
            Some(usage.ru_maxrss as u64 * unit),
        ));
    }
}

// GetProcessTimes returns a pair of 32-bit words counting 100 ns units.
#[cfg(any(windows, test))]
fn filetime_ms(high: u32, low: u32) -> f64 {
    ((u64::from(high) << 32) | u64::from(low)) as f64 / 10_000.
}

#[cfg(windows)]
fn finish(child: &mut Child) -> io::Result<Usage> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::{
            ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
            Threading::GetProcessTimes,
        },
    };

    let status = child.wait()?;
    let handle = child.as_raw_handle();
    let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: Child still owns the process handle after wait. All four
    // FILETIMEs are distinct writable outputs for this synchronous call.
    let times =
        unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) };
    let cpu = (times != 0).then(|| {
        filetime_ms(kernel.dwHighDateTime, kernel.dwLowDateTime)
            + filetime_ms(user.dwHighDateTime, user.dwLowDateTime)
    });

    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size,
        ..Default::default()
    };
    // SAFETY: The same borrowed handle remains open and size is the exact
    // length of the writable output structure. PeakWorkingSetSize is in bytes.
    let memory = unsafe { K32GetProcessMemoryInfo(handle, &mut counters, size) };
    let rss = (memory != 0).then_some(counters.PeakWorkingSetSize as u64);
    Ok((status, cpu, rss))
}

#[cfg(not(any(unix, windows)))]
fn finish(child: &mut Child) -> io::Result<Usage> {
    Ok((child.wait()?, None, None))
}

#[test]
fn windows_file_times_preserve_fractional_milliseconds_and_upper_word() {
    assert_eq!(filetime_ms(0, 1), 0.0001);
    assert_eq!(filetime_ms(0, 10_000_000), 1_000.);
    assert_eq!(filetime_ms(1, 2_704), 429_497.);
}
