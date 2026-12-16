#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
out="$PWD/app/src/main/jniLibs"
(
  cd ../../crates/mobile
  cargo ndk --platform 26 -t arm64-v8a -t x86_64 -o "$out" build --locked --release
)
gradle --no-daemon :app:createDebugUnitTestCoverageReport :app:assembleDebug :app:assembleRelease
python3 check-coverage.py
