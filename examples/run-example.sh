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
       run-example.sh <number>  [options]   (e.g. 1, 2, 5)

Runs `blood run ./examples/<example> -- <options>` and inserts the `--`
separator that the Blood CLI requires before program options.

Wrapper options (before or after the example):
  -l, --list     List available examples
  -h, --help     Show this help
  --release      Run the example with `blood run --release`

Program options are forwarded to the example:
  -o, --out <path>     Output by extension (.step .stl .3mf .svg .png .gltf .py)
  --name <text>        Name the component/design
  --step <path>        Write STEP (also provides the stem for derived paths)
  --bake/--eval <path> Write flat evaluated STEP
  --stl [<path>]       Write binary STL (alias -stl)
  --3mf [<path>]       Write 3MF (alias -3mf; default: sibling of STEP, else <example>.3mf)
  --png [<path>]       Render PNG via solidcraft-cli (alias -png)
  --gltf <path>        Write glTF 2.0
  --bpy <path>         Write Blender Python script
  --view [<path>]      Write STEP and open it in SolidCraft
  --headless           Never open SolidCraft; bare run writes /tmp/<name>.step
  --sheet [<path>]     Four-view SVG sheet (alias --svg-sheet)
  --info               Bounds and volume (raw designs) or summary (components)
  --help               Show the example's own options
  --                   End of wrapper options; forward the rest unchanged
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

nth_example() {
    want=$1
    i=0
    for d in examples/*/; do
        [ -f "$d/package.blood" ] || continue
        i=$((i + 1))
        if [ "$i" -eq "$want" ]; then
            name=${d#examples/}
            printf '%s\n' "${name%/}"
            return 0
        fi
    done
    return 1
}

resolve_example() {
    cand=$1
    case "$cand" in
        examples/*) cand=${cand#examples/} ;;
        ./*) cand=${cand#./} ;;
    esac
    cand=${cand%/}
    if [ -f "examples/$cand/package.blood" ]; then
        printf '%s\n' "$cand"
        return 0
    fi
    alt=$(printf '%s' "$cand" | tr '_' '-')
    if [ -f "examples/$alt/package.blood" ]; then
        printf '%s\n' "$alt"
        return 0
    fi
    case "$cand" in
        ''|*[!0-9]*) ;;
        *) nth_example "$cand" && return 0 ;;
    esac
    return 1
}

quote_arg() {
    printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

release=""
example=""
rest=""
after_dd=""
for arg in "$@"; do
    if [ -n "$after_dd" ]; then
        rest="$rest $(quote_arg "$arg")"
        continue
    fi
    case "$arg" in
        --)
            after_dd=1
            ;;
        -l|--list)
            if [ -z "$example" ] && [ -z "$rest" ]; then
                list_examples
                exit 0
            fi
            rest="$rest $(quote_arg "$arg")"
            ;;
        -h|--help)
            if [ -z "$example" ] && [ -z "$rest" ]; then
                usage
                exit 0
            fi
            rest="$rest $(quote_arg "$arg")"
            ;;
        --release)
            release="--release"
            ;;
        *)
            if [ -z "$example" ]; then
                if resolved=$(resolve_example "$arg"); then
                    example=$resolved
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
