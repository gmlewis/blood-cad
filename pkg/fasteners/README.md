# pkg/fasteners

ISO/DIN metric fasteners built as kernel `brep.Shape` geometry inside
`step_common.Component` values, with `common.MateConnector` frames. Thread
representations and detail levels are `cad.ThreadRepresentation` /
`cad.DetailLevel` / `cad.DetailPolicy`; optionals are positional `Option`
parameters and colors are `geom.Rgb`.

## Headed fasteners

```blood
let screw = iso4762_screw(standards.MetricSize.M4, 20.0) ?? abort
let bolt = iso4014(standards.MetricSize.M8, 80.0, cad.DetailLevel.FullyModeled) ?? abort
let head_screw = iso4017(standards.MetricSize.M4, 20.0) ?? abort
let low = low_profile_screw(16.0) ?? abort
```

- `socket_head_cap_screw(spec, detail, threads, shank_diameter_mm, color, reference, reference_b)` and
  `iso4762_screw(size, length_mm, detail, threads, shank_diameter_mm, reference, reference_b)` —
  ISO 4762 hex socket cap screw; axis +Z with the head underside at `z = 0`. Simplified mode
  cuts a flat-floor blind hex socket; Detailed/FullyModeled add conical tip and head breaks, a
  45-degree socket countersink and a 70-degree drill point. Helical mode adds a swept ridge
  layer.
- `iso4014_bolt` / `iso4014` (partially threaded hex bolt) and `iso4017_screw` / `iso4017`
  (fully threaded hex screw) — layered shank plus conical-washer-face hex head; `unified` selects
  the single-shell reference form.
- `iso7380_screw(size, length_mm, detail, threads)` — ISO 7380-1 button head socket screw
  (circular-arc dome).
- `iso10642_screw(size, length_mm, detail, threads)` — ISO 10642 countersunk head socket screw
  with flush top face at `z = 0`.
- `din913(size, length_mm, detail, threads, color)` — DIN 913 flat-point set screw.
- `din916_cup_point_set_screw(size, length_mm, detail, threads, orient_to_reference, color)` —
  DIN 916 cup-point set screw.
- `low_profile_screw(length_mm, color)` — Maker Store M5 low-profile socket screw (8.9 mm head,
  1.5 mm thick, 3 mm hex socket).
- `low_profile_screw_family()` — design family over the 16 published lengths.

## Nuts

- `hex_nut(spec, detail, threads, color)` / `iso4032_nut(size, detail, threads, clearance_mm)` —
  ISO 4032 hex nut; conical washer faces at Detailed and above.
- `iso4035_nut(size, detail, clearance_mm, color)` — ISO 4035 thin jam nut.
- `din557_square_nut(size, detail, clearance_mm, color)` — DIN 557 square nut.
- `din1587_acorn_nut(size, detail, clearance_mm, color)` — DIN 1587 domed cap nut.
- `extrusion_tnut_spec(thread, slot_width_mm)` / `extrusion_tnut(spec, detail, color)` — generic
  hex extrusion T-nut body.
- `makerstore_hex_tnut(thread, slot_width_mm, color)`,
  `makerstore_sliding_tnut(thread, slot_width_mm, detail, color)`, and the
  `makerstore_hex_tnut_family()` / `makerstore_slider_tnut_family()` design families.
- `SlotTNutSpec.openbuilds_m5()` / `vslot_t_nut(spec, detail, color)` — slot-6 V-Slot drop-in
  T-nut.
- `HeatSetInsertSpec`, `heat_set_insert(spec, color)`, `heat_set_insert_m3(length_kind)`, and
  `heat_set_insert_m3_spec(length_kind)` — heat-set threaded insert envelopes.

## Washers and pins

- `flat_washer(spec, detail, color)` / `iso7089_washer(size, detail)`, `iso709x_washer`,
  `iso7090_washer`..`iso7093_washer`, `din125_washer`, `din440_washer` (square hole),
  `din7349_washer`, and `din127_washer` (split helical spring washer).
- `iso2338_pin(size, length_mm, detail, color)` — parallel dowel pin with 45-degree end breaks.
- `iso8752_spring_pin(size, length_mm, detail, color)` — slotted spring pin (`brep.SlitTube`).
- `din976_rod(spec, detail, threads)` / `din976(size, length_mm, detail, threads)` — threaded
  rod.
- `solid_rivet(shank_diameter_mm, length_mm, head_diameter_mm, head_height_mm, color)`.

## Retaining rings and tab washers

- `din471_outline(shaft_mm)` / `din471_ring(shaft_mm, detail, color)` — DIN 471 type A
  external retaining ring (`RingOp`, `Din471Outline`) for 10 to 34 mm even shaft sizes; flat
  stamped ring with two lugs, plier holes, and a free bore, with `face-negative`,
  `face-positive`, `bore`, `groove-seat`, `lug-hole-1`, and `lug-hole-2` connectors.
- `din472_outline(bore_mm)` / `din472_ring(bore_mm, detail, color)` — DIN 472 internal
  retaining ring (`Din472Outline`) for every table size from 8 to 40 mm. Ten sizes use
  measured reference outlines; the remaining size rows are derived parametrically. The eight
  chamfered sizes carry 45-degree chamfers on both face boundaries; the 12/20 mm and
  parametric rings stay sharp. Connectors: `face-negative`, `face-positive`, `bore`,
  `free-outer`, `groove-seat`, `lug-hole-1`, `lug-hole-2`.
- `din93_tab_washer(size, detail, color)` — DIN 93 tab washer with a long external tab, built
  from `brep.TabWasher`.

## Axial snap-fit connectors

- `AxialSnapPinParams.new(base_radius_mm, neck_radius_mm, neck_height_mm, undercut_mm, tip_radius_mm, flare_angle_deg, lead_in_angle_deg, clearance_mm, top_clearance_mm, mouth_chamfer_mm, num_slots, slot_width_mm, slot_bottom_z_mm, embed_mm)`
  — validated 45-degree revolved split snap-pin parameters (`head_radius_mm`,
  `flare_height_mm`, `lead_in_height_mm`, `total_height_mm`, `void_depth_mm`).
- `axial_snap_pin_male_node` / `axial_snap_pin_female_void_node` — kernel `brep.SceneNode`
  geometry with mandatory vertical flex slots.
- `axial_snap_pin_male(params, name, color)` / `axial_snap_pin_female_void(params, name, color)`
  — `step_common.Component` wrappers with `mating_face` and (male) `tip` connectors.
- `axial_snap_ring_positions(count, bolt_circle_radius_mm, phase_deg)` and `AxialSnapFit`
  (`ring(params, bolt_circle_diam_mm, count, phase_deg, center_x, center_y)`, `on_pattern`,
  `at_points`, `attach_male_to`, `cut_female_from`, `join_pair`, `male_connectors`,
  `female_connectors`).

## Thread ridges and geometry helpers

- `external_thread_ridge(thread, length_mm, segments_per_turn, embed_mm)` and
  `internal_thread_ridge(thread, length_mm, segments_per_turn, embed_mm, radial_offset_mm)` —
  swept helical ridges that follow the ISO 68-1 basic profile.
- `external_thread_crest_radius_mm`, `external_thread_root_radius_mm`,
  `external_thread_ridge_center_radius_mm`, `internal_thread_crest_radius_mm`,
  `internal_thread_root_radius_mm`, `internal_thread_ridge_center_radius_mm`.
- `circle_profile`, `hole_profile`, `hex_profile_across_flats`, `hex_hole_across_flats`,
  `format_length`, `shank_tip_chamfer_mm`, `socket_lead_in_chamfer_mm`, `hex_head_chamfer_mm`,
  `socket_lead_in_hole_levels`, `socket_lead_in_hole`, `tip_chamfered_cylinder`,
  `chamfered_cylinder_ends`, `clamp_segments`, `thread_note`, `hex_socket_ring`,
  `fastener_thread_features`, `polyline_circle_approximation`.

## Patterns

`heat_set_insert_pilot_diam_mm`, `metric_clearance_hole_diam_mm`,
`metric_tap_drill_diam_mm`, `HeatSetInsertPattern` (`on_pattern`, `ring`, `rect`,
`cut_pockets_from`, `mate_connectors`), `BoltCirclePattern` (`on_pattern`, `ring`, `rect`,
`cut_clearance_holes`, `cut_tap_holes`, `mate_connectors`), and `DowelPinPattern` (`on_pattern`,
`ring`, `cut_pin_holes`, `mate_connectors`) build holes and mates from a
`sketch.PointPattern2D`.

## Blood API differences

- `low_profile_lengths_mm` is a function returning `Vec<f64>` rather than a `let` value.
- Constructor keywords are positional parameters with defaults; `Option` parameters are
  positional `Option.None` by default. `AxialSnapFit.ring` takes
  `(params, bolt_circle_diam_mm, count, phase_deg, center_x, center_y)` and `num_slots` is
  `i64` so negative values fail validation.
- `Component.size()` returns `geom.Vec3`; counts are `i64` where signed.
- `SocketedSolid.as_shape` emits a kernel boolean result rather than a distinct `Shape` variant;
  detailed screw thread-length and tip-chamfer checks use `brep.Shape.section_at_local`.
- The kernel B-rep splits conical bands into two faces each, so detailed socket screws report
  10 conical faces (5 analytic features), the ISO 4032 M2 and DIN 1587 nuts report 14, and the
  DIN 1587 revolved dome overshoots the nominal across-flats half-width by 0.00026 mm. DIN 472
  face chamfers are applied as two horizontal-plane edge passes (z = 0 and z = s).

## Tests

`blood test pkg/fasteners` — ISO 4762/4014/4017 heads, ISO 4032/4035/DIN 557/DIN 1587 nuts,
plain and spring washers, DIN 93 tab washers, DIN 471 and DIN 472 retaining rings, axial
snap-fit pins and patterns, pins, rods, rivets, extrusion and V-Slot T-nuts, heat-set inserts,
low-profile screw and Maker Store families, thread ridges, connectors, feature records,
detailed reference profiles, and pattern cuts and mates.
