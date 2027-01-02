# differential

Parametric 2-motor, 2-DOF bevel gear differential built on `pkg/gears` bevel gears.

## API

- `BevelDifferentialParams` / `BevelDifferentialParams.new(module_mm, input_teeth,
  output_teeth, face_width_mm, input_bore_diameter_mm, output_bore_diameter_mm,
  backlash_mm)` — validated request (tooth counts `>= 12`, positive module and face width,
  non-negative bores).
- `BevelDifferentialLayout` / `bevel_differential_layout` — derived pitch radii, roll ratio
  `Z_out / Z_in`, and input/output apex mounting offsets.
- `differential_forward_kinematics` — `pitch = (theta_a + theta_b) / 2`,
  `roll = (theta_a - theta_b) / (2 * roll_ratio)`.
- `differential_inverse_kinematics` — `theta_a = pitch + roll_ratio * roll`,
  `theta_b = pitch - roll_ratio * roll`.
- `bevel_differential` — `step_common.Component` with input bevel A along `+X`, input bevel
  B along `-X`, the output bevel along `-Z` at `z = input_pitch_radius`, a centered
  pitch-spider hub cylinder, and `motor-a-input`, `motor-b-input`, `output-shaft`
  connectors.

Run the tests with `blood test pkg/differential`.
