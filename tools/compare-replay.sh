#!/usr/bin/env bash
# Run base and proposed code in the same environment, alternating each pair.
set -euo pipefail
ref=${1:?usage: compare-replay.sh <base-revision>}
output=target/process-comparison
mkdir -p "$output"
before=$(mktemp -d)
trap 'rm -rf "$before"' EXIT
git archive "$ref" -- Cargo.lock Cargo.toml crates | tar -xf - -C "$before"
cargo build --locked --release -p windkiln-engine --manifest-path "$before/Cargo.toml" --target-dir "$before/target"
cargo build --locked --release -p windkiln-engine --target-dir target
cargo build --locked --release --manifest-path benchmarks/orchestrator/Cargo.toml --target-dir benchmarks/orchestrator/target
bench=benchmarks/orchestrator/target/release/windkiln-bench
export WINDKILN_RIG="${WINDKILN_RIG:-same-runner-${GITHUB_RUN_ID:-local}}"
"$bench" run 12 600000 "$before/target/release/windkiln-replay" target/release/windkiln-replay > "$output/both.json"
jq --arg revision "$(git rev-parse "$ref")" '.commit=$revision | .variants=[.variants[0]]' "$output/both.json" > "$output/base.json"
jq '.variants=[.variants[1]]' "$output/both.json" > "$output/head.json"
jq '.variants[] | {bytes,summary}' "$output/both.json"
# A deterministic size increase blocks the PR. Shared runner timing alerts
# need confirmation on a reference machine before they can block a release.
jq -e '.variants[1].bytes <= .variants[0].bytes * 1.05' "$output/both.json"
if ! "$bench" compare "$output/base.json" "$output/head.json"; then
  if [[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]; then
    echo '::warning::Check the process comparison artifact for a possible performance regression.'
  else
    exit 1
  fi
fi
