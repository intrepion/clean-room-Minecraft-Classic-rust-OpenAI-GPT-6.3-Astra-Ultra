#!/usr/bin/env bash
# Limit package resolution to Ubuntu on disposable GitHub-hosted runners.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted ]]
if [[ -f /etc/apt/sources.list.d/ubuntu.sources ]]; then
  # Playwright invokes apt again when installing browser dependencies.
  sudo tee /etc/apt/apt.conf.d/99windkiln >/dev/null <<'APT'
Dir::Etc::sourcelist "/etc/apt/sources.list.d/ubuntu.sources";
Dir::Etc::sourceparts "-";
APT
fi
sudo apt-get -o Acquire::Retries=3 update -qq
sudo apt-get install -y "$@"
