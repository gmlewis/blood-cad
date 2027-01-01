#!/bin/sh
# Run a blood-cad example with sibling-style passthrough flags.
# Usage: ./examples/run-example.sh <example> [options]   (options may precede the example)
#        ./examples/run-example.sh --list | --help
# Blood itself requires `--` before program flags; this wrapper inserts it for you.
set -eu

script=$0
while [ -L "$script" ]; do
    link=$(readlink "$script")
    case "$link" in
        /*) script=$link ;;
        *) script=$(dirname "$script")/$link ;;
    esac
done
repo=$(CDPATH= cd -- "$(dirname -- "$script")/.." && pwd)
cd "$repo"

usage() {
    cat <<'EOF'
Usage: run-example.sh <example> [options]

Runs `blood run ./examples/<example> -- <options>` and inserts the `--`
separator that the Blood CLI requires before program options.

Wrapper flags:
  -l, --list     List available examples
  -h, --help     Show this help
  --release      Pass --release to `blood run`

All other flags are forwarded to the example program. Common flags:
  -o, --out <path>     Output by extension (.step .stl .3mf .svg .png)
  --step <path>        Write STEP (also provides the stem for derived paths)
  --stl [<path>]       Write ASCII STL
  --3mf [<path>]       Write 3MF (default: sibling of STEP, else <example>.3mf)
  --png [<path>]       Render PNG
  --view [<path>]      Write STEP and open it in SolidCraft
  --headless           Never open SolidCraft; bare run writes /tmp/<name>.step
  --sheet [<path>]     Four-view SVG sheet (alias --svg-sheet)
  --info               Bounds and volume (raw designs) or summary (components)
  --help               Show the example's own options
EOF
}

list_examples() {
    for d in examples/*/; do
        [ -f "$d/package.blood" ] || continue
        name=${d#examples/}
        name=${name%/}
        printf '%s\n' "$name"
    done
}

quote_arg() {
    printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

release=""
example=""
rest=""
for arg in "$@"; do
    case "$arg" in
        -l|--list)
            list_examples
            exit 0
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --release)
            release="--release"
            ;;
        *)
            if [ -z "$example" ]; then
                cand="$arg"
                if [ ! -f "examples/$cand/package.blood" ]; then
                    alt=$(printf '%s' "$cand" | tr '_' '-')
                    if [ -f "examples/$alt/package.blood" ]; then
                        cand=$alt
                    fi
                fi
                if [ -f "examples/$cand/package.blood" ]; then
                    example=$cand
                    continue
                fi
            fi
            rest="$rest $(quote_arg "$arg")"
            ;;
    esac
done

if [ -z "$example" ]; then
    echo "usage error: missing example name (try --list)" >&2
    exit 2
fi

eval "set -- $rest"
if [ -n "$release" ]; then
    exec blood run --release "./examples/$example" -- "$@"
else
    exec blood run "./examples/$example" -- "$@"
fi
