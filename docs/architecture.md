# Architecture

```
 Blood design package (main.blood)
   │  uses fluent values
   ▼
 pkg/components ──► pkg/cad ──► pkg/urdf
   │                  │
   │                  ▼
   └──────────────► pkg/brep ──► pkg/sketch ──► pkg/geom
                      │  (geometry tree, evaluation, STEP/STL)
                      ▼
                   pkg/kernel  (extern service kernel.Solidcore)
                      │  FFI static library
                      ▼
 kernel/ (Rust staticlib) ──► SolidCore crates (solidcore, solidcore-ops,
                                              solidcore-step, solidcore-tess,
                                              solidcore-record)
```

## Layers

### `geom` — pure math
`Vec2`, `Vec3`, `Mat3`, `Transform` (rotate `Rz*Ry*Rx` then translate), `Plane`, `Aabb`, `Rgb`,
`Rgba`, `Length`, `Angle`, `Mass`, `Density`, deterministic `fmt_num`/`fmt_fixed`, JSON/XML
escaping. No external dependencies.

### `sketch` — 2D profiles
`Seg2` (line, arc), `Loop2` (closed segment loop with exact signed area and bounds),
`Profile2D` (outer loop + holes, normalized windings), `Sketch2D` (centered fluent 2D kit),
`PointPattern2D`, `HolePattern`, `Fit`. Profiles encode to flat arrays for the kernel's
`bc_extrude` / `bc_revolve`.

### `kernel` — FFI surface
Declares `pub extern service Solidcore` with the `bc_*` C symbols and links
`vendor/lib/libbloodcad_kernel.a` (built by `scripts/build-kernel.sh`). `Error`,
`require_handle`, `require_ok`, `last_error` wrap statuses into a Blood failure type.

### `brep` — solid tree + evaluator
Immutable `brep.Shape` tree (`Box`, `Cylinder`, `Cone`, `Sphere`, `Torus`, `Extruded`,
`Revolved`, `Loft`, `ImportedStep`, `Union`, `Difference`, `Intersect`, `Fillet`, `Chamfer`,
`Shell`) with `SceneNode { shape, name, color, placement }`. `brep/eval.blood` walks the tree,
encodes profiles, and calls kernel operations into a body-handle arena; queries free their
handles. Public queries (`mass_properties`, `bounds`, `tessellate`, `to_step_text`, `write_step`,
`write_stl`) are offered on `SceneNode` and `Design`. `brep.AssemblySpec` /
`AssemblyProduct` export multi-product AP242 assemblies with child placements.

### `urdf` — robot model
`Robot`/`Link`/`Joint`/`Inertial` etc. in SI units, analytic and triangle-mesh inertia,
forward kinematics (including mimic joints), structural/physical diagnostics, deterministic
URDF XML writer and lossless XML parser (`parse.blood` with line/column/snippet errors,
extension-node preservation, calibration/safety-controller/extra round-trips), a full
MuJoCo MJCF exporter with simulation options, actuators, sensors, contact exclusions and
keyframes, and a ROS 2 package bundle (`UrdfBundle`).

### `cad` — intent tree
`BodyPart` (geometry + density + inertial + `PartMeta`), `MateConnector` and `snap_mates`,
`JointSpec` / `ConnectionKind`, `Component` with `attach`/`attach_internal`/`attach_exploded`.
`compile.blood` flattens the tree into `CompiledLink`s (world transforms in mm/degrees),
merges `MergeRigid` children, creates URDF links/joints/transmissions, and estimates shape
bounds for URDF collision geometry. `outputs.blood` produces world-posed `brep.Design`s
(assembled, exploded, posed, per-link) and multi-product `brep.AssemblySpec`s, BOM CSV,
inspection JSON, static torque analysis, and summary/assembly-plan text.

### `components` — mechanical library
Involute gear and cycloidal disk outline generators (`gears.blood`), stub-tooth harmonic
geometry (`harmonic-geometry.blood`), the six coaxial gearbox builders (`gearboxes.blood`,
including herringbone lofted gears and full cycloidal/harmonic mechanisms), two-piece snap
cartridges (`cartridge.blood`), motor presets (`motors.blood`), `StageSpec` + recommendation
search (`stages.blood`), and the motorized actuator assembler (`actuator.blood`).

### `step` — STEP text helpers
ISO 10303-21 string quoting (`step_str`), conforming real formatting (`fmt_num`), shared numeric
tolerances, entity ids/references and verbatim raw entities.

### `mechanisms` — pure-math linkage solvers
Ackermann steering, planar four-bar and five-bar kinematic solves, crank sweeps with dead-zone
and transmission-angle diagnostics, workspace reach reports with JSON output, and belt/lead-screw
geometry helpers. No kernel or FFI dependencies.

### `view` — SVG renderer
Orthographic projection with configurable yaw/pitch, back-face culling, painter's sort and
Lambert shading on `brep.Mesh`; single view, four-view sheet, or file writers.

### `cli` — command-line runner
`options.blood` parses flags into an `OutputPlan` (optional-value flags with derived sibling
defaults, `=` inline values, repeatable `-o` routing, conflict checks, `--json-errors`).
`run_component` and `run_design` print reports, write STEP/STL/3MF/glTF/Blender-Python/SVG output
natively from the kernel mesh (`threemf.blood` writes shell-separated 3MF XML plus provenance
into a deflated ZIP), optionally invoke `solidcraft-cli snapshot` for PNG, and return exit codes
(0 ok/help, 1 failure/conflict, 2 usage). With no output flags STEP goes to stdout; file outputs
report `wrote <path>: N bytes` on stderr.

The kernel emits STEP `FILE_SCHEMA` AP242 (`AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF`),
while the MoonBit sibling emits AP214 `AUTOMOTIVE_DESIGN`; tests assert the kernel's actual schema.

### `tools/*` — studios
`gearbox_studio` and `actuator_studio` provide native GPUI desktop windows (`gui.blood`,
`canvas.blood`, `state.blood`) backed by the public `gpui` package
(https://github.com/gmlewis/blood-gpui, pinned in `package.lock`), with live animated 2D
topology canvases, parameter/motor controls, goal-ratio dialogs, telemetry and native export
dialogs. They also keep a CLI `State` path that parses flags (including `--goal`/`--pick`
recommendation search), exports STEP/STL/SVG/PNG, cartridges and exploded/gearbox STEP
in-process through the kernel, and emits standalone Blood packages via `--export-blood`.
`scripts/build-gpui.sh` fetches the public package through Blood, builds its Rust shim into
`kernel/target/gpui-shim`, installs `pkg/kernel/vendor/lib/libgpui_shim.a` beside the kernel
library, and weakens the duplicate `rust_eh_personality` symbol so it links alongside
`libbloodcad_kernel.a`.

### `kernel/` — SolidCore bridge
`State` holds a mutex-guarded registry of `solidcore_ops::Body` handles, tessellation meshes,
import sessions, STEP export sessions, and multi-product assembly sessions. Booleans consume
both operands; STEP export sessions take ownership and convert bodies to records via
`to_record`. Extrusion builds record `Region2` loops with exact line/arc segments and calls
`solidcore_ops::prism::extrude_planar_regions`; revolutions use
`solidcore_ops::sweep::revolve`; loft joins line/arc sections with `solidcore_ops::sweep::loft`;
fillet/chamfer select record edges geometrically and call
`solidcore_ops::blend::blend_ordered`; shell selects planar faces and calls
`solidcore_ops::offset::shell`; tessellation uses `solidcore_tess::plan`; STEP export uses
`solidcore_step::write::product::bodies` (single body) and
`solidcore_step::write::product::products` (assembly hierarchy); STEP import parses with
`solidcore_step::p21` and `solidcore_step::topology::read_solids`.

## Units and coordinates

- CAD: millimeters, degrees for Euler/axis-angle builders, Z up.
- `urdf`: meters, radians, kilograms.
- `Transform`: row-major `Mat3` + translation; `Rz*Ry*Rx`.
- `BodyPart` inertial is kept in the owning component frame; `.at`, `.rotated`,
  `.place_mm_deg`, `.transform_by_mm` update both geometry and inertial.
