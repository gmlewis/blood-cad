# stepped

Parametric stepped (compound) planetary gearbox stage.

- `SteppedPlanetaryParams.new(...)` validates tooth counts, planet spacing, the single-fixed-
  ring assembly condition `(Z_s * Z_p2 + Z_r * Z_p1) % (planet_count * Z_p1) == 0`, bores, and
  herringbone elbow count.
- `stepped_planetary_layout` derives the fixed ring teeth, exact reduction
  `1 + (Z_r * Z_p1) / (Z_s * Z_p2)`, center distance, planet/casing envelope radii, total
  length, and planet orbit centers.
- `stepped_sun_mesh_backlash_mm` / `stepped_ring_mesh_backlash_mm` return the clearance each
  mesh needs for low-tooth-count suns and small planet tiers.
- `stepped_planetary_gearbox(params, y_up)` builds the straight extrusion stage; with
  `num_elbows > 0` it builds true-helix herringbone gears using the `herringbone` helpers.
  Layers: `sun`, `planet-*-tier1`, `planet-*-tier2`, `ring`, `ring-sleeve`, with
  `ring-outer-seat`, `input-bore`, `output-face`, and `planet-*-bore` connectors.

Run the tests with `blood test pkg/stepped`.
