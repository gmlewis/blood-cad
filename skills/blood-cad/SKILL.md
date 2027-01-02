---
name: blood-cad
description: Design, visualize, debug and iterate physical parts and assemblies in Blood using this repository's fluent STEP CAD API backed by the SolidCore B-rep kernel. Use for any task that authors, edits, checks or exports .blood CAD models (STEP/STL/SVG/URDF), parametric gears/gearboxes/actuators, or generated studio designs.
---

# blood-cad

Command-line, code-first parametric CAD in the [Blood](../../README.md) language with a native
SolidCore B-rep kernel. A design is a Blood program; geometry evaluates through the kernel to
exact solids you can export as STEP, tessellate to STL, render to SVG/PNG, and describe as URDF.

Related skills (same folder as this file):

- `../blood-cad-modeling/SKILL.md` — write parts, sketches, booleans, features, components
- `../blood-cad-visualizing/SKILL.md` — PNG (SolidCraft), SVG (built-in), STL, four-view sheets
- `../blood-cad-debugging/SKILL.md` — diagnose kernel/refusal/ownership/setup failures
- `../blood-cad-iterating/SKILL.md` — parameter sweeps, checks, regression loops
- `../blood-cad-urdf/SKILL.md` — assemblies, mates, joints, URDF/MJCF, analysis

## Environment

| Piece | Where |
| --- | --- |
| Workspace root | this repository (`blood run ...` from here) |
| Kernel bridge (Rust) | `kernel/` → `pkg/kernel/vendor/lib/libbloodcad_kernel.a` (build: `./scripts/build-kernel.sh`) |
| Blood packages | `pkg/geom`, `pkg/sketch`, `pkg/kernel`, `pkg/brep`, `pkg/urdf`, `pkg/cad`, `pkg/components`, `pkg/assemblies`, `pkg/gears`, `pkg/differential`, `pkg/herringbone`, `pkg/stepped`, `pkg/wolfrom`, `pkg/cycloidal`, `pkg/harmonic`, `pkg/standards`, `pkg/sensors`, `pkg/view`, `pkg/cli` |
| CLIs | `tools/gearbox_studio`, `tools/actuator_studio`, `tools/validate-urdf`, `tools/step-stats` |
| Examples | `examples/bracket`, `examples/flange`, `examples/planetary`, `examples/robot_arm`, `examples/tree-repair` |
| SolidCraft (optional) | `solidcraft-cli` on `PATH` for GPU PNG snapshots; MCP `solidcraft` tools when available |

Prerequisites: Blood 0.0.30 (`blood --version`), Rust 1.88+ (pinned 1.100.1) and a SolidCraft
checkout at `../storytold/solidcraft` relative to this repo so `kernel/` builds against
`../storytold/solidcraft/solidcore`. Run `./scripts/build-kernel.sh` once after checkout changes.
**Never use Python in this repository.**

## The 60-second loop

```sh
# 1. run a design (no output flags prints STEP to stdout)
blood run bracket.main -- --info --step /tmp/bracket.step --svg /tmp/bracket.svg

# 2. look at it
solidcraft-cli snapshot --in /tmp/bracket.step --out /tmp/bracket.png --view iso --no-grid --width 800 --height 800
rsvg-convert -w 600 /tmp/bracket.svg -o /tmp/bracket.png     # dependency-free SVG path

# 3. verify numerically
blood run bracket.main -- --info        # bounds + volume from the kernel
blood test pkg/cad pkg/components       # unit + integration tests
blood check                             # whole workspace
```

Every CLI-backed design (`cadcli.run_component` / `cadcli.run_design`) accepts shared flags
`--name <text>`, `-o/--out <path>`, `--step <path>`, `--bake`/`--eval <path>`,
`--stl [path]` (alias `-stl`, binary STL), `--3mf [path]` (alias `-3mf`, native 3MF with
provenance), `--svg [path]`, `--sheet`/`--svg-sheet [path]`, `--png [path]` (alias `-png`),
`--png-view <name>`, `--size <px>`, `--chord <mm>`/`--deflection <mm>` (default 0.01),
`--gltf <path>`, `--blend <path>` (Blender CLI; a `.py` path writes the script),
`--bpy`/`--blender <path>`, `--detail <level>`, `--assembly-detail <level>`,
`--threads <none|cosmetic|helical>`, `--view [path]` (default
`_build/solidcraft-view/<name>.step`, open in SolidCraft), `--headless`/`--no-open`,
`--json-errors`, `--info`, `--help`. With no output flags STEP is written to stdout; file
outputs report `wrote <path>: N bytes` on stderr. `blood run` requires `--` before program
options; use `./run-example.sh <example> [flags]` as a convenience wrapper. Component-only
flags: `--assembly`/`--assembly-step`, `--assembly-instanced`, `--exploded`, `--urdf`/`-u`,
`--bom <path|->`, `--plan <path|->`, `--inspect-json`, `--analyze`, `--mass`, `--audit`,
`--holes`, `--check`, `--collisions`, `--rl-task <path>`, `--motions <path|->`,
`--list-motions`, `--posed-parts <dir>`,
`--print-parts <dir>`. `--step` writes a flat design STEP;
`--assembly` writes the AP242 multi-product hierarchy. `--audit` reports every body's world
bounding box/mass, stale placeholder inertials, and floating bodies; `--holes` reports every
extruded-profile hole's world entry/exit centers, containment errors, and thin walls. Both
suppress default STEP stdout and exit 1 on errors (`design checks found N error(s)`).

## Choose your layer

1. **Raw solids** — `brep.Shape` / `brep.SceneNode`: fastest for one part. Fluent tree, kernel
   evaluates on demand: box/cylinder/cone/sphere/torus, extrusions, revolutions, multi-section
   and 3D-section lofts, swept profiles, bevel gear bodies, text embossing (`brep.text_at` /
   `brep.Design.add_text_on_face`), union/subtract/intersect, fillet, chamfer, shell.
   ```blood
   let part = brep.Shape.box(60.0, 40.0, 8.0).with_name("plate")
       .fillet(1.5, brep.EdgeSelector.on_horizontal_plane(4.0))
       .cut_with(brep.Shape.cylinder(10.0, 20.0).with_name("bore"))
   brep.Design.new("part").add(part).write_step("/tmp/part.step")?
   ```
2. **Components** — `cad.Component`: bodies + mates + attachments + joints + BOM, compiles to
   STEP assembly, URDF, inspection JSON, static analysis. Use for assemblies and robotics.
   ```blood
   cad.Component.new("base")
       .add_body(cad.BodyPart.box_mm("plate", 60.0, 40.0, 6.0))
       .add_mate_mm_deg("hinge", 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, geom.Vec3.unit_y())
       .attach("joint", "hinge", child, "origin", cad.JointSpec.revolute_deg(-90.0, 90.0, 5.0, 2.0))
   ```
3. **Components library** — `components`: involute spur/helical/herringbone and ring gears,
   cycloidal disks, six full gearbox topologies, snap cartridges, BLDC/A12/NEMA motor presets,
   stage recommendations, motorized actuators, and the capstan/cable drive and worm gear
   drive (`.blood` modules under `pkg/components` build `step_common.Component` hardware with
   `common.MateConnector` frames). The `gears`, `herringbone`, `stepped`, `wolfrom`,
   `cycloidal`, and `harmonic` packages add parametric gear-stage APIs (validated
   parameter structs, layouts, kinematics, outlines, and `step_common.Component` builders),
   `gears` adds straight bevel gears, skew-axis hyperboloidal gears, and the print-in-place
   hyperboloid fidget, `differential` adds the 2-DOF bevel gear differential, and
   `assemblies` provides placed-instance lists with AP242 export and part schedules.
4. **Studios** — native GPUI desktop apps (no args or `--gui`) plus CLI generators for gearbox /
   actuator configurations; export STEP/STL/SVG/PNG, cartridges, or runnable Blood packages.
   The GPUI app code uses the public `gmlewis/blood-gpui` dependency (`gpui.Shim`, pinned in
   `package.lock`); run `./scripts/build-gpui.sh` once before building GUI binaries.

## Required wiring (copy this)

A design package that evaluates geometry needs the kernel service and FFI grants:

```blood
// package.blood
Package {
    name: "my_design"
    version: "0.1.0"
    entry: "my_design.main"
    caps: [.Clock, .Env, .Fs, .Net, .Process, .Random, .Stdio, .Tty]
    deps: [
        Dep { name: "geom" }
        Dep { name: "sketch" }
        Dep { name: "brep", allow_ffi: true }
        Dep { name: "cad", allow_ffi: true }
        Dep { name: "urdf" }
        Dep { name: "components", allow_ffi: true }
        Dep { name: "cadcli", caps: [.Clock, .Env, .Fs, .Net, .Process, .Random, .Stdio, .Tty], allow_ffi: true }
        Dep { name: "kernel", allow_ffi: true }
    ]
}
```

```blood
// main.blood
pub fn main() -> u8 needs { std.sys.Host } {
    provide { kernel.Solidcore } {
        let args = std.os.args()          // args()[0] is the first argument
        cadcli.run_component(my_component, "my_design", "description", "my_design", args)
    }
}
```

In **tests**, provide the kernel directly: `test "…" { provide { kernel.Solidcore } { … } }`.
Any helper that calls kernel-backed functions must declare `needs { kernel.Solidcore } fails { kernel.Error }`.

GUI packages also depend on the public `gmlewis/blood-gpui` package and provide its service:

```blood
// package.blood: Dep { name: "gpui", source: .Git { url: "https://github.com/gmlewis/blood-gpui", rev: "..." }, allow_ffi: true }
pub fn main() -> u8 needs { std.sys.Host, gpui.Shim } {
    provide { gpui.Shim } {
        provide { kernel.Solidcore } {
            gpui.run(state, view, update)
        }
    }
    0u8
}
```

Blood GPUI nodes take data messages (`Msg` enum) delivered to
`update(mut state, event, msg)`. Inputs use `gpui.input_with(value, placeholder,
gpui.InputOptions { on_change: .Some(Msg...) })` and `event.value`. Build the GPUI shim once with
`./scripts/build-gpui.sh`; it fetches/builds the public dependency into
`pkg/kernel/vendor/lib/libgpui_shim.a` and weakens the duplicate `rust_eh_personality` so
kernel + GPUI Rust static libraries link in dev and release builds. On Linux GUI windows use
Wayland or X11 (or run headless with neither display) and need `libxkbcommon`,
`libxkbcommon-x11`, `libxcb`, `libwayland`, Vulkan, fontconfig and freetype; macOS Apple
Silicon is supported.

## Units and axes

- CAD: **millimeters**, rotations in **degrees** for `rotate_*` / `with_rotation_deg`, Z up, +X forward, +Y left.
- `geom.Transform` rotations compose as `Rz * Ry * Rx`, then translation.
- URDF: meters / radians / kg internally (`urdf.*`), converted at the boundary.
- Primitives are **centered** on their local frame (`brep.Shape.box`, `BodyPart.cylinder_mm`, …);
  extrusions start at plane level 0 and go `+thickness` (or centered variants).
- `geom.Plane`: `XY` normal +Z; `XZ`: u=+X, v=+Z, normal −Y; `YZ`: u=+Y, v=+Z, normal +X.

## Studios quick start

```sh
blood run gearbox_studio.main             # native GPUI Gearbox Studio (or --gui)
blood run actuator_studio.main            # native GPUI Actuator Studio (or --gui)
blood run gearbox_studio.main -- --info
blood run gearbox_studio.main -- --kind wolfrom --goal 85
blood run gearbox_studio.main -- --kind planetary --export-blood designs/my_gearbox
blood run my_gearbox.main -- --step out.step --svg out.svg
blood run actuator_studio.main -- --motor nema17 --kind cycloidal --export-blood designs/my_actuator
blood run my_actuator.main -- --step out.step --exploded exploded.step --info
```

Generated packages land under `designs/` (a workspace member pattern), so
`blood run <package_name>.main -- <flags>` works immediately.

## Rules of thumb

- Do not edit generated STEP/STL/SVG outputs into the repo; write them to `/tmp` or pass paths.
- Keep helpers free of CLI parsing; pass `cad.Component` / `brep.Design` values around.
- Check with numbers before believing a picture: volume, bounds, mass, hole diameters, clearances.
- Report failures honestly: `fails { kernel.Error }` messages name the refused profile/operation.
