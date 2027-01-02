# gears

Parametric involute gear geometry and kernel-backed `step_common.Component` gear builders.

## Outlines and helpers

- `InvoluteGearGeometry` / `involute_gear_geometry` — standard pitch, base, root and outer
  radii of an external involute gear.
- `external_involute_outline` — complete external gear boundary with per-gear backlash and
  flank/arc sampling counts.
- `external_involute_outline_ex` — the same outline with optional root fillets and tip
  chamfers (rejected operations return `common.SpecError`).
- `involute_outline_area`, `gear_outline_min_radius`, `gear_outline_max_radius`,
  `gear_outline_deviation_mm` — outline measurements.
- `arc_outline_runs`, `arc_outline_segments`, `arc_circle_segments` — line-plus-arc loops for
  `brep.ExtrudedArcProfile`.
- `InternalRingGeometry` / `internal_ring_geometry`, `internal_involute_ring_profile` —
  exact internal ring tooth geometry and CCW bore boundary.
- `internal_mesh_interference` — samples one internal-mesh roll cycle and counts proper
  planet/ring outline crossings.
- `internal_ring_gear_profile` / `internal_ring_gear` — trapezoidal approximate ring.
- `internal_ring_gear_exact` — exact internal involute ring component (straight or smooth
  arc extrusion).

## Components

- `SpurGearParams` / `spur_gear` / `spur_gear_envelope` — toothed spur gear with optional
  bore, root fillet, tip chamfer, and smooth extrusion; blank tip-diameter envelope centered
  on z = 0.
- `PlanetaryParams` / `planetary_gear_set` — straight-spur sun/planet/ring assembly with
  exact internal ring and planet phase offsets (`assemblies.Assembly`).
- `gear_pair_center_distance` / `gear_pair` — external two-gear mesh assembly.

Gear components carry `bore` (when present), `pitch-plane`, `face-negative`, and
`face-positive` mate connectors.

## Straight bevel gears

- `BevelGearParams` / `BevelGearGeometry` — validated straight bevel gear request with all
  hub, keyway, set-screw, recess, tip-chamfer, flank-arc, profile-shift, and end-face options
  (positional-default `.new(...)`; `teeth < 6` is rejected). `geometry()` resolves pitch cone
  angle, cone distance, apex distance, face/root cone angles, virtual tooth count, axial face
  width, and small-end scale.
- `bevel_gear` — external straight bevel gear: `BevelEndFace.Flat` builds the flat-back
  conical extrusion with optional bore, hub, root fillet, and tip chamfer; `BevelEndFace.BackCone`
  builds standard back-cone tooth ends with a root-circle backing plane, optional hub, keyway,
  radial set-screw hole, edge chamfers, end chamfer, OD trim, front recess, tip land, and
  tip-cone trim.
- `bevel_gear_pair` — static meshing pair sharing the pitch apex at the origin, with the
  driven gear phased onto a tooth space.
- Connectors: `bore`, `reference-plane`/`backing-plane`, `front-face`, `pitch-apex`,
  `reference-circle`, `hub-face`, `hub-outer`, `keyway`, `set-screw-hole`, and
  `set-screw-thread`.

## Hyperboloidal gears and print-in-place fidget

- `HyperboloidGearParams` / `HyperboloidGearGeometry` / `HyperboloidGearPairGeometry` —
  validated skew-axis rolling-hyperboloid gear request, derived throat/end dimensions, and
  pair geometry (`hyperboloid_pair_geometry`, `hyperboloid_pair_center_distance`,
  `hyperboloid_throat_helix_angle_deg`, `hyperboloid_section_scale`,
  `hyperboloid_generatrix_twist_rad`).
- `hyperboloid_gear` / `hyperboloid_gear_pair` — swept-profile hourglass gear (straight
  unscaled bore) with `bottom-face`, `top-face`, `throat-datum`, `pitch-generatrix`, and
  `bore` connectors, and a meshing pair assembly.
- `HyperboloidPipParams` / `HyperboloidPipLayout` / `hyperboloid_pip_layout` /
  `hyperboloid_pip_fidget` — captive print-in-place fidget: stadium base plate with twin
  skew axle posts, thrust collars, and conical retention caps holding both gears.

All bevel and hyperboloid builders return `Result<_, common.SpecError>` or
`Result<step_common.Component, common.SpecError>` and use positional-default constructors.

Parameter structs use positional-default `.new(...)` constructors returning
`Result<_, common.SpecError>` (Blood has no keyword arguments), and `detail` selects the
`cad.DetailLevel` used for outer-boundary sampling. See `docs/boundaries.md` for kernel STEP
export notes.

Run the tests with `blood test pkg/gears`.
