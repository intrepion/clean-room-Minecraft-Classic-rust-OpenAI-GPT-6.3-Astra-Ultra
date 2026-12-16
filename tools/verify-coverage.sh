#!/usr/bin/env bash
# Usage: tools/verify-coverage.sh BASELINE_ID MANIFEST [extra cargo llvm-cov options]
set -euo pipefail
id=$1
manifest=$2
shift 2
mkdir -p target/coverage
# A previous package's test executable can contain older instances of
# the same source. LLVM then counts both revisions in one denominator.
scratch=$(mktemp -d "$PWD/target/llvm-cov-$id.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT
for metric in lines branches; do
  export CARGO_LLVM_COV_TARGET_DIR="$scratch/$metric"
  toolchain=(+1.100.1)
  options=()
  if [[ $metric == branches ]]; then
    toolchain=(+nightly-2026-12-16)
    options=(--branch)
  fi
  report="target/coverage/$id-$metric.json"
  cargo "${toolchain[@]}" llvm-cov --no-clean --locked --manifest-path "$manifest" \
    "${options[@]}" --json --summary-only --output-path "$report" "$@"
  python3 tools/coverage_gate.py "tools/coverage/$id.json" "$report" --metric "$metric"
done
