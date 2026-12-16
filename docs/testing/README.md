# Verification

Aim for 100% project-owned executable lines and branches. Compare exact fractions per component. Missing reports fail. A branchless module has no branch score. Use the same compiler, feature set, test suite and path filters on both sides. Check changes to coverage thresholds against the base revision. Never silently lower a baseline.

| Public boundary | Evidence | Separate check |
|---|---|---|
| Tick and replay | Hashes, physics and command order | Pixels and latency |
| World storage | Round trips, malformed input and migrations | Power-loss recovery |
| Renderer | Surface equivalence, winding, UI layout | Hardware frame pacing |
| Client | Play, edit, persist, resume and screenshot | Device permissions |
| Server | Session, permissions, conflicts and replay verdict | Sustained load |
| Benchmark tools | Reproducible reports and regression decisions | Physical calibration |

Rust line coverage uses stable LLVM tools. Keep branch reports in a separate pinned nightly job. Branch counters omit some Rust decisions, so test errors, match arms and propagation explicitly. Check Swift lines with Xcode and decision paths with tests where branch instrumentation is unavailable. Keep Android JVM and device reports separate. Avoid aggregating test runners with differing measurement scopes.

## Exclusions

The Rust checker only counts each component's src directory. Other paths contain integration tests, external dependencies or generated build outputs. The exclusion register tracks exceptions and substitute checks. Report missing platform execution as a gap. Keep mutation, property, replay, fuzz, fault, integration, browser, screenshot and soak suites distinct from production performance measurements.

## Mutation evidence

For the first wind module trial, run `cargo mutants -p windkiln-engine --file crates/engine/src/wind.rs --jobs 2 --no-shuffle` with cargo-mutants 27.1.0. The first pass caught 39/42 mutations. Testing all six directions and the highest legal block ID caught the remaining three on the second pass. This sample covers the wind module alone. Broader scheduled results are stored as workflow artifacts.

## Platform scope

The default desktop-runtime coverage measures input, layout and replay. The window feature is tested separately through native builds and gameplay replays. Renderer coverage includes the GPU submission path in the denominator even on CPU-only runners. Its low initial coverage flags a real gap. Browser tests exercise the actual shader, WebAssembly bridge, screen controls, touch, offline cache and a portable save through Playwright. The screenshot check measures distinct plant and terracotta regions outside the interface. An empty or single-color canvas must fail. Extend to per-driver golden captures before qualifying a release.

## Current gates

Run the exact command arguments from the Verify workflow. A clean temporary target directory per package and metric prevents stale executables from contributing a second copy of a changed file. Compare each report to its own [floor](../../tools/coverage/), then compare proposed floors to the base branch. The line and branch compiler versions differ. Some targets also emit different branch denominators. The renderer's x86-64 Linux floor includes GPU submission branches that the local ARM64 compiler omitted.

| Scope | Covered lines | Covered instrumented branches |
|---|---:|---:|
| Engine | 819 / 824 | 226 / 230 |
| Prediction and challenge replay | 99 / 99 | 16 / 16 |
| Mobile Rust API on a host without GPU surface | 114 / 114 | 18 / 18 |
| Desktop input and menus | 194 / 195 | 26 / 26 |
| Desktop networking | 217 / 251 | 51 / 72 |
| Server | 780 / 828 | 126 / 162 |
| Benchmark orchestrator | 232 / 241 | 49 / 62 |
| Terrain experiment | 276 / 470 | 57 / 60 |
| Rendering, Linux ARM64 | 262 / 708 | 150 / 166 |

The web suite compares [per-file TypeScript floors](../../clients/web/coverage/baseline.json) from a separate instrumented build. The worker and site published to Pages always come from the production job. The 640 × 400 scene reference shows seed 42 at tick 30. A separate test compares the native and browser digest at tick 600. Review the actual screenshot and diff before accepting any new golden. The screenshot threshold allows 1.5% of pixels outside a per-pixel tolerance of 0.18.

Android checks the JVM movement and file helpers with JaCoCo. SwiftPM checks the equivalent Swift source lines and branches when present. The Linux Swift toolchain did not export branch counters. These checks measure a defined subset of each app. Device-only behavior and exclusions are listed in [the register](exclusions.json). See the iOS and Android guides for remaining manual checks.

## Interface tests

Each desktop executable has a separate baseline. The scheduled and manual Extended tests workflow checks all six on Linux, including the explicitly requested GPUI adapter tests. Unit tests compiled into the application source contribute to the Rust counters. Shared test helpers and integration tests outside src are excluded after normalizing paths.

| Desktop overlay | Lines | Branches |
|---|---:|---:|
| no-ui | 13 / 16 | None emitted |
| raw-wgpu | 18 / 21 | None emitted |
| egui | 152 / 157 | 14 / 16 |
| GPUI | 156 / 167 | 10 / 12 |
| Slint | 68 / 74 | 2 / 2 |
| Iced | 111 / 114 | 8 / 8 |

The shared panel test paints the title, game, pause and block picker at 1280 × 720 and 640 × 480. It checks pixel buffer dimensions, placement, visible content, unchanged repaints and world state. It runs outside the release timing experiments.
