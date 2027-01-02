# Tools

| Tool | Package | Purpose |
| --- | --- | --- |
| `tools/gearbox_studio` | `gearbox_studio` | Interactive GPUI gearbox designer (`--gui`) plus CLI parameter sweeps and Blood/STEP/STL/3MF export. |
| `tools/actuator_studio` | `actuator_studio` | Interactive GPUI actuator designer (`--gui`) plus CLI motor/stage selection and Blood/STEP/exploded/cartridge/3MF export. |
| `tools/validate-urdf` | `validate_urdf` | Structural URDF validator (`xml_syntax`, `links`, `joints`, `topology`, optional `--check-meshes`; `[PASS|FAIL]` output, exit 0/1/2). |
| `tools/validate-step` | `validate_step` | STEP validator: ISO 10303-21 envelope and real syntax, `#id` references, shell membership, two-face edge use, orientation, PLANE planarity, and optional OCCT/gmsh checkshape + watertight STL mesh (`--no-mesh`, `--gmsh`, `--deflection MM`, `--planarity-tol MM`, `--json`, `--quiet`; exit 0/1/2). |
| `tools/step-stats` | `step_stats` | Parse-only STEP structure introspection: entity/surface counts and point bounding box (`<file.step> [--json]`, `--self-test`, `--help`). |
| `tools/schema-test` | `schema_test` | Validate `schemas/*.schema.json` contracts and examples, or validate a generated document with `--validate <schema.schema.json> <document.json>`. |

Generated design packages are written under `designs/<pkg>/`; run them with
`blood run <pkg>.main -- <flags>`.
