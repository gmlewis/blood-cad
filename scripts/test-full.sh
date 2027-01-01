#!/bin/sh
# Full verification (CI-only): builds the kernel bridge when missing, runs every package's
# tests, examples, studios, all six gearbox exports, generated Blood designs and a SolidCraft
# snapshot when solidcraft-cli is installed.
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"

if [ ! -f pkg/kernel/vendor/lib/libbloodcad_kernel.a ]; then
    ./scripts/build-kernel.sh
fi
if [ ! -f pkg/kernel/vendor/lib/libgpui_shim.a ]; then
    ./scripts/build-gpui.sh
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/blood-cad-test.XXXXXX")
cleanup() {
    rm -rf "$tmp" designs/smoke_gearbox designs/smoke_actuator
}
trap cleanup EXIT

blood check
blood lint
blood test pkg/geom pkg/sketch pkg/urdf pkg/brep pkg/cad pkg/components pkg/view pkg/cli

echo "== examples"
blood run bracket.main -- --info --step "$tmp/bracket.step" --svg "$tmp/bracket.svg"
blood run flange.main -- --step "$tmp/flange.step" --bom "$tmp/bom.csv" --mass
blood run planetary.main -- --info --step "$tmp/planetary.step"
blood run robot_arm.main -- --urdf "$tmp/arm.urdf" --analyze --inspect-json > "$tmp/arm.json"
grep -q "shoulder_joint" "$tmp/arm.json"
blood run robot_arm.main -- --step "$tmp/arm.step"
grep -q "FILE_NAME('base.step'" "$tmp/arm.step"
! grep -q "blood-cad assembly" "$tmp/arm.step"
blood run ./examples/tree-repair -- --info --step "$tmp/tree.step" --3mf > "$tmp/tree.txt"
test -f "$tmp/tree.3mf"
[ "$(head -c 2 "$tmp/tree.3mf")" = "PK" ]

echo "== cli contract"
./run-example.sh --list | grep -q "tree-repair"
./run-example.sh tree-repair --step "$tmp/wrap.step" --3mf
[ "$(head -c 2 "$tmp/wrap.3mf")" = "PK" ]
BLOOD_CAD_NO_OPEN=1 blood run ./examples/tree-repair -- --view "$tmp/view.step"
grep -q "ISO-10303-21" "$tmp/view.step"
TMPDIR="$tmp" blood run bracket.main -- --headless | grep -q "Generated"
test -f "$tmp/bracket.step"
blood run flange.main -- --step "$tmp/flange3mf.step" --3mf
[ "$(head -c 2 "$tmp/flange3mf.3mf")" = "PK" ]
blood run flange.main -- -o "$tmp/flange-o.3mf"
[ "$(head -c 2 "$tmp/flange-o.3mf")" = "PK" ]
! grep -q "ISO-10303-21" "$tmp/flange-o.3mf"
blood run bracket.main -- --svg-sheet "$tmp/bracket-sheet.svg"
test -s "$tmp/bracket-sheet.svg"
if blood run bracket.main -- --bogus --json-errors 2> "$tmp/err.json"; then
    echo "expected usage failure" >&2; exit 1
fi
grep -q "gmlewis/cad/error@1" "$tmp/err.json"
if blood run bracket.main -- --view --headless 2> /dev/null; then
    echo "expected --view/--headless conflict" >&2; exit 1
fi

echo "== studios"
blood run gearbox_studio.main -- --info
blood run gearbox_studio.main -- --goal 85
for kind in planetary stepped wolfrom cycloidal harmonic flat-harmonic; do
    blood run gearbox_studio.main -- --kind "$kind" --export-step "$tmp/gb-$kind.step"
done
blood run gearbox_studio.main -- --kind planetary --num-elbows 4 --helix-deg 30 --export-step "$tmp/gb-herringbone.step"
blood run actuator_studio.main -- --list-motors > /dev/null
blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-step "$tmp/actuator.step"
blood run actuator_studio.main -- --motor a12 --kind harmonic --export-exploded "$tmp/actuator-exploded.step"
blood run actuator_studio.main -- --motor nema17 --kind stepped --export-cartridge "$tmp/cartridge"
test -f "$tmp/cartridge/bottom-print.step"
test -f "$tmp/cartridge/top-print.step"
test -f "$tmp/cartridge/assembled.step"
test -f "$tmp/cartridge/exploded.step"
blood build gearbox_studio.main -o "$tmp/gearbox_studio"
blood build actuator_studio.main -o "$tmp/actuator_studio"

echo "== generated Blood designs"
blood run gearbox_studio.main -- --kind planetary --export-blood designs/smoke_gearbox
blood run smoke_gearbox.main -- --step "$tmp/smoke_gearbox.step" --svg "$tmp/smoke_gearbox.svg" --info
blood run actuator_studio.main -- --motor a12 --kind harmonic --export-blood designs/smoke_actuator
blood run smoke_actuator.main -- --step "$tmp/smoke_actuator.step" --exploded "$tmp/smoke_actuator-exploded.step" --info

if command -v solidcraft-cli >/dev/null 2>&1; then
    echo "== solidcraft snapshot"
    solidcraft-cli snapshot --in "$tmp/bracket.step" --out "$tmp/bracket.png" --view iso --no-grid --width 400 --height 400 > /dev/null
fi

echo "all checks passed"
