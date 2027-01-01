# Tools

| Tool | Package | Purpose |
| --- | --- | --- |
| `tools/gearbox_studio` | `gearbox_studio` | Interactive GPUI gearbox designer (`--gui`) plus CLI parameter sweeps and Blood/STEP/STL/3MF export. |
| `tools/actuator_studio` | `actuator_studio` | Interactive GPUI actuator designer (`--gui`) plus CLI motor/stage selection and Blood/STEP/exploded/cartridge/3MF export. |
| `tools/validate-urdf` | `validate_urdf` | Structural URDF validator (`xml_syntax`, `links`, `joints`, `topology`, optional `--check-meshes`; `[PASS|FAIL]` output, exit 0/1/2). |

Generated design packages are written under `designs/<pkg>/`; run them with
`blood run <pkg>.main -- <flags>`.
