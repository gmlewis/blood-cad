# Changelog

## Unreleased

- CLI: added `--collisions`, `--rl-task <path>`, `--blend <path>`, `--detail`,
  `--assembly-detail`, and `--threads`; `--3mf`/`--stl`/`--png` reject `--package`/`--bundle`;
  `--json-errors` reports stable error codes (`unknown_flag`, `invalid_value`, `usage_error`,
  `no_rl_task`, `design_check_failed`, `bad_output_path`, `blend_export_failed`, `cli_error`).
- Collision: new `pkg/collision` package (AABB broad phase, 15-axis OBB separating-axis test,
  contact policy) and `Component.placed_shapes` / `collision_reports` / `collision_checks` /
  `collision_report_text`; `inspect_json` populates the real `interference_summary`.
- RL task: `RlTaskKind`, `DomainRandSpec`, `RewardWeights`, `RlTaskSpec`,
  `Component.with_rl_task`, `rl_task_checks`, `rl_task_json`, optional `rl_task.json` in build
  packages, and `assembly_checks` integration.
- Detail/threads: optional `PartMeta.detail`, `DetailLevel`/`DetailPolicy`,
  `ThreadRepresentation`, `Component.to_design_cap`, `to_exploded_design_cap`, and capped
  assembly STEP writers.
- URDF: `Origin.is_identity()` (zero-argument) with `is_identity_tol`, `Link.with_colored_body`,
  `Joint.mimic_joint`, `Robot.to_urdf_file_checked`, `Robot.write_urdf_file` / `write_urdf`,
  `write_text_file`; units gained `Mass.lbs`, `Mass.to_lbs`, `Length.neg`, `Angle.add/sub/neg`,
  `Mass.add/sub/neg`, `Density.to_kg_per_m3`; ported kinematics/API/unit tests.
- Sketch: `Profile2D.circle_with_fit`, `hole_with_fit`, `tangent_rect`,
  `Sketch2D.stadium_link`, `link_arc`, `spoked_wheel`, `punch_mate_holes`, `with_hole_polygon`,
  `with_hole_slot`, and `HolePattern.validate`.
