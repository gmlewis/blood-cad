---
name: blood-cad-debugging
description: Diagnose blood-cad failures — compiler/ownership errors, FFI and capability wiring, missing kernel library, kernel geometry refusals (profile/extrude/boolean/fillet/shell), URDF diagnostic errors, and wrong-looking geometry. Use when a build, test, export or model does not work as expected.
---

# Debugging blood-cad

Work top-down: build/check errors first, then setup/link errors, then geometry refusals, then
numeric verification.

## 1. Compiler and ownership errors

Run `blood check <package>` (or `blood check` for the workspace) and read the first error; fixes
cascade. Recurring patterns in this codebase:

| Compiler error | Fix |
| --- | --- |
| `moved_read_param` / `convention_mismatch: takes argument by move, but this argument is view` | Builder takes `move x`; either make your parameter `move x`, or pass `x.clone()` |
| `use_after_move` | Capture fields you still need before moving (`let old = p.body.placement`), or clone |
| `view_escapes` | Do not return a borrow of a local or loop element; `.clone()` it or index + clone |
| `linear_copy: for x in move xs needs xs it owns` | The loop source must be an owned local or a `move` parameter |
| `untyped_literal` | Annotate `let steps: u64 = 5`, `[1u64, 2u64]`, `-1i64..=1` |
| `no method .to_lowercase / .clamp / .max` on str/scalar | `std.text.ascii_lower_str(s)`; write explicit if/else helpers (`imax`, `clamp_u64`) |
| `expected f64, found u64` | `.to_f64()` |
| `unsupported construct: provide (main)` | `provide { kernel.Solidcore }` must be the outer block inside `main()` with `needs { std.sys.Host }` |
| `cannot provide kernel.Solidcore: package does not declare capability .Ffi` | Add `allow_ffi: true` to **every** dep on the path to `kernel` (including transitive ones like `brep`, `cad`, `cadcli`) and give the package non-`[]` `caps` |
| `dependency 'cadcli' requires capabilities …` | Mirror the dep's caps: `Dep { name: "cadcli", caps: [.Clock, .Env, .Fs, .Net, .Process, .Random, .Stdio, .Tty], allow_ffi: true }` and list the same in the package `caps` |
| `cannot provide std.sys.Clock/Random/Tty/Net` | Add the named capability to the package `caps` (tools need the full set above) |
| `expected exactly one build entry: X.main` | Run by package name: `blood run <package_name>.main`; `package.blood` `name` must match the source `namespace` |
| `no method .foo on str` where `foo` is a package function | A local variable shadows the package name (e.g. `let view = "iso"` hides `view.*`); rename the local |

Style/ownership cheat sheet: params borrow unless `move`; `.clone()` deep-clones non-`Copy`
values; `@derive(Copy)` on small value structs (`geom.*`, `sketch.Seg2`, urdf limits);
`@derive(Copy)` on an enum makes match payloads copy without moves.

## 2. Setup and linking

- **`SolidCore crates not found`** (build-kernel.sh): the bridge expects a SolidCraft checkout at
  `../storytold/solidcraft` relative to this repo, or set `SOLIDCORE_ROOT=/path/to/solidcraft/solidcore`
  (the script generates a scratch manifest with absolute paths).
- **`native link failed … Undefined symbols: _bc_*`** or missing `libbloodcad_kernel.a`: run
  `./scripts/build-kernel.sh`; it builds `kernel/` with Cargo (release) and copies the static
  library to `pkg/kernel/vendor/lib/libbloodcad_kernel.a`.
- **Rust build errors inside `kernel/`**: run `cd kernel && cargo build --release`; the crates
  need Rust ≥ 1.88 (solidcore pins 1.100.1). Only the first build is slow (several minutes).
- **`blood test` refuses with `native link inputs could not be proved`** is just a caching note;
  tests still run.
- **Missing SolidCraft CLI for `--png`**: install SolidCraft or use `--svg` / `--step` / `--stl`
  (`--stl` and `--3mf` are written natively).

## 3. Kernel geometry refusals

Kernel errors come back as `kernel.Error { message }` and surface in `cadcli` as
`error: <operation>: <kernel reason>`. Common causes:

| Message fragment | Likely cause | Fix |
| --- | --- | --- |
| `planar profile refused: lines and circular arcs must be finite and of some length` | duplicate consecutive points in a sketch/gear loop (e.g. closing point repeated) or zero radius | remove duplicate point; check loop generators (`Loop2.polygon` adds closing edge itself) |
| `extrude: … profile refused` | self-intersecting outline, hole outside outer, hole touching outer, wrong winding | keep outer CCW and holes CW (`Profile2D.add_hole` reverses automatically); check `Loop2.signed_area()` sign |
| `boolean: …` empty result or refusal | operands do not overlap (subtract leaves nothing), coincident faces, invalid operand | verify overlap with `.bounds()`; offset cutters by ~0.5 mm past faces; split complex operations |
| `fillet: no edges matched the selector` | selector plane/tolerance does not match actual edge positions | query `.bounds()` and pick the plane at the true face coordinate; widen `tol` via `EdgeSelector.on_plane(normal, point)` (default 0.01 mm) or use `.all()` |
| `blend: …` refusal | radius too large for adjacent faces/edges, or sharp corner geometry | reduce radius; fillet before subtracting thin features |
| `shell: …` | wall thickness too large for the part or openings intersect | smaller thickness; open faces on a plane that exists (`FaceSelector.on_horizontal_plane(z)`) |
| `revolve: …` | profile crosses the revolution axis or lies on the wrong side | keep profile strictly on one side (x > 0 for `revolved_z`) |
| `step import: no solid found` | STEP text has no `MANIFOLD_SOLID_BREP` / parse error | verify export with `to_step_text()` contains `ISO-10303-21` and `MANIFOLD_SOLID_BREP` |

`BodyPart.from_node_best_effort` silently falls back to bounding-box inertia if tessellation
fails; use `BodyPart.from_node` (fails `kernel.Error`) when you want to see the refusal.

## 4. Numbers over eyeballs

Write assertions against the kernel, not screenshots:

```blood
test "flange volume" {
    provide { kernel.Solidcore } {
        let n = brep.Shape.box(10.0, 20.0, 30.0).with_name("b")
        let mp = n.mass_properties()?
        assert std.f64.abs(mp.volume_mm3 - 6000.0) < 1.0e-6
        let b = n.bounds()?
        assert std.f64.abs(b.min.x + 5.0) < 1.0e-9
    }
}
```

- **Volume mismatch**: check for hidden overlaps (union two solids that overlap adds volumes twice
  in your mental model, not in the kernel), open holes, or wrong diameter vs radius — API
  dimensions named `diameter`/`diam` are diameters; `radius` is radius.
- **STEP round trip**: export with `to_step_text()`, re-import via
  `brep.Shape.imported_step(text)` and compare `.volume_mm3()`; catches export/import issues.
- **Transforms**: `geom.Transform` = rotate (`Rz*Ry*Rx`), then translate; `brep.SceneNode.translate`
  adds in the parent frame, `.rotate_x/y/z` rotates about the node's local origin.
- **Mate direction**: default `snap_mates` aligns child axis anti-parallel to parent axis. For
  coaxial stacking / hinges that must keep the same direction, add `.with_flip_axis()`.
- **Attach placement**: call `.attach(...)` on the component that *owns* the `parent_mate`
  (`component.attach(...)` returns a new component; attach children before attaching that
  component to its own parent).

## 5. URDF and analysis diagnostics

```blood
let diags = comp.to_robot().diagnostics()
for d in diags {
    // urdf.Diagnostic.severity(d): Info | Warning | Error
}
```

- Structural errors: duplicate link/joint names, missing parent/child link, self-loop, multiple
  parents, cycle, disconnected link, zero joint axis, missing/invalid limits, invalid mimic.
- Errors include invalid geometry; warnings are non-positive mass and non-physical inertia (must
  be positive definite and satisfy the principal triangle inequality).
- A fixed joint between two links whose frames coincide with zero offset is fine; if expected
  links appear at the origin, check `parent_mate` exists in the component where `attach` is
  called (`get_mate`) — a missing mate silently falls back to the component origin mate.

## 6. When stuck, reduce

Build the smallest failing program: a single shape, one feature, one assertion. Print
`kernel.last_error()` after a raw FFI failure, or call `brep` query functions separately
(`bounds`, `mass_properties`, `tessellate`) to see which stage refuses. Then add features back one
at a time.
