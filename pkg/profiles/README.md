# pkg/profiles

Generic metric T-slot extrusion profiles and cut-to-length extrusions built as kernel
`brep.Shape` geometry inside `step_common.Component` values, with `common.MateConnector`
frames. Geometry is an engineering envelope, not a universal interchange standard.

## Profiles

`TSlotProfile` fields: `name`, `width_mm`, `height_mm`, `slot_width_mm`,
`slot_neck_depth_mm`, `slot_depth_mm`, `cavity_width_mm`, `core_bore_diameter_mm`, `wall_mm`,
`corner_radius_mm`.

- `TSlotProfile.custom(name, width_mm, height_mm, slot_width_mm, slot_neck_depth_mm, slot_depth_mm, cavity_width_mm, core_bore_diameter_mm, wall_mm, corner_radius_mm)` — validated
  constructor.
- Presets: `generic_2020()`, `generic_2040()`, `generic_2060()`, `generic_2080()`,
  `generic_3030()`, `generic_3060()`, `generic_4040()`, `generic_4080()`.
- `with_corner_radius(radius_mm)` — rounds only the four outer corners.
- `outline()` — counter-clockwise outer boundary polygon with one T-slot per face and tapered
  cavity backs when required; `holes(segments)` — clockwise central core bore loop.
- `size()` returns `(width_mm, height_mm)`; `designation()` and `metadata(length_mm)` provide
  naming and provenance.

## Extrusion

```blood
let profile = profiles.TSlotProfile.generic_2020()
let part = profiles.extrusion(profile, 100.0) ?? abort
```

`extrusion(profile, length_mm, detail)` builds a cut-to-length component with section centered
on XY and length along +Z from `z = 0`. It carries the modeled features `body`,
`t-slot-cavities`, `core-bore`, optional `corner-radii`, and attaches connectors
`slot-x-plus`, `slot-x-minus`, `slot-y-plus`, `slot-y-minus`, `end-a`, `end-b`, and
`core-bore`.

## Tests

`blood test pkg/profiles` — profile validation, preset outlines and section area, corner
radius, extrusion bounds, and connectors.
