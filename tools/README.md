# Tools

| Tool | Package | Purpose |
| --- | --- | --- |
| `tools/gearbox_studio` | `gearbox_studio` | Interactive GPUI gearbox designer (`--gui`) plus CLI parameter sweeps and Blood/STEP/STL/3MF export. |
| `tools/actuator_studio` | `actuator_studio` | Interactive GPUI actuator designer (`--gui`) plus CLI motor/stage selection and Blood/STEP/exploded/cartridge export. |

Generated design packages are written under `designs/<pkg>/`; run them with
`blood run <pkg>.main -- <flags>`.
