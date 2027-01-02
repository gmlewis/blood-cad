# sensors

The SparkFun 6DoF IMU Breakout - BMI270 (Qwiic)
(`SEN-22397` 1"x1" and `SEN-22398` Qwiic Micro) is built as an exact kernel B-rep
`step_common.Component`:

- `Bmi270FormFactor` and `Bmi270Params.qwiic_1x1` / `qwiic_micro` validate thickness and
  mounting-hole diameter.
- `bmi270_layout` computes the board outline, total height, mounting-hole centers, and IMU
  center.
- `sparkfun_bmi270` builds the rounded-rectangle FR-4 PCB (mounting holes plus optional 1x6
  PTH header rows), the BMI270 LGA-14 package, the right-angle Qwiic JST-SH connectors, and
  `mount-bottom` / `mount-top` / `imu-origin` / `hole-*` / `pth-*` / `qwiic-*` mate
  connectors.

Box placements use origin-centered `brep.Shape.box` transforms positioned so the
documented component bounds are preserved (see `docs/boundaries.md`).

Run the tests with `blood test pkg/sensors`.
