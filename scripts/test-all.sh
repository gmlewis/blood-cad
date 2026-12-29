#!/bin/sh
# Full verification: kernel bridge present, workspace check, tests, examples and studio smoke tests.
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"

if [ ! -f pkg/kernel/vendor/lib/libbloodcad_kernel.a ]; then
    ./scripts/build-kernel.sh
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/blood-cad-test.XXXXXX")
cleanup() {
    rm -rf "$tmp" designs/smoke_gearbox designs/smoke_actuator
}
trap cleanup EXIT

blood check
blood test pkg/geom pkg/sketch pkg/urdf pkg/brep pkg/cad pkg/components pkg/view

echo "== examples"
blood run bracket.main -- --info --step "$tmp/bracket.step" --svg "$tmp/bracket.svg"
blood run flange.main -- --step "$tmp/flange.step" --bom "$tmp/bom.csv" --mass
blood run planetary.main -- --info --step "$tmp/planetary.step"
blood run robot_arm.main -- --urdf "$tmp/arm.urdf" --analyze --inspect-json > "$tmp/arm.json"
grep -q "shoulder_joint" "$tmp/arm.json"

echo "== studios"
blood run gearbox_studio.main -- --info
blood run gearbox_studio.main -- --goal 85
blood run gearbox_studio.main -- --kind wolfrom --export-step "$tmp/wolfrom.step"
blood run gearbox_studio.main -- --kind cycloidal --export-step "$tmp/cycloidal.step"
blood run gearbox_studio.main -- --kind harmonic --export-step "$tmp/harmonic.step"
blood run actuator_studio.main -- --list-motors > /dev/null
blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-step "$tmp/actuator.step"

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
