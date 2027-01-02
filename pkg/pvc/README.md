# pkg/pvc

Schedule 40/80 PVC pipe, socket fittings, and box-frame helpers following ASTM D1785 (IPS pipe
dimensions) and ASTM D2466 (socket fitting envelopes). Every builder returns
`step_common.Component` with kernel `brep.Shape` layers and `common.MateConnector` frames.

## Dimensions

- `PvcSchedule` — `Schedule40` / `Schedule80` (`label()`, `tag()`).
- `PvcSize` — trade size, schedule, OD/ID, socket bore/outer/depth, through bore, and
  center-to-seat lay lengths.
- `pvc_size(trade_size, schedule, bore_clearance_mm)` — looks up `"1/2"`, `"3/4"`, `"1"`,
  `"1-1/4"`, `"1-1/2"`, `"2"`; `pvc_trade_sizes()`, `pvc_default_color(schedule)`.

## Pipe and fittings

```blood
let s = pvc_size("3/4") ?? abort
let pipe = pvc_pipe(s, 120.0, cad.DetailLevel.Simplified) ?? abort
let elbow = elbow_90(s) ?? abort
let (placement, _) = common.snap_connectors(
    elbow.connector("socket-b") ?? abort, pipe.connector("end-a") ?? abort,
)
```

- `pvc_pipe(size, length_mm, detail, color)` — cut-to-length tube along `+Z` with chamfered
  ends at `Detailed`; mates `end-a` (`-Z` at `z = 0`) and `end-b` (`+Z` at `z = length`).
- `coupling`, `cap`, `reducer_coupling(large, small, ...)` — straight/reduced socket bodies
  with internal pipe stops; `socket-*` are female `CylindricalBore` mates at the stop with
  `mouth-*` `PlaneFace` mates at the rim, and an `origin` datum.
- `elbow_90`, `elbow_45` — toroidal hollow bends with socket collars in the XZ plane.
- `tee`, `cross`, `corner_3way`, `four_way_tee`, `five_way` — single trimmed `PipeJunction`
  solids with socket mates along each port axis.
- `flange(size, base_diameter_mm, base_thickness_mm, bolt_circle_mm, bolt_hole_mm, detail, color)`
  — mounting base with a central through bore and four bolt holes, plus a socket collar.

`detail` is `cad.DetailLevel`; `color` is `Option<geom.Rgb>` (default material color).

## Box frames

- `PvcFrameItem { role, trade_size, length_mm, count }`.
- `pvc_box_frame_cut_list(width_mm, depth_mm, height_mm, size)` — pipe cut lengths
  `span - 2 * center_to_seat_90_mm` and 8 corner fittings.
- `pvc_box_frame_assembly(...)` — 8 corner elbows and 12 cut pipes placed into one component.

## Tests

`blood test pkg/pvc` — size tables, pipe/fitting solids (closed shells, conical chamfers,
toroidal elbows, spherical corners), socket snapping via `common.snap_connectors`, and box
frame bounds.
