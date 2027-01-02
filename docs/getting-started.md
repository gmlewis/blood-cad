# Getting started

This guide walks through building the kernel bridge, running the shipped examples,
exporting artifacts, and validating them. All commands run from the repository root.

## 1. Build and verify

```sh
./scripts/build-kernel.sh      # Rust SolidCore bridge -> pkg/kernel/vendor/lib/libbloodcad_kernel.a
./scripts/build-gpui.sh        # public gmlewis/blood-gpui shim (needed for the GUI studios)
blood check
blood lint                     # must report 0 findings
./scripts/test-all.sh          # fast gate: check, lint and core package tests
./scripts/schema-test          # 7 schema contracts and their examples
```

The full suite is split into CI sections (`./scripts/test-full.sh [section]`):
`packages`, `examples`, `cli-a`, `cli-b`, `gearbox-a`, `studio-b`, `actuator`, and the
optional `snapshot` (requires `solidcraft-cli`). With no argument every section runs.

## 2. Run an example

```sh
# Raw brep.Design: STEP, STL, 3MF, SVG preview and four-view sheet
blood run bracket.main -- --step /tmp/bracket.step --stl /tmp/bracket.stl --svg /tmp/bracket.svg

# Component with BOM, analysis and inspection JSON
blood run flange.main -- --bom /tmp/bom.csv --mass --inspect-json

# Robot assembly: URDF, static torque report, assembly STEP
blood run robot_arm.main -- --urdf /tmp/arm.urdf --analyze --assembly /tmp/arm-asm.step

# Multi-body design: 3MF archive with mesh provenance
blood run ./examples/tree-repair -- --step /tmp/tree.step --3mf /tmp/tree.3mf
```

`./run-example.sh <example> [flags]` wraps the same commands and lists available
examples with `./run-example.sh --list`. Generated artifacts validate against the
schemas in `schemas/`:

```sh
blood run tools/schema-test -- --validate schemas/inspect.schema.json /tmp/inspect.json
```

## 3. Author a part

A component combines `cad.BodyPart` solids with mates, joints and BOM metadata:

```blood
namespace my_flange

pub fn build() -> cad.Component {
    cad.Component.new("my_flange")
        .with_param_f64("outer_diameter_mm", 60.0)
        .add_body(cad.BodyPart.round_plate_mm("plate", 60.0, 10.0)
            .with_part(cad.PartMeta.new("PLATE-60")
                .with_material("Aluminium 6061-T6")
                .with_process("CNC")
                .with_cost_usd(9.0)))
        .add_mate_mm_deg("mount", 0.0, 0.0, -5.0, 0.0, 0.0, 0.0, geom.Vec3.unit_z())
}

pub fn main() -> u8 needs { std.sys.Host } {
    provide { kernel.Solidcore } {
        let args = std.os.args()
        cadcli.run_component(build(), "my_flange", "60 mm mounting flange", "my_flange", args)
    }
}
```

Scaffold a new package from `templates/starter` with `./scripts/new-example.sh`. See
[`skills/blood-cad-modeling/SKILL.md`](../skills/blood-cad-modeling/SKILL.md) and
[`skills/blood-cad-urdf/SKILL.md`](../skills/blood-cad-urdf/SKILL.md) for the fluent API
reference, and [`docs/boundaries.md`](boundaries.md) for behavioural notes and limitations.

## 4. Gearbox and actuator studios

```sh
blood run gearbox_studio.main -- --kind planetary --goal 85 --info
blood run gearbox_studio.main -- --kind wolfrom --export-step /tmp/wolfrom.step
blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-3mf /tmp/act.3mf
blood run actuator_studio.main -- --list-motors
blood run gearbox_studio.main            # native GPUI window when built
blood run actuator_studio.main -- --gui
```

Both studios can emit a standalone Blood design package:

```sh
blood run gearbox_studio.main -- --kind harmonic --export-blood designs/my_harmonic
blood run my_harmonic.main -- --step /tmp/my_harmonic.step --info
```

## 5. Package map

| Package | Purpose |
| --- | --- |
| `pkg/geom` | vectors, matrices, transforms, planes, colors, units, formatting |
| `pkg/sketch` | loops, profiles, `Sketch2D`, patterns, fits and hole patterns |
| `pkg/brep` | fluent solids, evaluation, booleans, STEP/STL/glTF, analysis and sections |
| `pkg/step` | STEP Part-21 parser/repository, imported STEP queries and edits |
| `pkg/step_common` | component layers and metadata over kernel solids |
| `pkg/common` | shared mate connectors, snapping, `SpecError` and dimension validation |
| `pkg/standards` | ISO/DIN metric thread sizes and fastener dimension tables |
| `pkg/sensors` | sensor components (SparkFun BMI270 Qwiic breakout) |
| `pkg/urdf` | robot model, inertia, kinematics, diagnostics, URDF XML and MJCF |
| `pkg/motion` | motion clips, samples, rig helpers and `motions@1` JSON |
| `pkg/collision` | placed-part overlap analysis |
| `pkg/mechanisms` | Ackermann steering, four-bar and five-bar kinematics |
| `pkg/components` | gears, gearbox topologies, motors, actuators, cartridges |
| `pkg/assemblies` | placed component instances, patterns, AP242 assembly STEP, part schedules |
| `pkg/gears` | involute outlines, internal ring gears, spur gears, gear pairs, planetary sets |
| `pkg/herringbone` | herringbone outlines and true-helix swept gear shapes |
| `pkg/stepped` | stepped (compound) planetary stage builders |
| `pkg/wolfrom` | Wolfrom (3K) planetary stage builders and design-space analysis |
| `pkg/cycloidal` | cycloidal reducer layout, kinematics and gearbox component |
| `pkg/harmonic` | cup and flat (split-ring) harmonic drive builders |
| `pkg/jsondoc` | ordered JSON values for artifact contracts |
| `pkg/cad` | `Component`/`BodyPart` intent tree, compile, BOM, inspect, explode |
| `pkg/view` | SVG renderer |
| `pkg/cli` | `cadcli` command-line runner |
| `pkg/kernel` | SolidCore C ABI bindings and error helpers |
