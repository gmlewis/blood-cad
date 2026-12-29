#!/bin/sh
# Build the SolidCore C ABI bridge (kernel/) and install it where the Blood `kernel` package
# links it from: pkg/kernel/vendor/lib/libbloodcad_kernel.a.
#
# Prerequisites:
#   - Rust toolchain >= 1.88 (SolidCore pins 1.100.1)
#   - SolidCore crates at ../storytold/solidcraft/solidcore relative to this repository,
#     or set SOLIDCORE_ROOT=/path/to/solidcraft/solidcore
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

if [ -n "${SOLIDCORE_ROOT:-}" ]; then
    crates="$SOLIDCORE_ROOT/crates"
else
    crates="$repo/../../storytold/solidcraft/solidcore/crates"
fi

if [ ! -d "$crates/solidcore-ops" ]; then
    echo "SolidCore crates not found at $crates" >&2
    echo "Use a SolidCraft checkout beside this repository, or set SOLIDCORE_ROOT to its solidcore/ directory." >&2
    exit 1
fi

cd "$repo/kernel"
if [ -n "${SOLIDCORE_ROOT:-}" ]; then
    echo "Using SolidCore at $SOLIDCORE_ROOT (Cargo.toml paths are relative; edit kernel/Cargo.toml to match a non-default location)" >&2
fi
export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-15.0}
cargo build --release

mkdir -p "$repo/pkg/kernel/vendor/lib"
cp target/release/libbloodcad_kernel.a "$repo/pkg/kernel/vendor/lib/libbloodcad_kernel.a"
echo "Installed $repo/pkg/kernel/vendor/lib/libbloodcad_kernel.a"
