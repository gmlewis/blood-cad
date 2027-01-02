# Scripts

| Script | Purpose |
| --- | --- |
| `build-kernel.sh` | Build the Rust SolidCore bridge into `pkg/kernel/vendor/lib/libbloodcad_kernel.a` (honors `SOLIDCORE_ROOT`; default `../storytold/solidcraft`). |
| `build-gpui.sh` | Fetch/build the public `gmlewis/blood-gpui` shim into `pkg/kernel/vendor/lib/libgpui_shim.a`. |
| `new-example.sh` | Scaffold a new design package from `templates/starter`. |
| `validate-step` | Validate STEP files (ISO 10303-21 envelope, real syntax, references, shell/edge topology, orientation, planarity, optional OCCT/gmsh tessellation). Wraps `tools/validate-step`. |
| `validate-urdf` | Validate a URDF file (`xml_syntax`, `links`, `joints`, `topology`, optional meshes). Wraps `tools/validate-urdf`. |
| `schema-test` | Validate every `schemas/*.schema.json` contract and its matching `.example.json` (required metadata, schema tag prefix, example conformance, negative checks). Wraps `tools/schema-test`. |
| `test-all.sh` | Fast gate: `blood check`, `blood lint`, and core package tests. |
| `test-full.sh [section]` | Full gate, optionally one named section so CI jobs can run in parallel: `packages`, `examples`, `cli-a`, `cli-b`, `gearbox-a`, `studio-b`, `actuator`, `snapshot` (no argument runs all). |

No Python scripts are used in this repository. Optional external tools (`solidcraft-cli`,
Blender CLI, `occt-draw`/`DRAWEXE`, `gmsh`) are checked at runtime and reported as errors
when missing (`validate-step --no-mesh` skips tessellation and skips the OCCT checkshape
when OCCT is not installed).
