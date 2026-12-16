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
