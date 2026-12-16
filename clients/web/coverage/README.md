# Browser coverage

Run `npm run build:wasm` first. From clients/web with the local server built and the LiveKit server binary available, run

```sh
WINDKILN_SERVER_BIN="$PWD/../../server/target/debug/windkiln-server" \
WINDKILN_TEST_LIVEKIT="$(command -v livekit-server)" npm run test:coverage
```

The runner rebuilds an isolated site on port 4379. A Vite pre-transform uses Istanbul 6.0.3 to insert counters in original TypeScript before bundling. Chromium drives the same Playwright scenarios including touch, offline restore, live play and the explicit challenge upload. Use the uninstrumented production build for rendering and timing measurements.

Every implementation file under src/game receives a line and branch denominator. Unloaded code counts as uncovered, including private-room.ts if the voice relay never connects. Branchless files have no branch ratio. The separate Node voice unit tests do not contribute to this browser score. The gate includes a local voice test with synthetic microphones and a temporary relay. Ordinary production tests skip this fixture when its executable is unavailable. Rust, generated bindings, dependencies, service worker, Astro templates, CSS and test infrastructure are outside this TypeScript component.

Read per-file counts in .astro/coverage/summary.json and the Istanbul map in .astro/coverage/coverage.json. Review counter changes against coverage/baseline.json. Baseline updates require an explicit reviewed change. To detect a lowered threshold, supply WK_COVERAGE_BASE with a path to the base revision's JSON.
