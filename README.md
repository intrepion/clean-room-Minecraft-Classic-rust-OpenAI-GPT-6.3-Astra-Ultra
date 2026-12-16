# Windkiln

*Build the world. Shape the wind.*

An original first-person creative sandbox about connecting wind-powered machines in a garden of floating islands. Build with clay, stone, wood and copper, then follow the current from a turbine to a dark lantern.

[**Play Windkiln**](https://intrepion.github.io/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/) · [Run locally](#run-locally) · [Run benchmarks](#run-benchmarks) · [Measurements](docs/benchmarks/README.md) · [Architecture](docs/decisions/README.md) · [Development](CONTRIBUTING.md) · [Verification](docs/testing/README.md) · [Roadmap](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones)

![Windkiln title menu and floating windmill gardens](docs/sky-garden.png)

## Restore the lights

Walk across the bridge, follow the copper blocks from the windmill and place copper in the gap. When all three lamps glow, explore the outer islands or make a new circuit. The first garden is 64 blocks across, with 16 building materials and a nine-slot hotbar.

| Action | Controls |
|---|---|
| Walk, jump and fly | WASD, Space, F |
| Look, remove, place, sample | Mouse, left, right, middle click |
| Choose a block | 1–9, wheel, B on web or E on desktop |
| Undo, redo, respawn, pause | Z, Y, R, Escape |
| Save or load | Web pause menu or desktop F5 and F9 |

## Run locally

Single-player games work without a group server. Install [rustup](https://rustup.rs/) and start each section in the repository root. Cargo uses the Rust version and WebAssembly target in [rust-toolchain.toml](rust-toolchain.toml). The shell examples use Bash.

| Platform | What you can run |
|---|---|
| [Windows, macOS and Linux](#desktop) | Six desktop interfaces and optional [shared play](#join-from-desktop) |
| [Web](#web) | Offline play after first load, export, touch input, blueprints, challenge, group services and voice |
| [Group server](#group-server) | Invited groups, versioned saves, challenges, multiplayer and optional voice grants |
| [iOS](#ios) and [Android](#android) | Native controls, offline garden and local saves |

### Desktop

On Windows, macOS or Linux, run one command to build and launch the game. All six interfaces share the raw wgpu game renderer. Each has its own Cargo workspace and lockfile.

| Interface | Launch command |
|---|---|
| Raw wgpu (default) | `cargo run --release --locked --manifest-path clients/desktop/raw-wgpu/Cargo.toml` |
| GPUI | `cargo run --release --locked --manifest-path clients/desktop/gpui/Cargo.toml` |
| egui | `cargo run --release --locked --manifest-path clients/desktop/egui/Cargo.toml` |
| Slint | `cargo run --release --locked --manifest-path clients/desktop/slint/Cargo.toml` |
| Iced | `cargo run --release --locked --manifest-path clients/desktop/iced/Cargo.toml` |
| No UI (starts directly in the garden) | `cargo run --release --locked --manifest-path clients/desktop/no-ui/Cargo.toml` |

F5 saves to `windkiln.wkiln` in the working directory. F9 loads that file. See the [client matrix](CONTRIBUTING.md#client-matrix) for implementation details.

### Web

Install Node.js 26 LTS and npm. Install the matching WebAssembly bindings CLI once, then build and preview the site.

```bash
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd clients/web
npm ci
npm run build
npm run preview -- --host 127.0.0.1 --port 4331
```

Open [http://127.0.0.1:4331/](http://127.0.0.1:4331/) and choose **Play**. Wait for **Offline ready** before disconnecting. Leave the preview running for the group setup below. To stop it later, run `npm run preview -- stop` in `clients/web`.

### Group server

Install a C compiler for bundled SQLite and the Protocol Buffers compiler (`protoc`). With the [web preview](#web) running, open a second terminal at the repository root. Create an owner invitation, then start the server.

```bash
cargo run --locked --manifest-path server/Cargo.toml -- invite-owner
export WINDKILN_ORIGIN=http://127.0.0.1:4331
cargo run --locked --manifest-path server/Cargo.toml -- serve
```

In PowerShell, replace the `export` line with `$env:WINDKILN_ORIGIN = "http://127.0.0.1:4331"`.

Keep the printed one-time invitation private. Both Cargo commands use `windkiln.db` in the working directory. [Check server health](http://127.0.0.1:8787/health) in a browser and look for `OK`.

1. In the [local web game](http://127.0.0.1:4331/), choose **Play**, press **Escape** and open **World sync**.
2. Enter `http://127.0.0.1:8787` as the server address, paste the invitation and choose **Connect**.
3. Keep the default **World ID** of `garden` and choose **Upload world**. Choose **Join live** to play together.

Press **Ctrl+C** to stop the server. To restart, run the last two commands from the same directory. Reloading the web page ends your session in that tab. Run `invite-owner` again if you need a fresh owner invitation.

The browser origin must match `WINDKILN_ORIGIN` exactly, including the port. Omit the path and trailing slash from the variable. This setup runs on one computer. See the [server guide](server/README.md) for remote hosting, backups and optional [LiveKit voice](server/README.md#optional-self-hosted-voice).

### Join from desktop

After uploading `garden`, open **World sync → Pair another device or invite someone** in the browser. Choose **Builder** and **Create one-time invitation**. Each connection needs a fresh code.

Install CMake in addition to the server build tools. In a new Bash terminal, run the following block and paste the code at the hidden prompt.

```bash
(
  client=raw-wgpu
  cargo build --locked --manifest-path "clients/desktop/$client/Cargo.toml" --features online || exit 1
  read -rsp 'Invitation> ' ticket
  echo
  WINDKILN_INVITATION="$ticket" "clients/desktop/$client/target/debug/windkiln-$client" \
    --server http://127.0.0.1:8787 --world garden
)
```

For another interface, set `client` to `gpui`, `egui`, `slint`, `iced` or `no-ui`. See [shared desktop play](clients/desktop/online/README.md) for permissions and reconnecting.

### iOS

On macOS, install Xcode 16 or newer with an iOS 17 or newer simulator, XcodeGen and Python 3. For an Apple Silicon Mac, run the commands below. On Intel, replace `aarch64-apple-ios-sim` with `x86_64-apple-ios`.

```bash
rustup target add aarch64-apple-ios-sim
clients/ios/build.sh
open clients/ios/Windkiln.xcodeproj
```

In Xcode, select the **Windkiln** scheme and an iPhone simulator, then press **⌘R**. See the [iOS guide](clients/ios/README.md) for device builds and signing.

### Android

Install JDK 21, Gradle 9.9.4, Python 3, Android SDK 37, Build Tools 36.0.0, Platform Tools (`adb`) and NDK r28 or newer. Set `ANDROID_HOME` and `ANDROID_NDK_HOME` to the SDK and NDK directories. Start an ARM64 or x86-64 emulator or connect an authorized device running Android 8.0 (API 26) or newer.

```bash
cargo install cargo-ndk --version 4.1.2 --locked
rustup target add aarch64-linux-android x86_64-linux-android
clients/android/build.sh
adb install -r clients/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n io.github.intrepion.windkiln/.GardenActivity
```

Rerun the platform build script after changing Rust code. See the [Android guide](clients/android/README.md) for build outputs and device checks.

## More ways to play

- In the browser, pause and choose **Blueprints**. Aim at two opposite corners or type their coordinates. Copy, rotate and paste a selection of up to 4,096 cells. Pasting copies air as well. Keep a backup before large edits. You can undo eight batches in the open garden.
- Choose **Mill challenge** for a timed run. You have one copper placement to light all three lamps in 60 seconds. The original garden returns afterward. If you connect to a group, use **Submit replay** to share the run. The server verifies it before posting a time.
- To build with friends, use the [group server guide](server/README.md). Browser players can upload, restore and share gardens. Desktop players can [join over HTTP/2](clients/desktop/online/README.md). Optional encrypted voice is available in the browser during shared play.

## Run benchmarks

Run the setup and all four suites in order from the repository root in one Bash terminal. For a single suite, run the setup and just that suite’s block. Use [rustup](https://rustup.rs/) and an idle machine. Keep profilers and coverage instrumentation off. These benchmarks use standalone release executables.

### Setup

Choose a `WINDKILN_RIG` label for your machine, power mode and graphics configuration. Use the same label only when those conditions match. Reports go into `target/benchmarks/before/`. Repeating the commands overwrites those files. For a second run, repeat the setup with `after` in place of `before`.

```bash
export WINDKILN_RIG=local-performance
out=target/benchmarks/before
mkdir -p "$out"
ext=
if [[ "$OSTYPE" == msys* ]]; then ext=.exe; fi
bench="benchmarks/orchestrator/target/release/windkiln-bench$ext"
cargo build --release --locked --manifest-path benchmarks/orchestrator/Cargo.toml \
  --target-dir benchmarks/orchestrator/target
```

### 1. Engine replay

Measure startup, world generation and simulation over ten launches of 60,000 ticks. The runner discards a warm-up launch and checks that every run finishes with the same world hash (currently `9d90a2e952a46e33`). The JSON includes executable size, elapsed time, CPU time and peak memory where available.

```bash
cargo build --release --locked -p windkiln-engine --target-dir target
"$bench" run 10 60000 "target/release/windkiln-replay$ext" > "$out/engine.json"
cargo tree --locked -p windkiln-engine --edges normal,build > "$out/engine-tree.txt"
```

### 2. Terrain storage and meshing

Compare six storage encodings and three meshers on four worlds. Expect 84 data rows. The [terrain guide](benchmarks/terrain/README.md) explains the CSV columns, timing units and optional CPU pinning.

```bash
cargo run --release --locked --manifest-path benchmarks/terrain/Cargo.toml > "$out/terrain.csv"
```

### 3. Multiplayer

Install a C compiler and `protoc`. Each [16-player trial](benchmarks/group/README.md) starts its own server on a random loopback port with a temporary SQLite database. Each JSON file summarizes 320 measured edits, including the time to reach the author and the last peer. Expect 5,632 verified deliveries per trial including warm-up.

```bash
(
  set -e
  export CARGO_TARGET_DIR="$PWD/benchmarks/group/target"
  cargo build --release --locked --manifest-path server/Cargo.toml
  cargo build --release --locked --manifest-path benchmarks/group/Cargo.toml
  for trial in 1 2 3; do
    "$CARGO_TARGET_DIR/release/windkiln-group$ext" --samples 320 > "$out/group-$trial.json"
  done
)
```

### 4. Desktop interfaces

Build all six clients into the directory the runner scans. On Linux, install Python 3, Sway, system fonts, software OpenGL and a Wayland library with microsecond log timestamps. The runner starts a private 1280 × 720 display. It records process metrics, dependency counts and frame submission intervals for 12 launches of 120 frames per interface. Submission timing excludes physical display latency.

```bash
(
  set -e
  clients=()
  for ui in no-ui raw-wgpu egui iced slint gpui; do
    cargo build --release --locked --manifest-path "clients/desktop/$ui/Cargo.toml" --target-dir target
    cargo tree --locked --manifest-path "clients/desktop/$ui/Cargo.toml" --edges normal,build > "$out/$ui-tree.txt"
    clients+=("target/release/windkiln-$ui$ext")
  done
  if [[ "$OSTYPE" == linux* ]]; then
    python3 tools/desktop_bench.py --runs 12 --frames 120 > "$out/desktop.json"
  else
    "$bench" run 12 120 "${clients[@]}" > "$out/desktop.json"
  fi
)
```

On macOS and Windows (Git Bash), the second path opens game windows and collects process metrics only. Keep the display and graphics settings fixed. See [desktop methodology](docs/benchmarks/README.md#six-desktop-interfaces) for the comparison limits.

### Compare results and analyze frames

- **Compare engine revisions** on Linux or macOS with `tools/compare-replay.sh main` from a feature branch. Install Git, `tar` and `jq`. Replace `main` with any compatible local Git revision. The script runs 12 paired trials of 600,000 ticks and writes `base.json`, `head.json` and `both.json` under `target/process-comparison/`.
- **Compare saved reports** after recording both runs. Use `"$bench" compare target/benchmarks/before/engine.json target/benchmarks/after/engine.json`. For desktop, replace both filenames with `desktop.json`. Use the same rig, compiler and workload with at least ten launches per binary. The command exits successfully without output when the [regression checks](docs/benchmarks/README.md#regression-checks) pass.
- **Summarize a frame trace** with `"$bench" frames intervals.txt > "$out/frames.json"`. Supply one positive frame interval in milliseconds per line. Record whether the source measured submission or presentation.

### Browser replay and published results

Open the [benchmark dashboard](https://intrepion.github.io/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/benchmarks/) to explore the recorded desktop results. Choose **Run 600 ticks** or open the [local replay](http://127.0.0.1:4331/play/?replay=600) after starting the [web preview](#web). The expected hash is `b9cdc4ad853cd39b`. This checks simulation consistency. For the planned workloads and device measurements, see [issue #12](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/issues/12).

## Project status

Run `cargo run --release --locked -p windkiln-engine --bin windkiln-replay` to play back the first windmill solution headlessly.

In development. The [decision records](docs/decisions/README.md) describe the agreed design. Open issues track work still to be delivered. Performance targets are provisional until measured with the same workloads on identified machines.

## License

Original source and documentation use the [MIT license](LICENSE). Original creative assets use [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See the [provenance register](assets/README.md).
