# Schemas

JSON Schema documents (draft 2020-12) and matching examples for the machine-readable
artifacts produced by blood-cad.

| Schema | Artifact |
| --- | --- |
| `inspect.schema.json` | `blood-cad/inspect@1` document printed by `--inspect-json` / `Component.inspect_json()` |
| `dimensions.schema.json` | Dimensions report |
| `provenance.schema.json` | Component provenance document |
| `mesh-provenance.schema.json` | 3MF `Metadata/provenance.json` (`blood-cad/mesh-provenance@1`) |
| `motions.schema.json` | Motion clips (`motions@1`) |
| `rl-task.schema.json` | RL task definition |
| `rl-policy.schema.json` | RL policy definition |

Each `*.example.json` is a valid instance of the schema beside it.
