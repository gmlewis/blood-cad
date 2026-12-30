#!/bin/sh
# Build the vendored Rust GPUI shim used by the GUI studios
# (vendor/blood-gpui/native/gpui_shim -> native/gpui_shim/target/release/libgpui_shim.a).
# The archive also contains Rust std's strong `rust_eh_personality` symbol; weakening it
# lets binaries link both this archive and libbloodcad_kernel.a (another Rust staticlib)
# under both dev and release Blood link flags on macOS and Linux.
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo/vendor/blood-gpui/native/gpui_shim"
cargo build --release

lib_dir="$repo/vendor/blood-gpui/native/gpui_shim/target/release"
lib="$lib_dir/libgpui_shim.a"

weaken_symbols() {
    tool=$1
    shift
    "$tool" --weaken-symbol=rust_eh_personality \
        --weaken-symbol=_rust_eh_personality "$@"
}

weaken_archive_members() {
    tool=$1
    work=$(mktemp -d "${TMPDIR:-/tmp}/gpui-weak.XXXXXX") || return 1
    if ! (cd "$work" && ar x "$lib"); then
        rm -rf "$work"
        return 1
    fi
    status=0
    for obj in "$work"/*; do
        [ -f "$obj" ] || continue
        if ! weaken_symbols "$tool" "$obj" >/dev/null 2>&1; then
            status=1
            break
        fi
    done
    if [ "$status" = 0 ]; then
        rm -f "$lib"
        if ! (cd "$work" && ar rcs "$lib" ./* >/dev/null 2>&1); then
            status=1
        fi
        ar s "$lib" >/dev/null 2>&1 || true
    fi
    rm -rf "$work"
    return "$status"
}

if [ -f "$lib" ]; then
    weakened=0
    for tool in llvm-objcopy objcopy; do
        if command -v "$tool" >/dev/null 2>&1; then
            tmp="$lib.tmp.$$"
            if weaken_symbols "$tool" "$lib" "$tmp" >/dev/null 2>&1; then
                mv "$tmp" "$lib"
                weakened=1
                break
            fi
            rm -f "$tmp"
            if weaken_archive_members "$tool"; then
                weakened=1
                break
            fi
        fi
    done
    if [ "$weakened" = 0 ]; then
        echo "build-gpui.sh: warning: no working llvm-objcopy/objcopy; duplicate rust_eh_personality may break dev links" >&2
    fi
fi
