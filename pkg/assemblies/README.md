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

Run the tests with `blood test pkg/assemblies`.
