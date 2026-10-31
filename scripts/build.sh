#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd -- "$repo_root"
# This checked-in file contains build versions only; never put credentials here.
source config/toolchain.env

check_version() {
    local executable="$1" expected="$2" output name actual details
    output="$("$executable" --version)"
    read -r name actual details <<< "$output"
    if [[ "$name" != "$executable" || "$actual" != "$expected" ]]; then
        printf 'Expected %s %s; found %s\nSelect the versions in config/toolchain.env.\n' \
            "$executable" "$expected" "$output" >&2
        exit 1
    fi
}

check_version rustc "$ROSCA_RUST_VERSION"
check_version cargo "$ROSCA_CARGO_VERSION"
check_version stellar "$ROSCA_STELLAR_CLI_VERSION"

exec stellar contract build --locked "$@"
