# `pkg/step_common`

S17 shared component model ported from `gmlewis/step/components/common`:

- `Metadata` — designation/standard/family/size/material/source provenance.
- `FeatureRecord`, `Approximation`, `Omission`, `ApproximationKind` — modeled/approximated/omitted
  feature documentation plus `chord_deviation`.
- `Component` and `ComponentLayer` — named, metadata-bearing, placed layers built from kernel
  `brep.Shape` geometry with `geom.Transform` placements, `common.MateConnector` connectors
  (validated through `common.MateConnector.validate`), and `motion.MotionClip` attachments.
- `Component.nodes`/`to_design`/`to_step` materialize layers as brep scene nodes and STEP text.

The sibling `Placement` type is `geom.Transform` (millimeters/degrees); the sibling detail and
thread enums live in `pkg/cad/part.blood`. The CAD bridge
(`BodyPart.from_scene_node`, `BodyPart.from_step_component`, `Component.from_step_component`,
`Component.from_step_layer(s)`, `step_component_layer_names`) lives in `pkg/cad/step-bridge.blood`
because it converts these components into `cad` bodies and `cad.Component` values.
