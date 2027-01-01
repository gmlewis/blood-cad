#!/bin/sh
# Scaffold a new runnable blood-cad example package from templates/starter.
# Usage: scripts/new-example.sh <slug>   (e.g. demo-arm)
set -eu

if [ $# -ne 1 ]; then
    echo "usage: scripts/new-example.sh <slug>   (e.g. demo-arm)" >&2
    exit 2
fi

name=$1
case "$name" in
    ''|*[!a-z0-9-]*|[!a-z]*)
        echo "error: expected a lowercase kebab-case slug starting with a letter (got '$name')" >&2
        exit 2
        ;;
esac

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
dir="$repo/examples/$name"
if [ -e "$dir" ]; then
    echo "error: examples/$name already exists" >&2
    exit 2
fi

alias=$(printf '%s' "$name" | tr '-' '_')
mkdir -p "$dir"
cp "$repo/templates/starter/package.blood" "$repo/templates/starter/main.blood" "$repo/templates/starter/README.md" "$dir/"
sed -i.bak "s/cad_starter/$alias/g" "$dir/package.blood" "$dir/main.blood"
rm -f "$dir/package.blood.bak" "$dir/main.blood.bak"
sed -i.bak "s/plate_and_spacer/build/g" "$dir/main.blood"
rm -f "$dir/main.blood.bak"
echo "created examples/$name (run: ./run-example.sh $name --info)"
