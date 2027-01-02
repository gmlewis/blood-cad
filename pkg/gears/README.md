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

Parameter structs use positional-default `.new(...)` constructors returning
`Result<_, common.SpecError>` (Blood has no keyword arguments), and `detail` selects the
`cad.DetailLevel` used for outer-boundary sampling. See `docs/boundaries.md` for kernel STEP
export notes.

Run the tests with `blood test pkg/gears`.
