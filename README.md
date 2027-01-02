# blood-cad

![blood cad mascot](assets/blood-cad-mascot.png)

A STEP-focused CAD system written in the [Blood](https://github.com/anomalyco/blood)
language. The Blood language *is* the DSL: parametric parts, sketched profiles, boolean features,
gears, gearboxes, actuators and robot assemblies are authored as fluent Blood values and evaluated
by a native B-rep kernel bridge to [SolidCore](https://github.com/tangency-labs/solidcore)
(the CAD kernel from SolidCraft).

- **Blood-native DSL, no notebooks or scripting glue.** Designs are Blood packages; the shell runs them, and the two studios also run as native GPU desktop apps.
- **Native GPUI studio windows** for Gearbox Studio and Actuator Studio (public `gmlewis/blood-gpui` bindings pinned in `package.lock`): live animated 2D topology canvas, full parameter controls, goal-ratio dialog, telemetry, and native export dialogs, backed by the same SolidCore kernel.
- **Exact B-rep geometry** through SolidCore: analytic primitives, planar/arc profile extrusion,
  revolution, multi-section lofting, booleans, fillets, chamfers, shells, STEP AP242 export/import
  with multi-product assembly structure, tessellation.
- **Fluent, intent-tree API**: `brep.Shape` (raw solids), `sketch.Sketch2D` (2D profiles),
  `cad.Component` / `cad.BodyPart` (assemblies, mates, joints, BOM), `urdf.Robot` (robotics).
- **Parametric components:** involute spur, helical and herringbone gears, internal ring gears,
  cycloidal disks, six coaxial gearbox topologies (full planetary, stepped, Wolfrom, cycloidal,
  cup harmonic and flat harmonic mechanisms), BLDC/A12/NEMA motor presets, motorized actuator
  builder, two-piece snap cartridges, goal-ratio search.
- **CLI + GUI studios:** `gearbox_studio` and `actuator_studio` configure a design, export
  STEP/STL/SVG/PNG directly (exploded STEP, gearbox STEP and snap cartridges for actuators),
  and generate a runnable Blood design package.
- **Visualization without a viewer UI:** built-in SVG renderer (`pkg/view`), STL output, and
  `solidcraft-cli snapshot` for GPU PNG previews.
- **Agent skills** in [`skills/`](skills/) for writing, visualizing, debugging and iterating
  designs.

## Requirements

| Requirement | Notes |
| --- | --- |
| Blood ≥ 0.0.30 | `blood --version` (repo developed with 0.0.30; pinned in `workspace.blood`); PATH setup per Blood docs |
| Clang 16+ | Blood native build prerequisite |
| Rust ≥ 1.88 (1.100.1 pinned by SolidCore) | builds the kernel bridge and the GPUI shim from the public `gmlewis/blood-gpui` dependency |
| SolidCraft checkout | at `../storytold/solidcraft` relative to this repo (or set `SOLIDCORE_ROOT=/path/to/solidcraft/solidcore`), providing `solidcore/` |
| Linux GUI packages (Linux only) | `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libxcb1-dev`, `libwayland-dev`, `libvulkan-dev` (or a GPU driver), `libfontconfig-dev`, `libfreetype-dev`; gpui uses Wayland when `WAYLAND_DISPLAY` is set, then X11 when `DISPLAY` is set, otherwise runs headless |
| `solidcraft-cli` (optional) | GPU PNG snapshots (`--png`); SolidCraft MCP tools also work. STL and 3MF are written natively |
| `rsvg-convert` (optional) | SVG → PNG conversion for the built-in SVG renderer |

No Python is used anywhere in this repository.

## Setup

```sh
# from the blood-cad repository root
./scripts/build-kernel.sh      # cargo build --release kernel/ + install pkg/kernel/vendor/lib/libbloodcad_kernel.a
./scripts/build-gpui.sh        # fetch/build public gmlewis/blood-gpui shim -> pkg/kernel/vendor/lib/libgpui_shim.a
blood check
./scripts/test-all.sh          # fast regression gate (< 5 s): check + core unit tests
```

`kernel/` is a Rust `staticlib` crate that depends on the SolidCore crates via relative paths
(`../../../storytold/solidcraft/solidcore/crates/*`). Set
`SOLIDCORE_ROOT=/path/to/solidcraft/solidcore` to build against another checkout:
`scripts/build-kernel.sh` generates a scratch manifest with absolute paths and builds it into
`kernel/target/` without editing `kernel/Cargo.toml`.

`tools/gearbox_studio` and `tools/actuator_studio` depend on the public
https://github.com/gmlewis/blood-gpui repository through `.Git { url, rev }` in their
`package.blood` files; `package.lock` pins commit `ad9334d3...`. `scripts/build-gpui.sh` runs
`blood pkg lock`, builds the fetched `native/gpui_shim` with Cargo into `kernel/target/gpui-shim`,
installs `libgpui_shim.a` in `pkg/kernel/vendor/lib/` (alongside the kernel library), and weakens
the duplicate `rust_eh_personality` symbol so binaries link both Rust static libraries in Blood
dev and release builds on macOS and Linux. Studio GUI runs need both scripts to have been run
once. The public GPUI package is fetched into Blood's package cache; the Cargo build output stays
in `kernel/target/` and is not written into the hashed package cache.

## Quick start

```sh
# 1. Raw fluent solid: rounded, filleted bracket with bolt circle, window and boss
blood run bracket.main -- --info --step /tmp/bracket.step --svg /tmp/bracket.svg
solidcraft-cli snapshot --in /tmp/bracket.step --out /tmp/bracket.png --view iso --no-grid

# 2. Intent-tree component: flange with BOM, analysis and inspection JSON
blood run flange.main -- --bom - --analyze --step /tmp/flange.step

# 3. Robot assembly: links, mates, revolute joints, URDF, gravity torques
blood run robot_arm.main -- --urdf /tmp/arm.urdf --analyze --inspect-json

# 4. Gearbox and actuator studios: native GUI (no args or --gui) and CLI flags
blood run gearbox_studio.main            # native GPUI Gearbox Studio window
blood run actuator_studio.main           # native GPUI Actuator Studio window
blood run gearbox_studio.main -- --goal 85
blood run gearbox_studio.main -- --kind planetary --export-step /tmp/planetary.step
blood run gearbox_studio.main -- --kind wolfrom --export-blood designs/wolfrom_demo
blood run wolfrom_demo.main -- --info --step /tmp/wolfrom.step --svg /tmp/wolfrom.svg

blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-blood designs/act_demo
blood run act_demo.main -- --step /tmp/act.step --exploded /tmp/act-exploded.step --info
```

`blood run` requires `--` before program options. Either pass it explicitly or use the example
wrapper (`./run-example.sh tree-repair --3mf`, or `blood run ./examples/tree-repair -- --3mf`).

```sh
blood run ./examples/tree-repair -- --info --3mf /tmp/tree.3mf
blood run ./examples/tree-repair -- --view              # writes _build/solidcraft-view/<name>.step and opens SolidCraft
blood run ./examples/tree-repair -- --headless          # writes /tmp/tree_repair.step, never opens a GUI
./run-example.sh --list                                 # lists bracket, flange, planetary, robot_arm, tree-repair
./run-example.sh tree-repair --3mf /tmp/tree.3mf        # wrapper accepts options before or after the example
```

Shared flags (`cadcli.run_component` and `cadcli.run_design`):

| Flag | Result |
| --- | --- |
| `--name <text>` | component/design name; also drives derived default paths |
| `-o, --out <path>` | output by extension: `.step .stl .3mf .png .gltf .py .svg`; components also accept `.json .urdf .csv` |
| `--step <path>` | flat STEP (ISO 10303-21) written to `<path>` (`-` prints to stdout); refuses foreign extensions |
| `--bake <path>` / `--eval <path>` | flat evaluated STEP (alias pair) |
| `--stl [<path>]` | binary STL (`84 + 50*n` bytes; alias `-stl`; default: derived from the STEP path, else `<name>.stl`) |
| `--3mf [<path>]` | native 3MF archive with shell-separated objects, `<metadata>` and `Metadata/provenance.json` (`blood-cad/mesh-provenance@1`; alias `-3mf`) |
| `--svg [<path>]` / `--sheet [<path>]` | built-in SVG preview / four-view sheet (`--svg-sheet` alias) |
| `--png [<path>]` | PNG via `solidcraft-cli`; `--png-view <name>` and `--size <px>` control the view (alias `-png`) |
| `--view [<path>]` | write STEP (default `_build/solidcraft-view/<name>.step`) and open it in SolidCraft |
| `--headless`, `--no-open` | never launch SolidCraft; a bare run writes `/tmp/<name>.step` and prints `Generated <path>` |
| `--gltf <path>` | Z-up glTF 2.0 JSON with embedded base64 POSITION/NORMAL buffers |
| `--blend <path>` | create a `.blend` file through the Blender CLI (`$BLENDER`, `~/tools/bin/blender`, standard locations, `PATH`); a `.py` path writes the Blender Python script instead |
| `--bpy <path>` / `--blender <path>` | self-contained Blender Python script |
| `--detail <level>` | geometry detail level: `simplified` (default), `detailed`, or `fully-modeled` |
| `--assembly-detail <level>` | cap the detail level of design/assembly/exploded STEP exports; bodies tagged above the cap are omitted, printable parts are unaffected |
| `--threads <mode>` | thread representation override: `none`, `cosmetic`, or `helical` |
| `--chord <mm>` / `--deflection <mm>` | tessellation chord tolerance (default 0.01) |
| `--json-errors` | emit errors as one `blood-cad/error@1` JSON line on stderr (`code` is `unknown_flag`, `invalid_value`, `usage_error`, `no_rl_task`, `design_check_failed`, `bad_output_path`, `blend_export_failed`, or `cli_error`) |
| `--info` | bounds and volume (raw designs) or summary + inspection JSON (components) |
| `--verbose`, `--release`, `--no-connectors`, `--` | compatibility flags and option terminator |
| `--help` | usage text |

With no output options the STEP document is written to **stdout**. File outputs report
`wrote <path>: N bytes` on stderr. Exit codes: 0 success/help, 1 runtime/validation/conflict,
2 usage errors. `--step` writes a flat design; use `--assembly` for the product hierarchy.

Component-only flags (`cadcli.run_component`):

| Flag | Result |
| --- | --- |
| `--assembly <path>`, `--assembly-step <path>` | multi-product assembly STEP with `NEXT_ASSEMBLY_USAGE_OCCURRENCE` placements |
| `--assembly-instanced <path>` | instanced assembly STEP: one part product per unique geometry + color, one placement occurrence per body |
| `--exploded <path>` | exploded STEP (scale 1.0; honors `AlongMate`, `AlongMateLocal`, `OffsetMm` and `order`) |
| `--urdf <path>`, `-u <path>` | URDF XML |
| `--bom <path\|->` | quoted bill-of-materials CSV (`-` prints to stdout) |
| `--plan <path\|->` | ordered assembly plan (`-` prints to stdout) |
| `--inspect-json`, `--analyze`, `--mass` | structured/printed reports (`blood-cad/inspect@1`) |
| `--rl-task <path>` | write the RL observation/action/reward contract (`blood-cad/rl-task@1`) to `<path>`; exits 1 with code `no_rl_task` when no task is attached |
| `--motions <path\|->` | write `motions.json` animation clips (`blood-cad/motions@1`) to `<path>` (`-` prints to stdout) |
| `--list-motions` | print attached motion clips (`name (label, duration) [flags]` plus description), or `No motions defined.` |
| `--collisions` | analyze placed parts for unintended overlaps: prints `collision:`/`indeterminate:` lines and a `collision analysis: N collision(s), ...` summary on stderr; suppresses default STEP |
| `--check` | assembly, fastener, port/fit, electronics, control, harness, wiring, and print-bed warnings on stderr (exits 0) |
| `--report <path\|->` | power/IO/wiring budget report (`-` prints to stdout) |
| `--control <path\|->` | `ros2_control` YAML (`-` prints to stdout) |
| `--pins <path\|->` | firmware pin-map CSV (`-` prints to stdout) |
| `--audit` | world bounding boxes and mass of every body, stale-inertial errors, floating-body advisories |
| `--holes` | world entry/exit centers of every extruded-profile hole, containment errors, thin-wall advisories |
| `--posed-parts <dir>` | world-posed one STEP per link into `<dir>` |
| `--print-parts <dir>` | standalone printable parts (`<PART>.step`), `print-list.csv`, and `provenance.json` |
| `--package <dir>` | complete build package: START-HERE/NAME-KEY/README, CSVs, `assembly.txt`, `report.txt`, `control.yaml`, `pins.csv`, `pcb-connectors.csv`, `link-parts.csv`, `firmware.h`, `control_params.h`, `lqr_model.py`, `inspect.json`, `printable/*.step`, `assembly.step`, `assembly.gltf`, `bundle/`, `provenance.json` |
| `-b, --bundle <dir>` / `--bundle <dir>` | ROS 2 URDF bundle (`urdf/<robot>.urdf`, `mjcf/<robot>.xml`, `package.xml`, `CMakeLists.txt`, glTF/STEP meshes, printable STEP parts) |

`--audit` and `--holes` print `=== audit ===` / `=== holes ===` tables on stdout and
`<name>: E error(s), W advisory` counts on stderr; any error exits 1 with
`design checks found N error(s)`. Both suppress the default STEP-to-stdout output and are
rejected for raw `brep.Design` examples. `--check` prints `warning: ...` lines from
`Component.assembly_checks` plus `control_checks`, `harness_checks`, and `wiring_checks`
(duplicate fastener/port/fit names, missing PartMeta, fastener engagement/torque, fit bounds,
electronics metadata, control bindings, cable routes, wire endpoints, print-bed fit).
`--report`, `--control`, and `--pins` write `report_text()`, `to_ros2_control_yaml()`, and
`to_pin_map_csv()`. `--collisions` runs `Component.collision_reports` over placed oriented
bounding boxes (`pkg/collision`: AABB broad phase plus 15-axis separating-axis test), and
`--rl-task` writes `Component.rl_task_json` (also emitted as `rl_task.json` by `--package`
when a task is attached). `--3mf`/`--stl`/`--png` cannot be combined with `--package`/`--bundle`.

`--package` writes the complete build package (17 text artifacts, plus `rl_task.json` when an RL
task is attached, plus `printable/*.step`, `assembly.step`, `assembly.gltf`, `provenance.json`,
and `bundle/`); `-b`/`--bundle` writes the ROS 2 URDF bundle alone. Both are component-only and build package generation requires the
SolidCore kernel for STEP/glTF content.
`--print-parts` orients each fabricated part onto the print bed (`AutoFlatLargestFace` by
default, or the part meta orientation), writes `<PART>.step` with the print-settings line in its
STEP header, and emits `print-list.csv` plus `provenance.json` (`blood-cad/provenance`).

Generated studio packages are written under `designs/` (a workspace member pattern) and run as
`blood run <package_name>.main -- <flags>`.

## Repository layout

```
workspace.blood          workspace: pkg/**, tools/*, examples/*, designs/*
kernel/                  Rust staticlib: SolidCore C ABI bridge (Cargo.toml, src/lib.rs)
pkg/kernel/              Blood extern service `kernel.Solidcore` bound to libbloodcad_kernel.a
pkg/geom/                Vec2/Vec3/Mat3/Transform/Plane/Aabb/Rgb/units/fmt
pkg/sketch/              Seg2/Loop2/Profile2D/Sketch2D/PointPattern2D/HolePattern/Fit
pkg/collision/           OBB/AABB placed-shape interference classification (SAT)
pkg/motion/              MotionClip / MotionSample / MotionPartTransform / Quat / motions@1 JSON
pkg/common/              shared MateConnector / MateKind / MateGender / MatePair and SpecError validation rules
pkg/standards/           ISO/DIN metric thread sizes and fastener dimension tables
pkg/fasteners/           ISO/DIN screws, nuts, washers, pins, rods, rivets, T-nuts, inserts, patterns
pkg/profiles/            generic metric T-slot extrusion profiles and cut-to-length extrusions
pkg/sensors/             sensor component packages (SparkFun BMI270 Qwiic breakout)
pkg/pvc/                 ASTM D1785/D2466 PVC pipe, socket fittings, box frames and mates
pkg/gobilda/             goBILDA 8 mm-pattern grid plates, square beams, U-channel, 1309 hub
pkg/brep/                fluent brep.Shape / SceneNode / Design, kernel evaluation, STEP/STL
pkg/urdf/                Robot/Link/Joint/Inertial/FK/diagnostics/XML parser+writer/MJCF options/ROS 2 bundle
pkg/step/                  lossless STEP Part-21 parser/repository, ImportedStep query/edit API, text helpers
pkg/mechanisms/          Ackermann steering, four-bar/five-bar solvers, sweeps, workspaces, belt/lead helpers
pkg/cad/                 Component, BodyPart, PartMeta, mates, JointSpec, compile, BOM, analysis
pkg/components/          involute gears, cycloidal disks, 6 gearbox topologies, motors, stages
pkg/assemblies/          placed component instances, patterns, AP242 assembly STEP, part schedules, plate_with_hole, bolted_joint, extrusion_frame
pkg/gears/               involute outlines, internal ring gears, spur/bevel/hyperboloid gears, pairs, planetary sets
pkg/differential/        2-motor 2-DOF bevel gear differential with kinematics
pkg/herringbone/         herringbone outlines and true-helix swept gear shapes
pkg/stepped/             stepped (compound) planetary stage builders
pkg/wolfrom/             Wolfrom (3K) planetary stage builders and design-space analysis
pkg/cycloidal/           cycloidal reducer layout, kinematics and gearbox component
pkg/harmonic/            cup and flat (split-ring) harmonic drive builders
pkg/view/                SVG renderer (iso/front/top/right, four-view sheet)
pkg/step_common/         shared component model (Metadata, FeatureRecord, Component, ComponentLayer)
pkg/jsondoc/             ordered JSON value, parser and serializer for artifact contracts
pkg/cli/                 cadcli: run_component / run_design command-line runner
tools/gearbox_studio/    native GPUI gearbox designer + CLI + Blood code generator
tools/actuator_studio/   native GPUI motorized actuator designer + CLI + Blood code generator
tools/validate-urdf/     structural URDF validator CLI (`xml_syntax`, `links`, `joints`, `topology`)
tools/validate-step/     STEP validator CLI (envelope, reals, references, topology, orientation, planarity, OCCT/gmsh)
tools/step-stats/        parse-only STEP structure introspection (entity/surface counts, point bbox)
tools/schema-test/       JSON Schema contract + example validator (schemas/*.schema.json)
package.lock             pins the public gmlewis/blood-gpui GPUI dependency
examples/                bracket, flange, planetary, robot_arm, tree-repair + run-example.sh
designs/                 generated Blood design packages and --view artifacts (git-ignored)
templates/starter/      starter design package (copy via scripts/new-example.sh)
schemas/                 JSON Schemas + examples (inspect, mesh-provenance, ...)
skills/                  agent skills: blood-cad, modeling, visualizing, debugging, iterating, urdf
scripts/                 build-kernel.sh, build-gpui.sh, schema-test, test-all.sh (fast gate), test-full.sh (CI-only full suite)
```

## API tour

### Raw solids — `brep`

```blood
let part = brep.Shape.extruded_sketch_centered(
        sketch.Sketch2D.rounded_rect(80.0, 50.0, 8.0)
            .with_bolt_circle(0.0, 0.0, 4, 56.0, 5.0, 45.0)
            .with_rect_hole(0.0, 0.0, 30.0, 16.0),
        geom.Plane.XY, 6.0)
    .with_name("plate")
    .fillet(1.0, brep.EdgeSelector.on_horizontal_plane(3.0))
    .union_with(brep.Shape.cylinder(18.0, 12.0).with_name("boss").translate(0.0, 0.0, 9.0))
let design = brep.Design.new("bracket").add(part)
let vol = part.volume_mm3()?          // needs kernel.Solidcore
```

Constructors: `box`, `cylinder`, `cone`, `sphere`, `torus`, `extruded`, `extruded_between`,
`extruded_sketch`, `extruded_sketch_centered`, `revolved_z`, `revolved_about`, `lofted`,
`lofted_3d`, `imported_step`. `brep.LoftSection.new(profile, z)` (with `.rotated_deg(angle)`)
defines each loft section; `lofted(sections, degree)` builds a ruled (`1`) or smooth (`3`) solid
through them, and `lofted_3d(sections, degree)` lofts through closed 3D polygon sections.
Node features: `translate`, `rotate_x/y/z`, `rotate_axis`, `transform`, `union_with`, `cut_with`,
`intersect_with`, `fillet`, `chamfer`, `shell`, `drill`; queries: `mass_properties`,
`volume_mm3`, `bounds`, `tessellate`, `to_step_text`, `write_step`, `write_stl`.

Analytic helpers: `brep.ExtrudedArcProfile`, `brep.SweptProfile`/`SweepPath`/`SweepProfile`
(profile swept along a path with straight/twisted loops, scales and per-station sections) and
`brep.BevelGearBody` (front-to-back tooth loft with an analytic bore) all expose `.as_shape()`.
`brep.text_at` / `brep.load_font` / `brep.Design.add_text_on_face` emboss text on any bounding-box
face (`brep.Face`) using gzip JSON fonts; `baloo` ships in `assets/fonts/`.
`brep.Design.to_instanced_step_string(assembly_name)` shares one part definition per unique
geometry + color; `brep.Design.to_assembly_step(assembly_name)` keeps one product per body.

### Sketches — `sketch`

`Sketch2D.rect/rounded_rect/circle/slot/polygon/regular_polygon` with
`with_hole_circle`, `with_bolt_circle`, `with_pattern_holes`, `with_rect_hole`,
`with_slot_hole`, `with_polygon_hole`, `translate`, `rotate_deg`, `scale`, `to_profile`.
`Profile2D` supports exact line, arc, and cubic Bezier segments (`Seg2.Line`, `Seg2.Arc`,
`Seg2.Cubic`) so extruded circles produce true cylindrical faces and cubic contours extrude
as exact NURBS surfaces.

### Components — `cad`

```blood
let base = cad.Component.new("base")
    .add_body(cad.BodyPart.box_mm("plate", 60.0, 40.0, 6.0)
        .with_part(cad.PartMeta.new("PLATE-1").with_material("PLA").with_cost_usd(2.0)))
    .add_mate_mm_deg("hinge", 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, geom.Vec3.unit_y())
let arm = cad.Component.new("arm")
    .add_body(cad.BodyPart.box_mm("link", 120.0, 10.0, 14.0).at(60.0, 0.0, 7.0))
let comp = base.attach("shoulder", "hinge", arm, "origin",
    cad.JointSpec.revolute_deg(-90.0, 90.0, 8.0, 2.0).with_flip_axis())
let robot = comp.to_robot()
let diags = robot.diagnostics()
let urdf = robot.to_urdf_xml()
let bom = comp.bom().to_csv()
let json = comp.inspect_json()
let report = comp.analyze()
```

`BodyPart` constructors: `box_mm`, `cylinder_mm`, `tube_mm`, `sphere_mm`, `cone_mm`,
`extruded_profile_mm`, `extruded_sketch_mm`, `extruded_sketch_centered_mm`, `rect_plate_mm`,
`round_plate_mm`, `from_node`, `from_node_best_effort`, `imported_step`,
`imported_step_sourced`, `imported_step_placed`. Imported STEP bodies expose repository queries
(`is_imported_step`, `imported_step_summary`, `imported_step_products`, `imported_step_colors`,
`imported_step_dangling_references`, `imported_step_planar_faces`, `imported_step_entity_ids`,
`imported_step_entity_type_name`, `imported_step_references_from`,
`imported_step_referrers_of`, `imported_step_text`) and repository edits via
`edit_imported_step` with `ImportedStepEdit.set_product_name`/`.set_color`/`.set_point`/
`.set_direction`/`.remove_entity` (also on `Component.edit_imported_step`).

### Gears, gearboxes and actuators — `components`

- `PlanetaryParams`, `SteppedParams`, `WolfromParams`, `CycloidalParams`, `HarmonicParams`,
  `FlatHarmonicParams` with `.new()` defaults and fluent `.with_*` setters.
- Builders `planetary_gearbox`, `stepped_gearbox`, `wolfrom_gearbox`, `cycloidal_gearbox`,
  `harmonic_gearbox`, `flat_harmonic_gearbox` return `cad.Component`. Planetary, stepped and
  Wolfrom params accept `.with_num_elbows(n)` plus `.with_helix_deg(deg)` for zig-zag herringbone
  gears (straight spur when `num_elbows = 0`). Cycloidal builds full ring/pin/disk/cam/output-pin/
  plate stages; harmonic and flat-harmonic build stub-tooth flexspline, circular-spline and wave
  generator stages.
- `components.stepped_snap_cartridge(p)`, `wolfrom_snap_cartridge(p)` and
  `snap_cartridge(stage_spec)` return a `SnapCartridge` with bottom-print, top-print, assembled
  and exploded designs (two-piece socket/pin snap cartridge).
- Ratios: `planetary_ratio`, `stepped_ratio`, `wolfrom_ratio`, `cycloidal_ratio`,
  `harmonic_ratio`, `flat_harmonic_ratio`; validation: `*_problems(p)`.
- `StageSpec` unifies the six topologies (`kind`, `display_name`, `ratio`, `efficiency`,
  `problems`, `build`). `parse_goal_ratio`, `recommend_default(goal)`, `recommend_stages(...)`
  search closed-form candidates within ±10% of a goal, allowing one or two identical stages.
- `MotorPreset` library: five low-KV BLDC outrunners, the measured A12 8318 100KV, and eight
  NEMA steppers (`motor_presets()`, `motor_preset(name)`, `bldc_presets()`, `nema_presets()`,
  `a12_preset()`).
- `ActuatorSpec.new(stage_spec, motor_preset).with_stages(...).with_output_hub(...)…` and
  `motorized_gearbox(name, spec)` build the motor, cap, enclosure/skirt and hub around one or
  two gearbox stages.
- Hardware packages built as `step_common.Component` with `common.MateConnector` frames:
  `CapstanParams.new` / `capstan_layout` / `capstan_drive` (open or crossed cable drive) and
  `WormGearParams.new` / `worm_gear_layout` / `worm_gear_drive` (analytic involute worm wheel
  with helix-swept worm threads). Gear outline helpers: `InvoluteGearGeometry`,
  `involute_gear_geometry`, `external_involute_outline`, `arc_outline_runs`,
  `arc_outline_segments`, `arc_circle_segments`.
- Parametric gear stage packages: `pkg/gears` (`SpurGearParams`/`spur_gear`,
  `internal_ring_gear_exact`, `internal_mesh_interference`, `PlanetaryParams`/
  `planetary_gear_set`, `gear_pair`, `external_involute_outline_ex`, `BevelGearParams`/
  `bevel_gear`/`bevel_gear_pair`, `HyperboloidGearParams`/`hyperboloid_gear`/
  `hyperboloid_gear_pair`, `HyperboloidPipParams`/`hyperboloid_pip_fidget`), `pkg/differential`
  (`BevelDifferentialParams`/`bevel_differential` and 2-DOF kinematics), `pkg/herringbone`
  (`hb_*` outline and `SweptProfile` helpers), `pkg/stepped` (`SteppedPlanetaryParams`/
  `stepped_planetary_gearbox`), `pkg/wolfrom` (`WolfromParams`/`wolfrom_gearbox` and analysis
  helpers), `pkg/cycloidal` (`CycloidalParams`/`cycloidal_layout`/`cycloidal_kinematics`/
  `cycloidal_gearbox`), `pkg/harmonic` (`HarmonicParams`/`FlatHarmonicParams` layout,
  outlines and gearbox builders), and `pkg/assemblies` (`Assembly`). These build
  `step_common.Component` values with named layers and mate connectors.

## Native kernel bridge

`kernel/src/lib.rs` exposes a C ABI (`bc_*`) over SolidCore:

- primitives (`bc_box`, `bc_cylinder`, `bc_cone`, `bc_sphere`, `bc_torus`),
- profile extrusion with exact line/arc/cubic loops and holes (`bc_extrude`), revolution (`bc_revolve`),
  multi-section loft (`bc_loft`), general 3D section loft (`bc_loft_3d`),
- booleans union/subtract/intersect (`bc_boolean`), rigid transforms (`bc_transform`),
- edge round/chamfer by geometric selector (`bc_blend_edges`), shell (`bc_shell`),
- mass properties and bounds (`bc_mass`, `bc_bounds`), triangulation (`bc_tessellate`),
- STEP export with per-body names and colours (`bc_step_session_*`, `bc_step_write`, `bc_step_render`),
- multi-product assembly STEP export with child placements and occurrence names
  (`bc_asm_*`; Blood API `brep.AssemblySpec`, `cad.Component.to_assembly_step` /
  `write_assembly_step`),
- STEP import of all solids (`bc_step_import`, `bc_import_*`).

Bodies are opaque `u64` handles in a process-wide registry; boolean operations and STEP export
sessions consume their input handles. See `pkg/kernel/kernel.blood` for the exact Blood
bindings and `pkg/brep/eval.blood` for the evaluator.

## Studios

Both studio packages launch a native GPUI window when run with no arguments or `--gui`, and keep
the full CLI below for headless/scripted use. The GUI windows are supported on macOS (Apple
Silicon) and Linux (Wayland or X11; gpui picks Wayland when `WAYLAND_DISPLAY` is set, then X11
when `DISPLAY` is set, otherwise runs headless). Linux needs the GUI packages in the
requirements table; file dialogs use `xdg-desktop-portal`. The windows include an animated 2D
topology canvas (with SVG export), parameter steppers/pills, goal-ratio dialog, telemetry,
playback transport and native save dialogs. Exports run synchronously through the SolidCore
kernel.

### Gearbox Studio (`tools/gearbox_studio`)

```sh
blood run gearbox_studio.main            # native GPUI window (or --gui)
```

GUI controls: six topology pills, goal-ratio dialog with recommendation buttons, full parameter
steppers for each topology (including planet-count bars, elbows/helix, bores, pressure angle,
cycloidal pins/disks, harmonic cup/ring dimensions), animated canvas with pause/speed/reset,
telemetry card, status copy, and Export STEP / STL / SVG / Blood dialogs.

CLI:

```
gearbox_studio [--gui]
  --kind planetary|stepped|wolfrom|cycloidal|harmonic|flat-harmonic
  --goal <ratio> --pick <n> --list
  planetary: --module --sun --planet --planet-count --gear-length --num-elbows --helix-deg --sun-bore --planet-bore --pressure-angle
  stepped:   --module --sun --p1 --p2 --planet-count --num-elbows --helix-deg
  wolfrom:   --module --sun --planet --ring-diff --planet-count --num-elbows --helix-deg
  cycloidal: --lobes --pin-circle --ring-pin --ecc --disks --disk-thickness --output-pin-count --output-pin-circle --output-pin-radius
  harmonic:  --module --flex-teeth --tooth-diff --gear-length --cup-length --wall
  flat harm: --module --flex-teeth --tooth-diff --ring-length --wall
  --info --export-blood <dir|file.blood> --export-step <file> --export-stl <file>
  --export-svg <file> --export-png <file>
```

`--num-elbows > 0` selects herringbone gears; `--helix-deg` sets the helix angle (default 30°).

### Actuator Studio (`tools/actuator_studio`)

```sh
blood run actuator_studio.main           # native GPUI window (or --gui)
```

GUI controls: all 14 BLDC/A12/NEMA motor presets, six topology pills, stage parameter steppers and
planet-count bars (with helix/elbows), stages 1/2, output hub/hub thickness/free length/heat-set
inserts/moteus shroud/motor enclosure/flush options, goal-ratio dialog, animated gearbox +
actuator envelope canvas (Spin/Pause, speeds, Reset), telemetry/BOM card, status copy, and native
dialogs for Export STEP / Exploded STEP / Gearbox STEP / Cartridge / STL / SVG / PNG / Blood
package.

CLI (same topology flags plus):

```
  --gui --helix-deg <deg> --motor <bldc|a12|nema preset> --stages <1|2> --list-motors
  --output-hub on|off --hub-thickness <mm> --free-length <mm> --heat-set-inserts on|off
  --moteus-shroud on|off --motor-enclosure on|off --flush on|off
  --export-step --export-exploded --export-gearbox --export-cartridge <dir>
  --export-stl --export-svg --export-png --export-blood
```

`--export-cartridge <dir>` writes `bottom-print.step`, `top-print.step`, `assembled.step` and
`exploded.step` for stepped or Wolfrom stages.

Generated Blood programs use the standard library packages directly (no embedded runtime
template): the output package calls `components` builders and `cadcli.run_component`.

## Testing

```sh
./scripts/test-all.sh     # fast gate: blood check + blood lint + core unit tests (geom, sketch, step_common, urdf, view, brep, cad, cli, tools)
./scripts/schema-test     # validate schemas/*.schema.json contracts and examples
./scripts/test-full.sh    # full suite (CI-only): builds missing kernel/GPUI shims, all tests, CLI contract, examples, studios + GUI binaries, generated designs
./scripts/test-full.sh cli-a   # run one section (CI runs sections as parallel Linux jobs)
blood test pkg/geom pkg/sketch pkg/urdf pkg/brep pkg/cad pkg/components pkg/view pkg/cli
blood test pkg/components  # long gear/gearbox/actuator tests (run in scripts/test-full.sh)
blood check pkg/brep      # or any package
```

Tests cover vector/transform math, deterministic formatting, sketch areas, involute and
cycloidal outlines, URDF inertia/FK/XML/diagnostics (40 tests), kernel volumes/bounds/
tessellation/booleans/fillet/chamfer/shell/revolve/loft/STEP round trip and multi-product
assembly export, component compilation, mates, BOM, analysis, all six gearbox builders
(including herringbone and full cycloidal/harmonic mechanisms), snap cartridges, actuator
assembly and goal-ratio search.

## Agent skills

`skills/` (also linked as `.claude/skills/`) contains task-focused guides:

| Skill | Use |
| --- | --- |
| `blood-cad` | overview, wiring, 60-second loop, studios |
| `blood-cad-modeling` | fluent API reference for solids, sketches, components, gears |
| `blood-cad-visualizing` | SolidCraft snapshots, built-in SVG, STL, sections |
| `blood-cad-debugging` | compiler/ownership errors, FFI/caps, kernel refusals, numeric checks |
| `blood-cad-iterating` | parameter sweeps, assertions, studio loops, hygiene |
| `blood-cad-urdf` | robot assemblies, mates, kinematics, URDF/MJCF, static analysis |

## Related projects

- [Blood](https://github.com/anomalyco/blood) — the compiler and standard library.
- [SolidCore / SolidCraft](https://github.com/tangency-labs/solidcore) — the B-rep kernel and
  the SolidCraft CAD app whose `solidcraft-cli`/MCP tools provide PNG snapshots and measurements.

## License

Apache-2.0 (see [LICENSE](LICENSE)). SolidCore is Apache-2.0.
