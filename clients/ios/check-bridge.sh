#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
bridge="$PWD/../../crates/mobile"
cargo build --manifest-path "$bridge/Cargo.toml" --locked
lib=$(cargo metadata --manifest-path "$bridge/Cargo.toml" --format-version=1 --no-deps --locked | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug
mkdir -p .build
swiftc -import-objc-header "$bridge/include/windkiln.h" -L "$lib" -lwindkiln_mobile \
    -Xlinker -rpath -Xlinker "$lib" Sources/Snapshot.swift BridgeTests/main.swift -o .build/check-bridge
.build/check-bridge
