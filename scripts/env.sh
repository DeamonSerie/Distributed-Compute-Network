#!/usr/bin/env bash
# Source this file to put the headstart-patched toolchain on PATH for the
# current shell:
#
#   source scripts/env.sh
#
# The build lives at $HOME/tools/headstart by default; override with
# HEADSTART_DIR.

HEADSTART_DIR="${HEADSTART_DIR:-$HOME/tools/headstart}"
RUST_SRC_DIR="${RUST_SRC_DIR:-$HEADSTART_DIR/rust}"

export RUSTC="${RUSTC:-$RUST_SRC_DIR/build/host/stage1/bin/rustc}"
export DCN_CARGO="${DCN_CARGO:-$RUST_SRC_DIR/../cargo/target/debug/cargo}"

# Prefer the patched cargo when it exists, otherwise fall back to stock.
if [ -x "$DCN_CARGO" ]; then
    export CARGO="$DCN_CARGO"
else
    export CARGO="${CARGO:-cargo}"
fi

# Put the patched rustc first on PATH when it exists.
if [ -x "$RUSTC" ]; then
    export PATH="$(dirname "$RUSTC"):$PATH"
fi

echo "RUSTC=$RUSTC"
echo "CARGO=$CARGO"
