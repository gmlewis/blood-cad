# wolfrom

Parametric Wolfrom (3K) planetary gearbox stage and design-space analysis helpers.

- `WolfromParams.new(...)` validates tooth counts, ring tooth difference (non-zero and
  divisible by `planet_count`), planet spacing, bores, and elbow count.
- `wolfrom_layout` derives fixed/output ring teeth (`Z_r1 = Z_s + 2 * Z_p`,
  `Z_r2 = Z_r1 + ring_tooth_diff`), the effective output-ring module, signed Willis reduction
  `((Z_s + Z_r1) * Z_r2) / (Z_s * (Z_r2 - Z_r1))`, radii, total length, and planet centers.
- `wolfrom_gearbox(params, y_up)` builds the straight extrusion stage; with `num_elbows > 0`
  it builds true-helix herringbone gears. Layers: `sun`, `planet-*-fixed`, `planet-*-neck`,
  `planet-*-output`, `ring-fixed`, `ring-output`, with `ring-outer-seat`, `input-bore`,
  `output-ring-outer-seat`, and `output-face` connectors.
- `wolfrom_check_undercutting`, `wolfrom_possible_planets`, `wolfrom_planet_uniqueness` —
  undercut limit, valid planet counts, and compound planet phasing groups.

Run the tests with `blood test pkg/wolfrom`.
