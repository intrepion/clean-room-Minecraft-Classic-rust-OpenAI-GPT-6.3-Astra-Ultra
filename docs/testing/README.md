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
