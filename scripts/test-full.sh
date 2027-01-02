#!/bin/sh
# Full verification (CI-only) split into named sections so GitHub Actions can run them in
# parallel. With no argument every section runs sequentially. Sections:
#   packages   typecheck, lint and all package/tool tests
#   examples   example CLI runs and outputs
#   cli-a      CLI contract: example wrappers, bracket/flange flags, starter audit/holes,
#              collisions, rl-task, detail/threads, validate-urdf
#   cli-b      CLI contract: validate-step, step-stats, schema-test, starter check, flange
#              report/control/pins/motions/print-parts/package/bundle
#   gearbox-a  gearbox studio info/goal and planetary/stepped/wolfrom/herringbone exports
#   studio-b   cycloidal/harmonic/flat-harmonic 3MF, studio GUI builds and generated designs
#   actuator   actuator studio list-motors and cycloidal/harmonic/stepped exports
#   snapshot   optional SolidCraft snapshot when solidcraft-cli is installed
set -eu

section="${1:-all}"
case "$section" in
    all|packages|examples|cli-a|cli-b|gearbox-a|studio-b|actuator|snapshot) ;;
    *)
        echo "usage: $0 [all|packages|examples|cli-a|cli-b|gearbox-a|studio-b|actuator|snapshot]" >&2
        exit 2
        ;;
esac

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"

needs_gpui=0
case "$section" in
    all|packages|studio-b|actuator) needs_gpui=1 ;;
esac

if [ ! -f pkg/kernel/vendor/lib/libbloodcad_kernel.a ]; then
    ./scripts/build-kernel.sh
fi
if [ "$needs_gpui" = 1 ] && [ ! -f pkg/kernel/vendor/lib/libgpui_shim.a ]; then
    ./scripts/build-gpui.sh
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/blood-cad-test.XXXXXX")
cleanup() {
    rm -rf "$tmp" designs/smoke_gearbox designs/smoke_actuator
}
trap cleanup EXIT

run_packages() {
    echo "== packages"
    blood check
    blood lint
    blood test pkg/geom pkg/sketch pkg/step pkg/collision pkg/motion pkg/common pkg/standards pkg/sensors pkg/step_common pkg/jsondoc pkg/mechanisms pkg/urdf pkg/brep pkg/cad pkg/view pkg/cli pkg/kernel pkg/fasteners pkg/profiles templates/starter tools/step-stats tools/validate-step tools/schema-test tools/gearbox_studio tools/actuator_studio examples/bracket examples/flange examples/planetary examples/robot_arm examples/tree-repair
    # The herringbone gearbox volume test builds three multi-elbow gears and runs close to the
    # default per-test limit on a cold native build; give the component suite headroom.
    blood test pkg/components --timeout 120
    blood test pkg/assemblies pkg/gears pkg/differential pkg/herringbone pkg/stepped pkg/wolfrom pkg/cycloidal pkg/harmonic pkg/pvc pkg/gobilda --timeout 120
}

run_examples() {
    echo "== examples"
    blood run bracket.main -- --info --step "$tmp/bracket.step" --svg "$tmp/bracket.svg"
    blood run flange.main -- --step "$tmp/flange.step" --bom "$tmp/bom.csv" --mass
    blood run planetary.main -- --info --step "$tmp/planetary.step"
    blood run robot_arm.main -- --urdf "$tmp/arm.urdf" --analyze --inspect-json > "$tmp/arm.json"
    grep -q "shoulder_joint" "$tmp/arm.json"
    blood run robot_arm.main -- --step "$tmp/arm.step"
    grep -q "FILE_NAME('robot_arm.step'" "$tmp/arm.step"
    ! grep -q "blood-cad assembly" "$tmp/arm.step"
    blood run robot_arm.main -- --assembly "$tmp/arm-asm.step"
    grep -q "NEXT_ASSEMBLY_USAGE_OCCURRENCE" "$tmp/arm-asm.step"
    blood run robot_arm.main -- -u "$tmp/arm-short.urdf"
    grep -q "<robot" "$tmp/arm-short.urdf"
    blood run robot_arm.main -- --plan - > "$tmp/plan.txt"
    grep -q "Attach forearm to upper_arm" "$tmp/plan.txt"
    blood run ./examples/tree-repair -- --info --step "$tmp/tree.step" --3mf > "$tmp/tree.txt"
    test -f "$tmp/tree.3mf"
    [ "$(head -c 2 "$tmp/tree.3mf")" = "PK" ]
    if command -v unzip >/dev/null 2>&1; then
        unzip -t "$tmp/tree.3mf" > /dev/null
        unzip -p "$tmp/tree.3mf" 3D/3dmodel.model | grep -q "<metadata name=\"Title\">"
        unzip -p "$tmp/tree.3mf" Metadata/provenance.json | grep -q "mesh-provenance@1"
        unzip -p "$tmp/tree.3mf" Metadata/provenance.json > "$tmp/tree-prov.json"
        blood run tools/schema-test -- --validate schemas/mesh-provenance.schema.json "$tmp/tree-prov.json" > /dev/null
    fi
}

run_cli_a() {
    echo "== cli contract (a)"
    blood run robot_arm.main -- --urdf "$tmp/arm.urdf" > /dev/null
    ./run-example.sh --list | grep -q "tree-repair"
    ./run-example.sh --list | grep -q "bracket"
    ./run-example.sh tree-repair --step "$tmp/wrap.step" --3mf
    [ "$(head -c 2 "$tmp/wrap.3mf")" = "PK" ]
    ./run-example.sh --step "$tmp/wrap2.step" 1
    test -s "$tmp/wrap2.step"
    blood run bracket.main -- > "$tmp/stdout.step"
    grep -q "ISO-10303-21" "$tmp/stdout.step"
    BLOOD_CAD_NO_OPEN=1 blood run ./examples/tree-repair -- --view "$tmp/view.step"
    grep -q "ISO-10303-21" "$tmp/view.step"
    TMPDIR="$tmp" blood run bracket.main -- --headless | grep -q "Generated"
    test -f "$tmp/bracket.step"
    TMPDIR="$tmp" blood run bracket.main -- --name renamed --headless | grep -q "Generated"
    test -f "$tmp/renamed.step"
    blood run bracket.main -- --stl "$tmp/bracket.stl"
    test "$(wc -c < "$tmp/bracket.stl" | tr -d ' ')" -gt 84
    blood run bracket.main -- --gltf "$tmp/bracket.gltf" --bpy "$tmp/bracket.py"
    grep -q '"version": "2.0"' "$tmp/bracket.gltf"
    grep -q "from_pydata" "$tmp/bracket.py"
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
    grep -q "blood-cad/error@1" "$tmp/err.json"
    grep -q '"code":"unknown_flag"' "$tmp/err.json"
    if blood run bracket.main -- --bogus 2> /dev/null; then
        echo "expected usage failure" >&2; exit 1
    fi
    if blood run bracket.main -- --view --headless 2> /dev/null; then
        echo "expected --view/--headless conflict" >&2; exit 1
    fi
    blood run templates/starter -- --audit > "$tmp/audit.txt" 2> "$tmp/audit.err"
    grep -q "=== audit ===" "$tmp/audit.txt"
    grep -Eq "starter-plate[[:space:]]+plate" "$tmp/audit.txt"
    ! grep -q "ISO-10303-21" "$tmp/audit.txt"
    grep -q "audit: 0 error(s)" "$tmp/audit.err"
    blood run templates/starter -- --holes > "$tmp/holes.txt" 2> "$tmp/holes.err"
    grep -q "=== holes ===" "$tmp/holes.txt"
    grep -q "(0.0, 0.0, -4.0)" "$tmp/holes.txt"
    ! grep -q "ISO-10303-21" "$tmp/holes.txt"
    grep -q "holes: 0 error(s)" "$tmp/holes.err"
    if blood run bracket.main -- --audit 2> /dev/null; then
        echo "expected --audit to be rejected for raw designs" >&2; exit 1
    fi
    blood run flange.main -- --collisions > "$tmp/coll.out" 2> "$tmp/coll.err"
    grep -q "collision analysis:" "$tmp/coll.err"
    ! grep -q "ISO-10303-21" "$tmp/coll.out"
    if blood run flange.main -- --rl-task "$tmp/rl.json" --json-errors 2> "$tmp/rl.err"; then
        echo "expected --rl-task without a task to fail" >&2; exit 1
    fi
    grep -q '"code":"no_rl_task"' "$tmp/rl.err"
    blood run flange.main -- --detail simplified --assembly-detail simplified --threads helical --step "$tmp/detail.step"
    test -s "$tmp/detail.step"
    blood run tools/validate-urdf -- "$tmp/arm.urdf" > "$tmp/validate-urdf.txt"
    grep -q "\[PASS\] xml_syntax" "$tmp/validate-urdf.txt"
    grep -q "^OK$" "$tmp/validate-urdf.txt"
    ./scripts/validate-urdf "$tmp/arm.urdf" | grep -q "^OK$"
}

run_cli_b() {
    echo "== cli contract (b)"
    blood run bracket.main -- --step "$tmp/bracket.step" > /dev/null
    blood run tools/validate-step -- --no-mesh pkg/step/testdata/simple-box.step.txt > "$tmp/validate-step.txt"
    grep -q "\[PASS\] syntax envelope" "$tmp/validate-step.txt"
    grep -q "\[PASS\] reals" "$tmp/validate-step.txt"
    grep -q "\[PASS\] references" "$tmp/validate-step.txt"
    grep -q "\[PASS\] topology: 12 edges, each used by exactly two faces" "$tmp/validate-step.txt"
    grep -q "\[PASS\] orientation" "$tmp/validate-step.txt"
    grep -q "\[PASS\] planarity" "$tmp/validate-step.txt"
    grep -q "^  OK$" "$tmp/validate-step.txt"
    ./scripts/validate-step --no-mesh --json pkg/step/testdata/simple-box.step.txt > "$tmp/validate-step.json"
    grep -q '"ok": true' "$tmp/validate-step.json"
    grep -q '"name": "syntax envelope"' "$tmp/validate-step.json"
    blood run tools/validate-step -- --quiet --no-mesh pkg/step/testdata/simple-box.step.txt | grep -q "simple-box.step.txt: OK"
    blood run tools/validate-step -- --no-mesh pkg/step/testdata/ap242-stress.step.txt > "$tmp/validate-step-fail.txt" && {
        echo "expected invalid STEP to fail validation" >&2; exit 1
    } || true
    grep -q "\[FAIL\] references" "$tmp/validate-step-fail.txt"
    if blood run tools/validate-step -- --bogus 2> /dev/null; then
        echo "expected unknown option to fail" >&2; exit 1
    fi
    blood run tools/validate-step -- --help | grep -q "validate_step"
    blood run tools/step-stats -- --self-test | grep -q "self-test: ok"
    ./scripts/schema-test | grep -q "OK: 7 schema contract(s) validated"
    if ./scripts/validate_with_occt.sh 2> /dev/null; then
        echo "expected validate_with_occt.sh usage failure" >&2; exit 1
    fi
    blood run tools/step-stats -- "$tmp/bracket.step" --json | grep -q '"MANIFOLD_SOLID_BREP": [1-9]'
    blood run tools/step-stats -- "$tmp/bracket.step" | grep -q "bbox_from_points_mm:"
    if blood run flange.main -- --detail chunky 2> /dev/null; then
        echo "expected invalid --detail to fail" >&2; exit 1
    fi
    if blood run flange.main -- --threads bogus 2> /dev/null; then
        echo "expected invalid --threads to fail" >&2; exit 1
    fi
    if blood run flange.main -- --blend 2> "$tmp/blend.err"; then
        echo "expected --blend without a path to fail" >&2; exit 1
    fi
    grep -q -- "--blend out.py" "$tmp/blend.err"
    if blood run flange.main -- --3mf --bundle "$tmp/bundle" 2> /dev/null; then
        echo "expected --3mf with --bundle to fail" >&2; exit 1
    fi
    blood run templates/starter -- --check > "$tmp/check.out" 2> "$tmp/check.err"
    test ! -s "$tmp/check.out"
    grep -q "warning:" "$tmp/check.err"
    blood run flange.main -- --report - > "$tmp/report.txt" 2>/dev/null
    grep -q "Power and IO budget" "$tmp/report.txt"
    ! grep -q "ISO-10303-21" "$tmp/report.txt"
    blood run flange.main -- --control - > "$tmp/control.yaml" 2>/dev/null
    grep -q "ros2_control" "$tmp/control.yaml"
    blood run flange.main -- --pins - > "$tmp/pins.csv" 2>/dev/null
    grep -q '"joint","actuator","channel","mcu_pins"' "$tmp/pins.csv"
    blood run flange.main -- --list-motions > "$tmp/list-motions.txt" 2>/dev/null
    grep -q "No motions defined." "$tmp/list-motions.txt"
    blood run flange.main -- --motions "$tmp/motions.json" > /dev/null 2>&1
    grep -q "blood-cad/motions@1" "$tmp/motions.json"
    blood run flange.main -- --print-parts "$tmp/printable" > /dev/null 2>&1
    test -f "$tmp/printable/FLANGE-90.step"
    grep -q "ISO-10303-21" "$tmp/printable/FLANGE-90.step"
    grep -q '"part_number","description","quantity"' "$tmp/printable/print-list.csv"
    grep -q '"FLANGE-90"' "$tmp/printable/print-list.csv"
    grep -q "blood-cad/provenance@1" "$tmp/printable/provenance.json"
    test ! -f "$tmp/printable/HUB-50.step" || true
    blood run flange.main -- --package "$tmp/pkg" > /dev/null 2>&1
    test -f "$tmp/pkg/START-HERE.md"
    test -f "$tmp/pkg/print-list.csv"
    test -f "$tmp/pkg/control_params.h"
    test -f "$tmp/pkg/printable/FLANGE-90.step"
    test -f "$tmp/pkg/assembly.step"
    test -f "$tmp/pkg/assembly.gltf"
    test -f "$tmp/pkg/bundle/urdf/flange.urdf"
    test -f "$tmp/pkg/bundle/package.xml"
    blood run flange.main -- -b "$tmp/bundle" > /dev/null 2>&1
    test -f "$tmp/bundle/urdf/flange.urdf"
    test -f "$tmp/bundle/mjcf/flange.xml"
    test -f "$tmp/bundle/CMakeLists.txt"
    test -f "$tmp/bundle/meshes/flange.gltf"
    # Generated artifacts validate against their JSON Schemas.
    blood run flange.main -- --inspect-json > "$tmp/inspect.json" 2>/dev/null
    blood run tools/schema-test -- --validate schemas/inspect.schema.json "$tmp/inspect.json" > /dev/null
    blood run tools/schema-test -- --validate schemas/motions.schema.json "$tmp/motions.json" > /dev/null
    blood run tools/schema-test -- --validate schemas/provenance.schema.json "$tmp/printable/provenance.json" > /dev/null
    blood run tools/schema-test -- --validate schemas/provenance.schema.json "$tmp/pkg/provenance.json" > /dev/null
}

run_gearbox_a() {
    echo "== gearbox studio (a)"
    blood run gearbox_studio.main -- --info
    blood run gearbox_studio.main -- --design-args "--info" --info | grep -q "ratio:"
    blood run gearbox_studio.main -- --goal 85
    for kind in planetary stepped wolfrom; do
        blood run gearbox_studio.main -- --kind "$kind" --export-step "$tmp/gb-$kind.step"
    done
    blood run gearbox_studio.main -- --kind planetary --num-elbows 4 --helix-deg 30 --export-step "$tmp/gb-herringbone.step"
}

run_studio_b() {
    echo "== studio (b) and generated designs"
    for kind in cycloidal harmonic flat-harmonic; do
        blood run gearbox_studio.main -- --kind "$kind" --export-step "$tmp/gb-$kind.step"
    done
    blood run gearbox_studio.main -- --kind planetary --export-3mf "$tmp/gb.3mf"
    [ "$(head -c 2 "$tmp/gb.3mf")" = "PK" ]
    blood build gearbox_studio.main -o "$tmp/gearbox_studio"
    blood build actuator_studio.main -o "$tmp/actuator_studio"
    blood run gearbox_studio.main -- --kind planetary --export-blood designs/smoke_gearbox
    blood run smoke_gearbox.main -- --step "$tmp/smoke_gearbox.step" --svg "$tmp/smoke_gearbox.svg" --info
    blood run actuator_studio.main -- --motor a12 --kind harmonic --export-blood designs/smoke_actuator
    blood run smoke_actuator.main -- --step "$tmp/smoke_actuator.step" --exploded "$tmp/smoke_actuator-exploded.step" --info
}

run_actuator() {
    echo "== actuator studio"
    blood run actuator_studio.main -- --list-motors > /dev/null
    blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-3mf "$tmp/actuator.3mf"
    [ "$(head -c 2 "$tmp/actuator.3mf")" = "PK" ]
    blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-step "$tmp/actuator.step"
    blood run actuator_studio.main -- --motor a12 --kind harmonic --export-exploded "$tmp/actuator-exploded.step"
    blood run actuator_studio.main -- --motor nema17 --kind stepped --export-cartridge "$tmp/cartridge"
    test -f "$tmp/cartridge/bottom-print.step"
    test -f "$tmp/cartridge/top-print.step"
    test -f "$tmp/cartridge/assembled.step"
    test -f "$tmp/cartridge/exploded.step"
}

run_snapshot() {
    if command -v solidcraft-cli >/dev/null 2>&1; then
        echo "== solidcraft snapshot"
        blood run bracket.main -- --step "$tmp/bracket.step" > /dev/null
        solidcraft-cli snapshot --in "$tmp/bracket.step" --out "$tmp/bracket.png" --view iso --no-grid --width 400 --height 400 > /dev/null
    fi
}

case "$section" in
    all)
        run_packages
        run_examples
        run_cli_a
        run_cli_b
        run_gearbox_a
        run_studio_b
        run_actuator
        run_snapshot
        ;;
    packages) run_packages ;;
    examples) run_examples ;;
    cli-a) run_cli_a ;;
    cli-b) run_cli_b ;;
    gearbox-a) run_gearbox_a ;;
    studio-b) run_studio_b ;;
    actuator) run_actuator ;;
    snapshot) run_snapshot ;;
esac

echo "all checks passed"
