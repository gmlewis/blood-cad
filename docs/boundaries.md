# Boundaries and architectural deviations

`blood-cad` evaluates real B-rep geometry through the SolidCore kernel (`kernel/` →
`pkg/kernel` → `pkg/brep` → `pkg/cad`) instead of the nominal/CSG evaluator used by the
MoonBit sibling repositories. The following differences are intentional and covered by tests
where noted.

| Area | Sibling behaviour | blood-cad behaviour |
| --- | --- | --- |
| Solid evaluation | Nominal CSG / STEP tree parsed and evaluated in-library | Kernel evaluates every solid through `brep.Shape` / `brep.SceneNode`; no nominal CSG ABI (`solidcore_abi_version`, `eval_csg_step_native`, `design_csg_layers_json`, `eval_design_step_native` are absent) |
| STEP import | Full Part-21 parser/repository with 156 typed entities and `ImportedStep` query/edit APIs | `brep.Shape.imported_step(text)` sends STEP text to the kernel importer, unions solids and discards graph/names/colors; `pkg/step` provides formatting, tolerances, version and raw entity helpers only |
| glTF export | Nominal proxy shapes and `gltf_needs_proxy` / `to_gltf_checked` | Every body is tessellated by the kernel, so the proxy pass is unnecessary; `inspect_json` reports `"gltf_proxies": false` (tested in `pkg/cad/cad_tests.blood`) |
| `--assembly-instanced` | Deduplicated instanced product hierarchy | Same product hierarchy as `--assembly` (documented in `README.md` CLI table and exercised by the CLI contract) |
| `--view` | Live SolidCraft streaming with `--verbose` per-command progress and optional preprocess scripts | Writes the STEP document, then opens it in SolidCraft (`open -a SolidCraft`, `xdg-open`, or `BLOOD_CAD_NO_OPEN=1`); `--verbose` is accepted for compatibility |
| Blender `.blend` | Runs the Blender CLI (`$BLENDER`, `~/tools/bin/blender`, standard install locations, `PATH`) | Same lookup and CLI invocation; when Blender is unavailable the run exits 1 with a `blend_export_failed` JSON error code |
| Detailing | Nominal detail levels drive CSG feature generation | `--detail` / `--assembly-detail` parse and validate levels; `--assembly-detail` omits bodies tagged with `PartMeta.detail` above the cap from design/assembly/exploded STEP (printable parts are unaffected) |
| Checked export / diagnostics | `Design.diagnostics` rejects nominal-boolean problems and dropped nested booleans; checked glTF refuses fillets, chamfers and imported STEP | Kernel evaluates booleans, fillets and chamfers, so `Design.diagnostics` reports empty designs only and `to_step_file_checked` / `to_gltf_checked` accept them (tested in `pkg/brep/diagnostics_tests.blood`) |
| Mate layer | `urdf.MateConnector` alias, `snap_mates -> (Origin, Vec3)`, `Joint.from_mates`, `Link.rebase_to_mate` | Canonical `MateConnector`/`MateKind`/`MateGender`/`MatePair` live in `pkg/common`; `urdf.snap_mates`, `Joint.from_mates`, `Joint.from_pair`, and `Link.rebase_to_mate` consume them; `cad` wraps `snap_mates`/`snap_mates_axis`/`interface_anti_parallel`; Blood has no type alias so `urdf` refers to `common.MateConnector` directly |
| External checks | OCCT / Python / MuJoCo scripts for interference, sections, golden screenshots, RL simulation | Not ported under the no-Python rule; overlap analysis uses `pkg/collision` (placed OBB SAT test). Mesh/volume/section work goes through the SolidCore kernel or `solidcraft-cli` |
| Motions | `MotionClip` / `motions@1` keyframes in URDF bundles and `rl_task.json`, plus procedural `MotionRig` | Canonical clip types live in `pkg/motion` (`MotionClip`, `MotionSample`, `MotionPartTransform`, `Quat`, modes) with `motions@1` JSON, `Component.with_motion(s)`/`with_joint_motion(s)`, `Robot.evaluate_motion`/`sample_motion_qpos`/`motion_to_part_clip`, MJCF motion keyframes, and `--motions`/`--list-motions`; derived clips are represented by a source enum (capturing closures cannot be stored in Blood), baked part clips use precomputed samples, `cad.motion_part_from_mate` builds a transform from a mate, and `MotionRig` is not present |
