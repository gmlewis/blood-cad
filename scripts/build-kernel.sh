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

export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-15.0}

if [ -n "${SOLIDCORE_ROOT:-}" ]; then
    # Cargo path dependencies are fixed in kernel/Cargo.toml; generate an equivalent manifest
    # pointing at SOLIDCORE_ROOT in a scratch directory so the checked-in manifest stays portable.
    crates_abs=$(CDPATH= cd -- "$crates" && pwd)
    manifest_dir=$(mktemp -d "${TMPDIR:-/tmp}/bloodcad-kernel-manifest.XXXXXX")
    trap 'rm -rf "$manifest_dir"' EXIT
    cat > "$manifest_dir/Cargo.toml" <<EOF
[package]
name = "bloodcad_kernel"
version = "0.1.0"
edition = "2021"
description = "C ABI bridge from blood-cad to the SolidCore B-rep kernel"
license = "Apache-2.0"
publish = false

[lib]
name = "bloodcad_kernel"
crate-type = ["staticlib"]
path = "$repo/kernel/src/lib.rs"

[dependencies]
solidcore-ops = { path = "$crates_abs/solidcore-ops", features = ["all-fixes"] }
solidcore-step = { path = "$crates_abs/solidcore-step" }
solidcore-tess = { path = "$crates_abs/solidcore-tess" }
solidcore-record = { path = "$crates_abs/solidcore-record" }

[profile.release]
opt-level = 3
debug = false
panic = "abort"
EOF
    CARGO_TARGET_DIR="$repo/kernel/target" cargo build --release --manifest-path "$manifest_dir/Cargo.toml"
else
    cd "$repo/kernel"
    cargo build --release
fi

mkdir -p "$repo/pkg/kernel/vendor/lib"
cp "$repo/kernel/target/release/libbloodcad_kernel.a" "$repo/pkg/kernel/vendor/lib/libbloodcad_kernel.a"
echo "Installed $repo/pkg/kernel/vendor/lib/libbloodcad_kernel.a"
