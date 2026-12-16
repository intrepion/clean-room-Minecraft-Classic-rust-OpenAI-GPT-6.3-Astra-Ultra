# Measurements

## First process comparison

On 16 December 2026, ten fresh uninstrumented release processes on a Linux ARM64 Apple M1 Pro with 32 GiB of RAM ran 60,000 ticks each. Rust 1.100.1 built the dependency-free engine at `cc0e771`. Each process constructed seed 42, flew the same recorded route and exited after printing `9d90a2e952a46e33`. One initial run was discarded for warm-up.

| Process measurement | Median | Median absolute deviation |
|---|---:|---:|
| Wall time | 39.158 ms | 0.120 ms |
| CPU time | 38.154 ms | 0.065 ms |
| Peak resident memory | 2,162,688 B | 16,384 B |

The executable occupied 541,688 bytes. [Raw observations](../../benchmarks/results/arm64-linux-replay.json). This shared workstation sample includes launch, terrain generation and hashing. It is a headless smoke run. GPU frame performance and production server capacity remain unmeasured.

## Reproduce

Use an unmodified release profile. Do not run coverage, tracing, sanitizers, application profiling or overlays in these binaries. Keep CI artifacts separate from measurements on controlled hardware.

```sh
cargo build --locked --release -p windkiln-engine
cargo build --locked --release --manifest-path benchmarks/orchestrator/Cargo.toml
bench=benchmarks/orchestrator/target/release/windkiln-bench
export WINDKILN_RIG=local-m1-pro-arm64-linux
"$bench" run 10 60000 target/release/windkiln-replay > sample.json
cargo tree --locked --edges normal,build -p windkiln-engine
"$bench" compare benchmarks/results/arm64-linux-replay.json sample.json
```

Set your own rig ID including the power mode, backend, driver and settings for a new baseline. Compare only the same rig. For multiple executables pass paths after the tick count. Each block rotates a seeded shuffle through the available positions. Every run must produce the same digest. A child process failure aborts the report. On Unix wait4 supplies per-child CPU time and peak RSS. Unsupported counters are null.

The compare command requires ten or more samples per binary, matching metadata and a nonempty rig ID. It uses a deterministic bootstrap with 4,000 resamples. A failure requires the lower 95% interval bound for the median increase to exceed 5% and the absolute floor (0.2 ms or 1 MiB). On-disk increases over 5% also fail. Calibrate thresholds before using these checks on reference machines. Hosted CI runs a replay and verifies the hash. It publishes a report without using noisy wall time to reject changes.

## Frames and other workloads

Feed externally observed intervals, one positive value in milliseconds per line, to `windkiln-bench frames intervals.txt`. Label submission and presentation traces separately. Medians and MAD include every sample. Tail statistics use nearest rank, so with ten samples p99 and p99.9 both identify the slowest launch. Never treat launch time divided by tick count as a GPU frame measurement.

Reference graphics comparisons require fixed resolution, refresh rate, quality tier, backend, VSync, power state, workload and device. Use at least 15 seconds of warm-up and 60 seconds of samples per repetition. B01–B14 cover launch, empty scene, idle, flight, editing, mass replace, inventory, menus, wind stress, save/load, multiplayer, soak, exposed geometry and resizing. The implemented garden-v1 replay exercises flight and editing together. The other recordings, per-backend traces and controlled rig baselines are tracked in #12.

Provisional budgets for a medium world are 120/60/60 FPS for desktop/web/mobile, 512/256/256 MiB resident, under 2/3/3 s cold start and under 2/4/4 s world load. Target p99 simulation under 8 ms for 16 players, 256 MiB per active world, and idle CPU under 1% of one core.

## Six desktop interfaces

On 16 December 2026 we ran twelve balanced, randomized launches per interface, after one discarded launch per interface. Each uninstrumented release client drew 120 frames in a separate process. The seed was 42. All 78 processes finished with hash `5bc97a8d66f504e2`. Each measured launch contributed 119 intervals. The table shows medians per launch and pooled submission intervals per variant. CPU time sums all threads. A multi-core software renderer can use several CPU seconds in a single elapsed second.

| Interface | Packages | Edges | Binary MiB | Peak RSS MiB | CPU s | Wall s | Submit ms | p95 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| No UI | 131 | 312 | 11.40 | 135.4 | 15.90 | 4.19 | 33.35 | 66.22 |
| Raw wgpu | 131 | 312 | 11.40 | 135.6 | 16.47 | 4.46 | 33.93 | 56.58 |
| egui | 166 | 404 | 16.01 | 139.2 | 16.23 | 4.47 | 35.37 | 63.82 |
| Iced | 197 | 491 | 14.54 | 138.3 | 16.59 | 4.04 | 32.07 | 57.86 |
| Slint | 254 | 647 | 19.26 | 142.8 | 16.31 | 4.38 | 34.96 | 63.33 |
| GPUI | 354 | 875 | 24.41 | 183.7 | 16.05 | 4.21 | 32.99 | 59.16 |

The raw HUD cost 3,976 bytes beyond the baseline with the same dependency count. Retain it as the default. GPUI's offscreen renderer, fonts and runtime added about 48 MiB peak RSS here. This covers these specific integrations and a moving readout. Opening a palette and continuously changing text can give different results. The short runs shared the machine with builds and browser tests. Their timing variation and software rendering preclude ranking GPU performance or setting a release threshold.

[Raw process and frame data](../../benchmarks/results/arm64-linux-desktop.json) include SHA-256 hashes of binaries, lockfiles and normalized host package graphs. The parent identifier records HEAD during observation. The source commit `2535331` contains the measured offline variants. Host graphs include normal and build edges with one vertex per package and version. Linux ARM64, M1 Pro, 32 GiB, Sway 1.12, pixman compositor, software GL, 1280 × 720. Wayland server timestamps bracket successive commits with a new buffer on the application's own surface. No other windows enter that private display. The server log can impose overhead. These samples exclude physical scanout and cannot measure input latency.

Run from the root on a Linux host with Sway and a Wayland library that prints microsecond timestamps. Install system fonts, a software GL driver and Python 3. The following commands measure the current checkout.

```sh
cargo build --locked --release --manifest-path benchmarks/orchestrator/Cargo.toml
for ui in no-ui raw-wgpu egui iced slint gpui; do
  CARGO_TARGET_DIR="$PWD/target" cargo build --locked --release --manifest-path clients/desktop/$ui/Cargo.toml
done
WINDKILN_RIG=local-software-gl python3 tools/desktop_bench.py --runs 12 --frames 120 > desktop.json
```

See [terrain measurements](../../benchmarks/terrain/README.md) for six encodings and three meshing strategies on four fixtures. Keep dense active blocks and direct visible faces while testing separate compression for idle chunks.

## Regression checks

Run `tools/compare-replay.sh main` from a feature branch with a local main ref. The script builds two release binaries against their own locked sources and gives them 12 paired launches of 600,000 ticks each, rotating their order. Both must finish with the same digest. Inspect target/process-comparison for raw JSON. On hosted pull request runners, size increases above 5% fail verification and timing or memory flags produce warnings. Local comparisons fail if any checked limit is exceeded.

For desktop reports, the comparison also checks the median and p95 submission interval from each launch. It compares launch-level observations, keeping correlated frames together. The rig, display, compositor and workload must match. On Windows the external observer sums kernel and user time and records peak working-set bytes for the direct child. A missing OS counter is reported as null.

## Sixteen builders

Three [loopback trials](../../benchmarks/group/README.md) with temporary SQLite databases verified 5,632 deliveries each, including warm-up. For 320 measured edits per trial, the author's p95 acknowledgement time was 41.91–42.08 ms. The last peer's p95 was 54.60–55.66 ms. Server CPU time was 3.46–3.56% of one core during each measured window. These are serialized edits with all clients on one machine. Network delay, simultaneous bursts, world generation and audio forwarding need separate workloads.
