#!/bin/sh
# Build the Rust GPUI shim of the public `gmlewis/blood-gpui` dependency
# (locked in package.lock and fetched by Blood into its package cache), and
# install it into pkg/kernel/vendor/lib/libgpui_shim.a so the Blood link step
# finds it through the kernel package's lib_dir.
# The archive also contains Rust std's strong `rust_eh_personality` symbol;
# weakening it lets binaries link both this archive and libbloodcad_kernel.a
# (another Rust staticlib) under dev and release Blood link flags.
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"

blood pkg lock >/dev/null
cache_dir=$(blood pkg info gpui 2>/dev/null | sed -n 's/^[[:space:]]*cached:[[:space:]]*//p' | head -n 1)
if [ -z "$cache_dir" ] || [ ! -d "$cache_dir" ]; then
    echo "build-gpui.sh: could not locate the cached gpui package (run: blood pkg lock)" >&2
    exit 1
fi
# Blood links libgpui_shim from this package-relative lib_dir; the archive is
# installed via pkg/kernel/vendor/lib instead, and the empty dir silences the
# linker's missing search-path warning without changing the package tree hash.
mkdir -p "$cache_dir/native/gpui_shim/target/release" 2>/dev/null || true

target_dir="$repo/kernel/target/gpui-shim"
if ! (cd "$cache_dir/native/gpui_shim" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked); then
    exit 1
fi

src_lib="$target_dir/release/libgpui_shim.a"
dest_dir="$repo/pkg/kernel/vendor/lib"
lib="$dest_dir/libgpui_shim.a"
mkdir -p "$dest_dir"
if [ ! -f "$src_lib" ]; then
    echo "build-gpui.sh: missing $src_lib" >&2
    exit 1
fi
cp "$src_lib" "$lib"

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
