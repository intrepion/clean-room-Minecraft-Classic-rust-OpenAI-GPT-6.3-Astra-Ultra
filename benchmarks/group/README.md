# Sixteen-player group benchmark

Measure the time from submitting a block edit to receiving the authoritative echo and the last peer delivery. The harness starts a separate release build of the real Windkiln server on a random loopback port. It uses a temporary SQLite database for each trial. It leaves existing worlds and devices alone.

## Run a trial

Install the same Rust, C compiler and `protoc` prerequisites as the [group server](../../server/README.md). Run the following from the repository root in a clean shell outside a profiler. The dedicated target directory keeps the host and driver together. The script builds the host separately with its own production dependencies and lockfile.

```sh
(
  set -eu
  unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS LLVM_PROFILE_FILE
  export CARGO_TARGET_DIR="$PWD/benchmarks/group/target"
  cargo build --release --locked --manifest-path server/Cargo.toml
  cargo build --release --locked --manifest-path benchmarks/group/Cargo.toml
  cargo test --release --locked --manifest-path benchmarks/group/Cargo.toml -- --include-ignored
  for trial in 1 2 3; do
    "$CARGO_TARGET_DIR/release/windkiln-group" --samples 320
  done
)
```

Each successful trial prints one JSON object to standard output. Use `--server PATH` to run another trusted local build. The driver expects the host executable beside itself by default. The sample count must be a multiple of 32 between 32 and 32,000. Larger runs retain more SQLite snapshots until the trial ends. Allow temporary disk space accordingly.

## What happens during a trial

1. The driver obtains a one-time owner invitation, creates a seed 42 garden, and places two stone blocks at (32, 29, 50) and (32, 29, 51). The first provides a face for replacing the second. This is revision 1.
2. The owner and 15 invited builders join through separate ConnectRPC streams over cleartext HTTP/2. Each verifies the entire join snapshot and levels their view. Voice is disabled.
3. Each turn sends one remove or place action and 15 neutral input frames. In each 32-turn cycle every player removes the front stone once and replaces it once. The server simulates the inputs, commits edits to SQLite and broadcasts updates. The next turn waits until all 16 readers have verified the current edit.
4. After 32 warmup edits, the driver measures the requested number of turns. A missing, duplicate, out-of-order or incorrect edit fails the trial. Each reader checks the world, author, revision, coordinates and new block. A turn times out after five seconds.
5. The driver reloads the final snapshot and requires the expected revision and initial engine digest. With 320 measured edits, the expected revision is 353 and the delivery count is 5,632 including warmup. Setup, warmup and final verification are outside the timing window.

## Reading the output

| Field | Meaning |
| --- | --- |
| `ack_us` | Time from immediately before the author's send to the author's decoded edit echo |
| `publish_us` | Time from the same send to the last of the other 15 decoded edit updates |
| `edits_per_second` | Measured edits divided by elapsed wall time, including the delivery barrier |
| `server_cpu_seconds` | Server process user and system CPU time during measured turns, read from Linux `/proc/PID/stat` |
| `server_cpu_percent_one_core` | Server CPU seconds divided by wall seconds times 100. A multithreaded process can exceed 100%. |

Both latency distributions use independent receive tasks, a shared monotonic clock and nearest-rank p50, p95 and p99 rounded to microseconds. They include server pacing, transport, scheduling and decoding. CPU accounting excludes the driver. Its precision depends on the operating system clock tick. The CPU fields are null when process statistics or `getconf CLK_TCK` are unavailable.

## Scope and sample

[Three local trials](sample.json) include the original JSON rows, environment and SHA-256 digests of the measured binaries. On this ARM64 Linux machine the author p95 ranged from 41.91 to 42.08 ms. Last-peer p95 ranged from 54.60 to 55.66 ms. The server used 3.46–3.56% of one CPU core.

These are smoke measurements from a shared development machine. Concurrent work, filesystem caching, network stack scheduling and SQLite write latency can affect the tails. The workload serializes edits at one cell and all players stand still. It measures a closed loop with one edit outstanding. It does not establish maximum throughput, simultaneous edit contention, WAN or WebSocket latency, GPU cost or voice performance. Repeat on an idle target host with matching builds before comparing changes.
