# Develop Windkiln

Use a GitHub issue and a short-lived branch such as `codex/2-fixed-step`. Begin with one observable failure. Run the smallest implementation that passes it, then review the design. A bug fix includes its reproduction. Keep generated outputs, local data and secrets out of commits.

Run `python3 -m unittest discover -s tools -v` from the checkout to verify coverage policy. Use rustup, the checked-in toolchain and locked Cargo builds. Keep each desktop executable in an independent workspace with its own lockfile. Use the same release profile and shared paths when comparing implementations.

Include before and after evidence, applicable decision records, recovery instructions and known gaps in each draft pull request. Make it ready after verification. Squash through GitHub when required checks pass. Use semantic versions, version saves and protocols separately, and list migration requirements in the changelog.

## Planned sequence

| Milestone | Product check |
|---|---|
| M0 | Governance, repeatable checks and component coverage |
| M1 · 0.1 | Deterministic headless replay and portable save |
| M2 · 0.2 | Offline desktop garden with raw wgpu |
| M3 · 0.3 | Offline web game and Pages deployment |
| M4 · 0.4 | Six desktop variants and comparisons |
| M5 · 0.5 | Swift and Kotlin device builds |
| M6 · 0.6 | Optional saves, accounts and challenge scores |
| M7 · 0.7–0.8 | Cooperative play, voice and mechanisms |
| M8 · 0.9–1.0 | Device budgets, release qualification and signed distribution |

Release candidates require versioned binaries, checksums, a dependency inventory, benchmark provenance, compatible save versions and documented limitations. Keep store publishing and commercial hosting separate.

## Repeat a garden run

Install rustup. Cargo reads the pinned stable compiler from rust-toolchain.toml.

```sh
cargo test -p windkiln-engine --locked
cargo run --release --locked -p windkiln-engine --bin windkiln-replay -- --seed 42 --ticks 600 --expect b9cdc4ad853cd39b
```

The recording flies to a missing link, places copper, undoes the edit and restores it. A changed digest needs a compatibility explanation. A snapshot records 64³ voxels in X/Z/Y order, tick, fixed-point motion, selection and bounded undo history. WKIL v1 uses little-endian numbers, length-bounded runs and an FNV-1a checksum for damage detection. Treat saves as untrusted regardless of checksum.

For local coverage install cargo-llvm-cov 0.9.4 and run `rustup toolchain install nightly-2026-12-16 --profile minimal --component llvm-tools-preview` followed by `tools/verify-coverage.sh engine Cargo.toml -p windkiln-engine`. Inspect target/coverage and ratchet the numerator and denominator in tools/coverage for sustained gains. The base-branch guard rejects lower or missing baselines.

## Play in a browser

Install Node 26 LTS, npm and rustup. From the root run the commands below. The generated JavaScript bindings and wasm live under clients/web/public/game and stay out of Git.

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd clients/web
npm ci
npm run build
npm run check
npm run preview
```

The preview server prints a local URL. Launch once online and wait for the offline indication. Export a copy from the pause menu to move a world. A cached page and local saves can both disappear when the browser clears site data.

Run `npx playwright install chromium` and `npm run test:e2e` in clients/web. To test the Pages path, set `BASE_PATH` to the slash-delimited repository name before building and testing. Set `WINDKILN_SERVER_BIN` to the absolute path of the locally built server for the live sync test. Never pass real invitations or databases to CI.

## Desktop and bindings

Use `cargo test --locked --manifest-path clients/desktop/runtime/Cargo.toml` for controls and `cargo test -p windkiln-rendering --locked` for geometry. Each client has its own Cargo.lock. Try `cargo run --release --manifest-path clients/desktop/no-ui/Cargo.toml --locked -- --seed 42 --ticks 600` for a graphical replay without interface rendering. All six desktop clients print the final digest when replaying.

## Client matrix

All six desktop executables use the winit event loop, the raw wgpu game renderer, shared commands and a common layout. Replace the client name in the command below. With the exception of no-ui, each displays a play menu, live readout, block selection and pause actions.

```sh
cargo run --locked --release --manifest-path clients/desktop/raw-wgpu/Cargo.toml
```

| Workspace | Interface path |
|---|---|
| no-ui | Direct play and keyboard control, no HUD or menus |
| raw-wgpu | Default, submits geometry through the shared renderer |
| egui | Tessellated panel drawn on CPU to avoid coupling wgpu major versions |
| iced | Iced widgets, tiny-skia software panel |
| slint | Slint software renderer with an offscreen window |
| gpui | Headless GPUI window, wgpu readback for the interface panel |

GPUI exposes its headless interface through test-support. This feature stays in the release graph. The extra rendering device and panel transfer count toward GPUI's overhead. Offscreen variants cache unchanged panels and share hit testing with the default. Run the GPUI pixel test explicitly on a host with fonts and a wgpu adapter using `cargo test --manifest-path clients/desktop/gpui/Cargo.toml --locked -- --ignored`. See [desktop measurements](docs/benchmarks/README.md#six-desktop-interfaces).

[Swift and iOS](clients/ios/README.md) and [Kotlin and Android](clients/android/README.md) have native controls and local saves. The shared [mobile bridge](crates/mobile/src/lib.rs) keeps views on their UI thread and uses opaque handles. The Android build packages JNI libraries. The iOS build links a static library and generates an Xcode project.

## Optional services and quality gates

Use [the group server](server/README.md) for sync, verified challenge scores and co-op, and [the online desktop build](clients/desktop/online/README.md) for native connections. Install a Protocol Buffers compiler before building the server. Only point browser tests at a locally built executable. They start short-lived hosts with temporary databases.

From the root, run the following with a locally installed LiveKit server. The tests start a loopback relay with temporary credentials and synthetic audio. Leave ports 17930 through 17932 available. Run the two suites sequentially on a single machine.

```sh
cargo build --manifest-path server/Cargo.toml --locked
export WINDKILN_SERVER_BIN="$PWD/server/target/debug/windkiln-server"
export WINDKILN_TEST_LIVEKIT="$(command -v livekit-server)"
cd clients/web
npm ci
npm run build
npm run check
npx playwright install chromium
npm run test:e2e
npm run test:coverage
```

The web compiler stays at TypeScript 6.0.3 while @astrojs/check 0.9.12 supports major versions 5 and 6. Node and its type definitions use the 26 LTS line. Recheck peer requirements on upgrade. Run tests with the compiler recorded in the lockfile. See [coverage methodology](docs/testing/README.md) for alternative test builds and exclusions.

## Local desktop package

Run `python3 tools/bundle.py` at the root with Python 3.11 or newer. Use a clean checkout, a native Rust target and the default release settings. The script builds the raw wgpu client and creates an unsigned ZIP and SHA-256 sidecar under target/distribution. Extract the archive into a writable folder before starting the application. F5 writes windkiln.wkiln in the current directory.

The ZIP includes checksums for each file, the repository license and attribution, and a dependency inventory of normal and build dependencies with their Cargo checksums, declared licenses, upstream URLs and bundled notices. The JSON graph covers the Rust build on that host. OS libraries and graphics drivers must be tracked separately. Packaging sorts the files and fixes ZIP timestamps. Reproducible archives still depend on identical executable and input bytes. Before publishing a signed release, review dependencies and device compatibility. The Verify workflow builds unsigned packages on Linux, Windows, Intel Mac and Apple Silicon. See the [notice sources](tools/notices/README.md) for crates distributed without their own license file.
