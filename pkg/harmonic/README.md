# harmonic

Parametric cup-style and flat (split-ring / pancake) harmonic drive stages.

- `HarmonicParams.new(...)` validates module, even tooth counts, tooth difference, gear/cup
  lengths, flex wall, pressure angle and wave-generator hub clearance.
- `harmonic_layout` derives circular-spline teeth (`flexspline_teeth + tooth_diff`), signed
  reduction (`-flexspline_teeth / tooth_diff`), pitch/tip/root radii and wave-generator
  major/minor radii.
- `harmonic_kinematics` evaluates wave-generator and output angles.
- `harmonic_flexspline_outline`, `harmonic_circular_spline_inner_outline`,
  `harmonic_wave_generator_outline` return closed CCW polygons (deformed elliptical or
  circular as-printed).
- `harmonic_gearbox` builds a `step_common.Component` with `ring`, `flexspline-teeth`,
  `flexspline-cup`, `flexspline-diaphragm`, and `wave-generator` layers and mate connectors.
- `FlatHarmonicParams`, `flat_harmonic_layout`, `flat_harmonic_gearbox` build the pancake
  split-ring variant with `ring-fixed`, `ring-output`, `flexspline-ring`, and
  `wave-generator` layers.

Run the tests with `blood test pkg/harmonic`.
