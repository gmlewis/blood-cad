# cycloidal

Parametric multi-disk cycloidal reducer stage.

- `CycloidalParams.new(...)` validates lobe, pin, eccentricity, disk, output-pin and bore
  dimensions, including the cycloid sharpness limit (`e * (N + 1) / R < 0.85`), ring-pin
  overlap, valley curvature radius, eccentric-cam wall, and output-pin hole clearances.
- `cycloidal_layout` derives the ring-pin count, signed reduction (`-num_lobes`), hole radius,
  valley/crest radii, stack length, disk offsets/phases, pin positions.
- `cycloidal_kinematics` evaluates per-disk center offsets and lobe phases plus the output
  rotation for an input angle.
- `cycloidal_disk_outline` returns the closed CCW epitrochoid offset lobe outline.
- `cycloidal_gearbox` builds a `step_common.Component` with `ring`, `ring-pin-*`, `disk-*`,
  `eccentric-cam-*`, and `output-pin-*` layers and `ring-outer-seat`, `ring-face-a`,
  `ring-face-b`, `input-bore`, `output-face` mate connectors.

Run the tests with `blood test pkg/cycloidal`.
