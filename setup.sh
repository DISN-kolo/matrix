#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export PATH="$CARGO_HOME/bin:$PATH"

if ! command -v rustup > /dev/null; then
    installer="$(mktemp)"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$installer"
    sh "$installer" -y --no-modify-path --default-toolchain none
    rm -f "$installer"
fi

# Installs the toolchain from rust-toolchain.toml if it is missing
cargo --version
