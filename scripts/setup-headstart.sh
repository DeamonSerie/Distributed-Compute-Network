#!/usr/bin/env bash
# Builds the headstart-patched rustc and cargo from source.
#
# This is a long, disk-heavy operation (~1.5-3 hours on a 4-core box, ~35 GB).
# It clones PowderworksCode/headstart into $HOME/tools/headstart and builds
# stage1. The patched toolchain is then selected with scripts/env.sh.
#
# Stock stable Rust (1.99+) is always sufficient to build this workspace;
# headstart is only needed to exercise the pipeline.

set -euo pipefail

HEADSTART_DIR="${HEADSTART_DIR:-$HOME/tools/headstart}"
RUST_SRC_DIR="${RUST_SRC_DIR:-$HEADSTART_DIR/rust}"

if [ ! -d "$HEADSTART_DIR/.git" ]; then
    mkdir -p "$(dirname "$HEADSTART_DIR")"
    git clone https://github.com/PowderworksCode/headstart.git "$HEADSTART_DIR"
fi

cd "$HEADSTART_DIR"
if [ ! -d rust ]; then
    git submodule update --init --recursive
fi

cd "$RUST_SRC_DIR"
# Build the patched compiler. `x.py` is the standard rust build driver.
python3 x.py build 2>&1 | tail -20

echo "headstart built; point RUSTC/CARGO at the stage1 binaries (see scripts/env.sh)"
