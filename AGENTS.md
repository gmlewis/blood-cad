# AGENTS.md — working in blood-cad

Read `skills/blood-cad/SKILL.md` first; the related skills cover modeling, visualizing,
debugging, iterating and URDF in detail.

## Commands

```sh
./scripts/build-kernel.sh                 # build Rust SolidCore bridge -> pkg/kernel/vendor/lib/*.a
./scripts/build-gpui.sh                   # fetch/build public blood-gpui shim -> pkg/kernel/vendor/lib/libgpui_shim.a
blood check                               # workspace typecheck
blood test pkg/<name>                     # targeted tests (fast)
./scripts/test-all.sh                     # fast gate: check + lint + core unit tests
./scripts/test-full.sh                    # full suite (CI-only): all tests, CLI contract, examples, studios + GUI binaries
blood run <pkg>.main -- <flags>           # run an example, tool, or generated design (`--` is required before flags)
./run-example.sh <example> [flags]        # wrapper for examples (options may precede the example; --list)
blood run gearbox_studio.main             # native GPUI Gearbox Studio (no args or --gui)
blood run actuator_studio.main            # native GPUI Actuator Studio (no args or --gui)
blood lint                                # gating: keep at 0 findings
```

## Rules

- **Blood only, no Python.** Scripts are POSIX shell. The kernel bridge is Rust.
- **Never run bare `go build`** (none here); **never run `git` commands that change history**
  except `git add` and `git commit` in this repository when explicitly appropriate for your task.
  Do not commit generated artifacts (`.step`, `.stl`, `.svg`, `.png`, `.3mf`, `designs/*`,
  `kernel/target`, `pkg/kernel/vendor/lib/*.a`).
- **No journaling, narrative, personal notes, or historical comments** in source or docs.
  Comments and Markdown describe how to use the repo.
- **Units:** mm and degrees at the CAD boundary; meters/radians internally in `urdf`.
  Z up, +X forward, +Y left. Rotations compose `Rz * Ry * Rx` then translation.
- **Kernel and GPUI access:** helpers that call `brep` queries or `kernel.Solidcore` declare
  `needs { kernel.Solidcore } fails { kernel.Error }`. Mains and tests wrap the body in
  `provide { kernel.Solidcore } { ... }`. GUI code declares `needs { gpui.Shim }` and wraps
  `gpui.run`/`run_with_options` in `provide { gpui.Shim } { ... }`. Every dep leading to
  `kernel` or `gpui` needs `allow_ffi: true`, and packages with FFI deps must declare a non-empty
  `caps` set (the full host set used by `cadcli` is `.Clock, .Env, .Fs, .Net, .Process,
  .Random, .Stdio, .Tty`). `gpui` comes from the public `gmlewis/blood-gpui` repo pinned in
  `package.lock`. Build `scripts/build-gpui.sh` once before linking GUI binaries; it fetches the
  package via Blood, builds its Rust shim into `kernel/target/gpui-shim`, installs
  `pkg/kernel/vendor/lib/libgpui_shim.a`, and weakens the duplicate Rust `rust_eh_personality`
  symbol so kernel + GPUI static libraries link in dev and release modes.
- **Fluent ownership:** builders take `move` receivers; read parameters cannot be moved into
  results (`.clone()`). `for x in move xs` requires an owned `Vec`. No `let mut`, no `as`, no
  `+` on `str`, no `use`.
- **Generated code:** `tools/gearbox_studio` and `tools/actuator_studio` emit Blood packages into
  `designs/<pkg>/`; the manifest `name` must equal the generated `namespace` and `entry`
  (`<pkg>.main`). Run generated packages as `blood run <pkg>.main -- <flags>`.

## Package map

| Folder | Package | Purpose |
| --- | --- | --- |
| `pkg/geom` | `geom` | math, transforms, planes, AABBs, colors, units, deterministic formatting |
| `pkg/sketch` | `sketch` | segment loops, profiles, Sketch2D fluent kit, patterns, fit/hole patterns, 2D polygon/constraint helpers and fitted Profile2D hole helpers |
| `pkg/kernel` | `kernel` | C ABI bindings (`kernel.Solidcore`) and error helpers |
| `pkg/brep` | `brep` | fluent solid tree, evaluator, STEP/STL/glTF, mass/bounds/tessellation, kernel analysis/section/planar-face queries, `ExtrudedArcProfile`, analytic shape library (`shapes.blood`, `sweep.blood`), text embossing (`text.blood`), instanced assembly export |
| `pkg/common` | `common` | shared mate connector types/validation (`MateKind`, `MateGender`, `MateConnector`, `MatePair`, `MateError`), `SpecError` dimension validators, and 2D profile helpers (`common.circle_loop`, `common.obround_loop`, `common.disc_pair_loop`, `common.translate_loops`, `common.arc_seg`, `common.polar_deg`) |
| `pkg/pvc` | `pvc` | ASTM D1785/D2466 Schedule 40/80 PVC pipe, socket fittings, box-frame cut lists/assemblies, and snapped spigot/socket mates |
| `pkg/gobilda` | `gobilda` | goBILDA 8 mm-pattern grid plates, square beams, U-channel, measured 1309 Sonic hub, and design families |
| `pkg/standards` | `standards` | ISO/DIN metric thread sizes (`MetricSize`, `ThreadSpec`) and fastener dimension tables (ISO 4762/4014/4017/4032/4035/7089/709x/10642/7380/2338, DIN 125/127/440/471/472/557/913/916/7349/976/93) |
| `pkg/fasteners` | `fasteners` | ISO/DIN screws, bolts, nuts, washers, pins, rods, rivets, T-nuts, heat-set inserts, thread ridges, connectors, and patterns |
| `pkg/profiles` | `profiles` | generic metric T-slot extrusion profiles, cut-to-length extrusions, and slot connectors |
| `pkg/urdf` | `urdf` | robot model, inertia, FK, diagnostics, URDF XML parser/writer, MJCF |
| `pkg/step` | `step` | STEP Part-21 parser/repository, `ImportedStep` queries/edits, text helpers: quoting, conforming reals, tolerances, ids, raw entities |
| `pkg/mechanisms` | `mechanisms` | Ackermann steering, four-bar and five-bar kinematics, sweeps, workspaces, belt/lead-screw helpers |
| `pkg/step_common` | `step_common` | shared component model (`Metadata`, `FeatureRecord`, `Component`, `ComponentLayer`) over kernel `brep.Shape` geometry, plus design families (`ParamSpec`, `ParamSet`, `DesignFamily`) |
| `pkg/sensors` | `sensors` | sensor component packages (`Bmi270Params`, `bmi270_layout`, `sparkfun_bmi270`) |
| `pkg/jsondoc` | `jsondoc` | ordered JSON value, parser and serializer for artifact contracts (`explode-offsets.json`, `explode-plan.json`) |
| `pkg/cad` | `cad` | Component intent tree, mates, joints, compile, BOM, inspect, analysis |
| `pkg/components` | `components` | gears, cycloidal disks, gearbox topologies, motors, actuators |
| `pkg/assemblies` | `assemblies` | placed component instances, patterns, flat/AP242 STEP, feature aggregation, part schedule, connector sidecar, `plate_with_hole`, `bolted_joint`, `metric_hardware_kit`, `fastener_grid_plate`, `extrusion_frame` |
| `pkg/gears` | `gears` | involute outlines with fillet/chamfer, exact internal ring gears, spur/bevel/hyperboloid gear components, gear pairs, planetary sets, print-in-place hyperboloid fidget |
| `pkg/differential` | `differential` | 2-motor, 2-DOF bevel gear differential layout, kinematics, and component |
| `pkg/herringbone` | `herringbone` | herringbone outline and true-helix swept gear shape helpers |
| `pkg/stepped` | `stepped` | stepped (compound) planetary stage parameters, layout, backlash rules, straight and herringbone builders |
| `pkg/wolfrom` | `wolfrom` | Wolfrom (3K) planetary stage parameters, layout, straight and herringbone builders, design-space analysis |
| `pkg/cycloidal` | `cycloidal` | cycloidal reducers: validation, layout, kinematics, disk outline, gearbox component |
| `pkg/harmonic` | `harmonic` | cup and flat (split-ring) harmonic drives: validation, layout, kinematics, outlines, gearbox components |
| `pkg/view` | `view` | SVG renderer (shaded, four-view sheet) |
| `pkg/cli` | `cadcli` | command-line runner for components and raw designs |
| `tools/gearbox_studio` | `gearbox_studio` | native GPUI gearbox designer + CLI / Blood code generator |
| `tools/actuator_studio` | `actuator_studio` | native GPUI actuator designer + CLI / Blood code generator |
| `tools/validate-urdf` | `validate_urdf` | structural URDF validator (`--check-meshes`, `[PASS|FAIL]` output) |
| `tools/validate-step` | `validate_step` | STEP validator (`--no-mesh`, `--gmsh`, `--json`, `--quiet`; envelope/reals/references/topology/orientation/planarity + OCCT/gmsh) |
| `tools/step-stats` | `step_stats` | parse-only STEP structure introspection (`--json`, `--self-test`) |
| `tools/schema-test` | `schema_test` | JSON Schema contract + example validator (`schemas/*.schema.json`) |
| `package.lock` | — | pins the public `gmlewis/blood-gpui` (`gpui`) dependency |
| `examples/*` | `bracket`, `flange`, `planetary`, `robot_arm`, `tree-repair` | runnable demos (+ `examples/run-example.sh`) |
| `templates/starter` | `cad_starter` | starter design package + `scripts/new-example.sh` |
| `schemas/` | — | JSON Schemas and examples for machine artifacts |
| `kernel/` | Rust crate `bloodcad_kernel` | SolidCore bridge (`bc_*` C ABI) |

## Geometry notes

- `brep.Shape` primitives are centered on their local origin; extrusions start at the plane
  origin and go `+thickness` (or use centered variants).
- `sketch.Loop2.polygon` closes automatically; never repeat the first point.
- Edge/face selection for fillet/chamfer/shell is geometric (`EdgeSelector` / `FaceSelector`),
  with a default 0.01 mm plane tolerance.
- `cad.BodyPart.from_node` computes mass/inertia by tessellating the solid; prefer it for
  non-primitive parts. `from_node_best_effort` never fails and falls back to bounding boxes.
- Component attachments snap child mates anti-parallel to parent mates by default; add
  `.with_flip_axis()` to keep axes parallel (coaxial stacks, hinges). Attach children before
  attaching their parent.
