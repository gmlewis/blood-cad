# assemblies

Ordered lists of placed `step_common.Component` instances.

- `Assembly.new(name, description, documentation)` creates an empty assembly; `add` / `add_at`
  place a component with a unique instance name (auto-suffixed `-2`, `-3`, ... on collision).
- `linear_pattern` and `circular_pattern` place repeated instances around a base placement.
- `nodes()` materializes every layer as a `brep.SceneNode` named `instance/layer`;
  `bounding_box()` returns the world-axis-aligned bounds.
- `to_step(checked)` writes a flat STEP design; `to_assembly_step(assembly_name)` writes an
  AP242 assembly with one product occurrence per materialized layer.
- `features()` aggregates component feature records, de-duplicating names and keeping the
  largest deviation for shared approximation names.
- `schedule()` groups identical components into `PartScheduleEntry` rows; `schedule_text()`
  prints one line per part.
- `connector_sidecar()` writes the tab-separated connector table with `<instance>/<connector>`
  names in the assembly frame.
- `placed_shapes()`, `collision_reports()`, `collisions()`, `contacts()`,
  `interference_fits()`, `disconnected_instances()` and `is_connected()` validate placed
  instances using oriented bounding boxes (see `pkg/collision`).
- `add_mate_pair(parent_instance, child, pair, instance_name)` resolves a `common.MatePair`
  between a placed parent connector and a child connector and places the child.
- `with_motion(s)` / `motions()` / `motions_json()` attach kinematic clips and serialize
  them as `blood-cad/motions@1` JSON.
- `plate_with_hole(width_mm, depth_mm, thickness_mm, hole_diameter_mm, name)` builds a
  centered rectangular plate with an analytic central through hole and `face-top`,
  `face-bottom`, and `hole-1` connectors.

Run the tests with `blood test pkg/assemblies`.
