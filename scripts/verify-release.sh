#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd -- "$repo_root"
bash scripts/build.sh
python3 scripts/ops/check_abi.py
python3 -m unittest discover -s scripts/ops -p 'test_*.py'
cargo test -p rosca --locked
ROSCA_TEST_RELEASE_WASM=1 cargo test -p rosca --locked -- \
  --skip lifecycle_test::native_all_durations_both_cohorts_and_february
cargo test -p rosca --locked \
  lifecycle_test::wasm_all_durations_both_cohorts_and_february -- --ignored --exact
