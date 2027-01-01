---
name: blood-cad-iterating
description: Iterate on blood-cad designs safely — parametric sweeps, automated checks, studio/recommendation loops, regression tests, and build/verify scripts. Use when refining dimensions, comparing configurations, or validating a design against requirements.
---

# Iterating on blood-cad designs

## The inner loop

1. **Write the requirement as numbers first** (e.g. "M6 clearance hole Ø6.4–6.6 mm", "plate
   80 × 50 × 6 mm ± 0.01", "overall height ≤ 45 mm", "mass ≤ 2.0 kg").
2. **Edit parameters** (Blood `let` values, `…Params.with_*`, or `Component.with_param_f64`).
3. **Run the narrowest check**:
   - `blood test <package> -k <substr>` for unit/integration checks
   - `blood run <design>.main -- --info --mass --analyze` for kernel measurements
   - `--step /tmp/out.step` + `solidcraft-cli snapshot …` or `--svg /tmp/out.svg` for a look
4. **Compare against the numbers**; repeat. Only then run the full gate:
   `blood check && blood test`.

## Parametric patterns

A design is a function of parameters — keep it that way:

```blood
fn build(link_mm: f64, width_mm: f64, thickness_mm: f64) -> cad.Component { … }

pub fn main() -> u8 needs { std.sys.Host } {
    provide { kernel.Solidcore } {
        let args = std.os.args()
        cadcli.run_component(build(120.0, 10.0, 14.0), "arm", "…", "arm", args)
    }
}
```

For quick CLI overrides use the studio pattern (parse a flag, rebuild the value, pass to
`cadcli.run_component`). `blood-cad` has no runtime parameter table in the kernel — parameters
are Blood values, recompiled on `blood run` (incremental, fast).

## Component checks worth asserting

| Property | Call |
| --- | --- |
| Bounds | `design.bounds()?` → `min`/`max`/`size` |
| Volume | `design.total_volume_mm3()?` or `node.volume_mm3()?` |
| Mass / CoM | `comp.total_mass_kg()`, `comp.mass_kg()`, `comp.center_of_mass_m()` (m) |
| Inertia | `comp.combined_inertial().inertia` (kg·m², centroidal) |
| Mesh watertightness hint | `mesh.triangle_count()`, bounds from `mesh.positions` |
| STEP round trip | `let t = node.to_step_text()?; brep.Shape.imported_step(t).volume_mm3()?` |
| URDF validity | `comp.to_robot().has_errors()` (warnings are non-fatal) |
| Static torque margin | `comp.analyze().warnings.is_empty()` / `.text` |
| BOM total | `comp.bom().total_cost_usd`, `.unassigned` |
| Inspect JSON | `comp.inspect_json()` (schema `gmlewis/cad/inspect@1`) |

Write these as `test "…"` blocks in `<package>_tests.blood` so every change re-checks them.

## Gearbox / actuator studio loop

```sh
# 1. explore topologies and ratios near a target
blood run actuator_studio.main -- --goal 1000
blood run actuator_studio.main -- --goal 1000 --pick 3 --info

# 2. tune parameters and inspect before exporting
blood run actuator_studio.main -- --kind wolfrom --sun 12 --planet 18 --ring-diff 3 --info

# 3. export generated Blood code and run it
blood run actuator_studio.main -- --kind wolfrom --goal 85 --pick 0 --export-blood designs/gearbox_85
blood run gearbox_85.main -- --info --step /tmp/g85.step --svg /tmp/g85.svg --analyze

# 4. direct STEP/STL/PNG exports without generating code
blood run actuator_studio.main -- --kind cycloidal --motor a12 --export-step /tmp/act.step \
    --export-exploded /tmp/act-exploded.step --export-stl /tmp/act.stl --export-png /tmp/act.png
```

`--export-blood <dir>` writes a workspace package (`package.blood` + `main.blood`), runnable as
`blood run <pkgname>.main -- …`. `--export-blood <file>.blood` writes a single source file whose
`namespace` matches the file stem; place it in any package with the standard deps to run it.

## Comparing two variants

Keep both in one program and assert the delta:

```blood
let a = build(PlanetaryParams.new())
let b = build(PlanetaryParams.new().with_planet_count(3))
assert b.total_mass_kg() < a.total_mass_kg()
```

For geometric interference between parts of the same component, run `--collisions` (or
`comp.collision_checks_default(Map.new())` / `comp.collision_report_text_default(Map.new())`):
placed oriented bounding boxes are tested in the posed tree with an AABB broad phase and a
15-axis separating-axis test. Export posed parts (`--print-parts dir`) for exact SolidCraft
(`measure`, `inspect_design`) checks of distances and volumes on the STEP.

## Repository hygiene

- Generated design packages go in `designs/<name>/` (ignored by git); do not commit `.step`,
  `.stl`, `.svg`, `.png`, `.urdf` artifacts.
- Stage only source changes; run `./scripts/test-all.sh` before handing off (fast gate: kernel
  bridge presence check, `blood check`, and the core unit tests). Run `./scripts/test-full.sh` when
  changing gears, gearboxes, actuators, studios, examples or generated designs; it runs the long
  component tests, examples and studio smoke tests (also run on Linux GitHub Actions CI).
- Keep new public items documented with `///`; avoid journaling or historical comments.
