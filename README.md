# Windkiln

*Build the world. Shape the wind.*

An original first-person creative sandbox about connecting wind-powered machines in a garden of floating islands. Build with clay, stone, wood and copper, then follow the current from a turbine to a dark lantern.

[**Play Windkiln**](https://intrepion.github.io/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/) · [Run locally](#run-locally) · [Measurements](docs/benchmarks/README.md) · [Architecture](docs/decisions/README.md) · [Development](CONTRIBUTING.md) · [Verification](docs/testing/README.md) · [Roadmap](https://github.com/intrepion/clean-room-Minecraft-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones)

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

## Project status

Run `cargo run --release --locked -p windkiln-engine --bin windkiln-replay` to play back the first windmill solution headlessly.

In development. The [decision records](docs/decisions/README.md) describe the agreed design. Open issues track work still to be delivered. Performance targets are provisional until measured with the same workloads on identified machines.

## License

Original source and documentation use the [MIT license](LICENSE). Original creative assets use [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See the [provenance register](assets/README.md).
