# pkg/gobilda

goBILDA 8 mm-pattern structural parts built as kernel `brep.Shape` geometry inside
`step_common.Component` values, with `common.MateConnector` frames and validated
`step_common.DesignFamily` presets. Counts are `i64`; optionals are positional
`Option<f64>`; colors are `geom.Rgb`.

## Pattern helpers

- Constants: `gobilda_hole_diameter_mm` (4), `gobilda_grid_mm` (8), `gobilda_bearing_hole_mm`
  (14), `gobilda_bearing_pitch_mm` (24), `gobilda_sheet_thickness_mm` (2.5),
  `gobilda_channel_width_mm` / `gobilda_channel_height_mm` (48), clocked/slot offsets,
  `gobilda_m4_tap_drill_mm` (3.3), `gobilda_end_tap_depth_mm` (10).
- `gobilda_grid_positions(count)` — hole centers centered on zero.
- `gobilda_u_channel_stations(length_mm)` and `gobilda_u_channel_pattern(length_mm)` — the
  measured U-channel base/leg pattern loops.

## Parts

```blood
let plate = gobilda_grid_plate(5, 5) ?? abort
let beam = gobilda_square_beam(4) ?? abort
let channel = gobilda_u_channel(8) ?? abort
let hub = gobilda_sonic_hub() ?? abort
```

- `gobilda_grid_plate(cols, rows, thickness_mm, color)` — `cols*8` by `rows*8` mm plate with
  an analytic 4 mm hole grid, centered on XY and `z = 0`; `face-top`/`face-bottom` and
  per-hole `hole-N` mates.
- `gobilda_square_beam(holes, length_mm, color)` — 8 x 8 mm bar along Y, length
  `holes * 8` mm; 4 mm Z holes, crossing 4 mm X holes, and 10 mm deep M4 tap drills at both
  ends are evaluated kernel booleans; `end-thread-a`/`end-thread-b` declare the end threads.
- `gobilda_u_channel(holes, length_mm, thickness_mm, color)` — 48 x 48 mm U-section of length
  `(holes + 1) * 24` mm: base plus two leg plates fused with `brep.union_all`, carrying the
  measured grid, bearing holes, clocked diagonal holes and short/long slots.
- `gobilda_sonic_hub(bore_flats_mm, color)` — measured 1309 hub: flange with the flexure void
  and hex bore, two boss halves, four M4 mounting tap drills on a 16 mm square, and two
  tangential clamp bores with 7.2 mm socket-head counterbores.

## Families

`gobilda_grid_plate_family()`, `gobilda_square_beam_family()`, `gobilda_u_channel_family()`,
and `gobilda_sonic_hub_family()` return `step_common.DesignFamily` values with the published
size presets (`variant_names()`, `build_variant(name)`).

## Kernel evaluation notes

Booleans (square beam holes/taps, sonic hub clamp bores) are evaluated by the kernel; there
is no nominal CSG intent tree or nominal-diagnostic pass. The square beam is built from a
plain bar minus cylinder cutters so the crossing holes and end taps evaluate as one closed
solid. The measured 1309 profiles and U-channel pattern are tested against the published
section areas and the 8-hole channel volume.

## Tests

`blood test pkg/gobilda` — grid plate pattern and volume, family presets, square beam
envelope/boolean evaluation, U-channel envelope/pattern volume, measured hub profile
validation and section areas.
