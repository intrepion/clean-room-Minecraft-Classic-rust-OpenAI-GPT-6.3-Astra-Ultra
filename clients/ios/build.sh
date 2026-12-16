#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
swift test --enable-code-coverage
python3 check-coverage.py "$(swift test --show-codecov-path)"
./check-bridge.sh
sdk=${SDK:-iphonesimulator}
case "$sdk" in
  iphonesimulator)
    destination="generic/platform=iOS Simulator"
    arch=$(uname -m)
    if [[ "$arch" = arm64 ]]; then target=aarch64-apple-ios-sim; else target=x86_64-apple-ios; fi
    ;;
  iphoneos)
    destination="generic/platform=iOS"
    arch=arm64
    target=aarch64-apple-ios
    ;;
  *) echo "SDK must be iphonesimulator or iphoneos" >&2; exit 2 ;;
esac
bridge="$PWD/../../crates/mobile"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
cargo build --manifest-path "$bridge/Cargo.toml" --locked --target "$target" --release
out=$(cargo metadata --manifest-path "$bridge/Cargo.toml" --format-version=1 --no-deps --locked | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
mkdir -p "lib/$sdk"
cp "$out/$target/release/libwindkiln_mobile.a" "lib/$sdk/"
xcodegen generate
xcodebuild -project Windkiln.xcodeproj -scheme Windkiln -configuration Release \
  -sdk "$sdk" -destination "$destination" -derivedDataPath DerivedData \
  ARCHS="$arch" CODE_SIGNING_ALLOWED=NO build
