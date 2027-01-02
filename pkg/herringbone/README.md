# herringbone

Low-level helpers for herringbone (helical zig-zag) gear geometry used by the stepped
planetary and Wolfrom builders.

- `hb_gear_outline` — clockwise external gear boundary in the XZ plane with backlash widened
  from the tolerance.
- `hb_external_boundary` / `hb_ring_bore` — phantom external boundary used as the bore of an
  internal ring gear (wound for use as a sweep hole).
- `hb_circle_outline` — sampled circle (clockwise or counter-clockwise).
- `hb_swept_gear_shape` — kernel swept solid following a true helix through `num_elbows + 1`
  linearly twisted sections, with sharp elbow creases and optional straight outlines/holes
  and smooth sides. Uses `brep.SweptProfile` (kernel B-spline loft).
- `hb_rotate_xz`, `hb_involute_xz`, `hb_involute_theta`, `hb_clean_polygon`, `hb_clamp`,
  `hb_deg2rad`, `HB_INVOLUTE_POINTS`, `HB_MAX_SWEEP_STEP_DEG`,
  `HB_MAX_SMOOTH_SWEEP_STEP_DEG`.

Run the tests with `blood test pkg/herringbone`.
