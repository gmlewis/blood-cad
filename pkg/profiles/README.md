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

## Vendor profile families

- `VSlotProfile` (`vslot_2020`, `vslot_2040`, `custom`, `designation`, `size`, `slot_count`,
  `outline`, `holes`, `metadata`) and `vslot_extrusion(profile, length_mm, detail, color)` —
  OpenBuilds V-Slot 20-series sections with 45-degree V lips, core bores, and the two-cell
  central channel. Connectors: `slot-x-plus(-N)`, `slot-x-minus(-N)`, `slot-y-plus`,
  `slot-y-minus`, `end-a`, `end-b`, `core-bore(-N)`, `center-channel`.
- `vslot_corner_bracket(leg_mm, width_mm, thickness_mm, gusset_thickness_mm, slot_width_mm, slot_length_mm, slot_shift_mm, color)` —
  layered gusseted corner bracket with two obround slots; connectors `base-face`, `side-face`,
  `base-slot`, `side-slot`, `inner-corner`.
- `B-slot6 2020`: `b_slot6_2020_extrusion(length_mm, detail, orient_to_reference, color)` —
  measured vendor section with four stepped T-slots and a lobed central bore.
- `MakerBeamProfile` (`mb_1010`, `custom`, `designation`, `section_points`,
  `section_area_mm2`, `outline`, `holes`, `slot_count`, `metadata`) and
  `makerbeam_extrusion(profile, length_mm, detail, color)` — 10 x 10 mm dovetail-slot
  extrusion with M3 end-thread connectors (`end-thread-a`, `end-thread-b`).
- `ChannelSection` (`p1000`, `custom`, `designation`, `cavity_height`, `material_area`,
  `hole_positions`), `strut_channel(section, length_mm, punched, color)` (layered back wall,
  left and right walls when punched), and `channel_nut(section, thread_diameter_mm,
  nut_length_mm, nut_width_mm, nut_thickness_mm, color)`.
- `openbuilds_cbeam_gantry_plate(size_mm, thickness_mm, hole_diameter_mm, color)` and
  `openbuilds_gantry_plate_family()` — SKU 970 C-Beam gantry plate with eight tapped-hole
  connectors and `face-top`/`face-bottom`.
- `mot_edis_section(series)`, `mot_edis_profile_of`, `mot_edis_profile`,
  `mot_edis_profile_20x20`, `mot_edis_profile_30x30`, `mot_edis_tnut`, and
  `mot_edis_profile_family()` — MotEDis I-type sections (20/30/40), kernel-trimmed slot
  extrusions, and T-nuts.
- `mot_edis_b_profile_of(series, length_mm, color)` and `mot_edis_b_family()` — measured
  MotEDis B-type 20/30/40 sections with central bore and corner cavities.
- `rev_15mm_extrusion(length_mm, color)`, `rev_15mm_family()`, `rev_45mm_uchannel(length_mm, color)`,
  and `rev_45mm_family()` — measured REV Robotics 15 mm extrusion and 45 mm U-channel.
- `makerstore_corner_bracket(...)` and `makerstore_corner_bracket_family()` — Maker Store
  provenance presets over the corner bracket (`brac-90cast`, `brac-40s-90cast-b`).

## Blood API differences

- Constructors take positional parameters with defaults instead of named arguments.
- `VSlotProfile.size()` returns `(f64, f64)` and `VSlotProfile.slot_count()` returns `i64`.
- `mot_edis_profile_of` builds a kernel `brep.difference` (rounded-square bar minus the four
  slot cutters) rather than a nominal CSG tree, so there is no nominal diagnostic or CSG STEP
  text; the kernel trims the overlapping cutters directly.

## Tests

`blood test pkg/profiles` — profile validation, preset outlines and section area, corner
radius, extrusion bounds, V-Slot, corner bracket, B-slot6, MakerBeam, channel and channel nut,
OpenBuilds gantry plate, MotEDis I-type and B-type, REV extrusions, Maker Store brackets, and
connectors for every builder family.
