---
name: blood-cad-urdf
description: Build robot and mechanism descriptions in Blood with pkg/urdf and pkg/cad — links, joints, inertia, forward kinematics, diagnostics, URDF XML, MJCF export, mates and attachments, mass/CoM/inertia analysis. Use for assemblies, robotics, statics or URDF/MJCF outputs.
---

# Assemblies, URDF and analysis

## Two levels

1. **`urdf` package** — direct robot model mirroring the MoonBit `gmlewis/urdf` API:
   `Robot`, `Link`, `Joint`, `Inertial`, `Inertia`, `Visual`, `Collision`, `Geometry`,
   `Material`, `Origin`, `JointLimit`, `JointDynamics`, `JointMimic`, `Transmission`,
   `LoopConstraint`, diagnostics, XML, MJCF, kinematics.
2. **`cad` package** — intent-tree `Component` with mates and attachments that *compiles to*
   a `urdf.Robot`, a world-posed STEP design, BOM, inspection JSON and analysis. Prefer this
   for mechanical assemblies; use `urdf` directly for pure robotics/simulation models.

Units: `urdf` internals are **meters, radians, kg, kg·m²**; CAD helpers take **mm/degrees**
(`Geometry.box_mm`, `Inertial.from_box_density(sx_m, sy_m, sz_m, density)`,
`JointLimit.deg(lower_deg, upper_deg, effort, velocity)`, `Origin.from_mm_deg(...)`).

## `pkg/urdf` quick reference

```blood
let robot = urdf.Robot.new("demo")
    .with_documentation("two-link arm")
    .add_link(urdf.Link.new("base").with_inertial(
        urdf.Inertial.from_box_density(0.2, 0.1, 0.05, geom.Density.aluminum_6061())))
    .add_link(urdf.Link.new("arm").with_inertial(
        urdf.Inertial.from_cylinder_density(0.02, 0.3, geom.Density.pla())))
    .add_joint(urdf.Joint.revolute("shoulder", "base", "arm",
        urdf.JointLimit.deg(-90.0, 90.0, 10.0, 2.0))
        .with_axis(geom.Vec3.unit_y()))
```

- **Geometry**: `box/box_mm`, `cylinder/cylinder_mm`, `sphere/sphere_mm`, `mesh/mesh_mm`.
- **Inertia**: `Inertia.zero/diagonal/new/add/scale/rotate/shift_by_offset/to_matrix/from_matrix`;
  `Inertial.from_box(_density)(_at)`, `from_cylinder(_density)`, `from_tube(_density)`,
  `from_sphere(_density)`, `from_geometry_density`, `from_triangles_density` /
  `from_triangles_mm_density` (signed-tetrahedron mesh integration, meters/mm), `combine(list)`,
  `transform_by(t_m)`, `transformed_by_mm(t_mm_deg)`, `transformed_m(xyz_m, rpy_rad)`, `moved_mm`.
- **Visuals/Collisions**: `Visual.new(geometry).with_name().with_origin().with_color(name, rgba)`;
  `Collision.new(geometry).with_name().with_origin()`; `Link.with_body(geometry, name)` adds both.
- **Joints**: `Joint.new/fixed/revolute/continuous/prismatic(name, parent, child[, limit])` with
  `.with_origin`, `.with_axis`, `.with_limit`, `.with_dynamics`, `.with_mimic`,
  `.with_gear_reduction(driver, reduction, offset)`. `JointLimit.new/rad/deg/limit`,
  `JointDynamics.new(damping, friction)`, `JointMimic.new(joint, multiplier, offset)`.
- **Robot**: `.with_version`, `.with_documentation`, `.add_material`, `.add_link(s)`,
  `.add_joint(s)`, `.add_transmission`, `.add_loop_constraint`, `.get_link`, `.get_joint`,
  `.attach_child(parent, joint_name, child_link, joint_type)`, `.attach_fixed/revolute/continuous/prismatic`,
  `.root_link()`, `.total_mass_kg()`.
- **Kinematics**: `robot.forward_kinematics(Map<str, f64>) -> Map<str, geom.Transform>`
  (meters/radians; roots identity; mimic joints resolved), `robot.link_world_origins(...)`.
- **Diagnostics**: `robot.diagnostics() -> Vec<Diagnostic>`, `robot.has_errors()`.
  Structural problems are `Error`; mass/inertia problems are `Warning`. `Diagnostic.severity(d)`,
  `Diagnostic.message(d)`, `Diagnostic.msg(d)`.
- **XML**: `robot.to_urdf_xml()` / `to_string()`; checked export `to_urdf_file_checked()`
  (fails `UrdfError` on the first error diagnostic).
- **MJCF**: `robot.to_mjcf_string()` (legacy defaults) and
  `robot.to_mjcf_with_options(MjcfOptions.default().with_include_floor(false)...)`;
  `Robot.attach_revolute/continuous/prismatic` accept an optional trailing `reduction` that
  adds a `Transmission.simple` named `<joint_name>_trans`.

## `cad.Component` assemblies

`attach` snaps the child mate onto a parent mate and adds a joint:

```blood
let base = cad.Component.new("base")
    .add_body(cad.BodyPart.box_mm("plate", 60.0, 40.0, 6.0))
    .add_mate_mm_deg("shoulder", 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, geom.Vec3.unit_y())
let arm = cad.Component.new("arm")
    .add_body(cad.BodyPart.box_mm("link", 120.0, 10.0, 14.0).at(60.0, 0.0, 7.0))
let robot_comp = base.attach("shoulder_joint", "shoulder", arm, "origin",
    cad.JointSpec.revolute_deg(-90.0, 90.0, 8.0, 2.0).with_flip_axis())
```

Key rules (see `blood-cad-debugging` when something lands at the origin):

- Every `Component` starts with an `"origin"` mate at identity (+Z). Add more with
  `.add_mate_mm_deg(name, x, y, z, rx_deg, ry_deg, rz_deg, axis)` or `.add_mate(MateConnector)`.
- Default snapping aligns child axis **anti-parallel** to the parent axis (shaft into bore).
  Use `.with_flip_axis()` on the `JointSpec` to keep axes parallel (hinges, stacked stages).
- `JointSpec.merge_rigid()` folds child bodies into the parent link (no joint); `.fixed()`,
  `.revolute(...)`, `.continuous(...)`, `.prismatic(...)` create URDF joints. Add
  `.with_mimic(mimic)`, `.with_dynamics(d)`, `.with_reduction(r)` as needed.
- Attach grandchildren to the child component *before* attaching that child to its parent.
- `attach_exploded(..., spec, ExplodeSpec.along_mate(distance_mm, order))` controls exploded
  views (`Component.to_exploded_design(scale, trace_lines, cap, joint_positions)` applies URDF
  forward kinematics before offsets, and `cad.ExplodeStack`/`cad.ExplodeLayer` compute
  collision-free coaxial layer offsets for any `brep.Design`); `attach_internal` keeps a part
  out of the BOM.
- `Component.to_design()` poses links at zero joint angles; `.to_design_posed(positions)` uses
  URDF forward kinematics (`Map<str, f64>` in radians/meters); `.compile().links[i].world` gives
  world transforms (mm/degrees).

## Outputs and checks

| Goal | Call / flag |
| --- | --- |
| URDF XML | `comp.to_urdf_xml()`; CLI `--urdf out.urdf` |
| Parse URDF XML | `parse_urdf_from_string_result(xml)` → `ParseUrdfResult.Ok`/`.Err`; `parse_xml_node(xml)`; `format_urdf_parse_error(info)` |
| Robot model | `comp.to_robot()` |
| Validate structure | `comp.to_robot().diagnostics()` |
| MuJoCo MJCF | `robot.to_mjcf_string()`; `robot.to_mjcf_with_options(MjcfOptions.default().with_mesh_dir(...).with_home_qpos(...).with_actuators(...).with_keyframe(...))` |
| ROS 2 bundle | `UrdfBundle.new(package_name, robot).add_mesh_text(path, text).with_mjcf_options(...)` → `.files(checked)` / `.write_to_dir(dir, checked)` (needs `std.sys.Fs`) |
| Flat STEP | `comp.to_design().write_step(path)`; CLI `--step` |
| STEP assembly | `comp.write_step(path)` (multi-link components export AP242 product hierarchy) |
| Multi-product STEP | `comp.write_assembly_step(path)` / `comp.to_assembly_step()`; CLI `--assembly` |
| Exploded STEP | `comp.write_step_exploded(path, scale)`; CLI `--exploded` |
| Posed STEP | `comp.write_step_posed(path, positions)` |
| Per-link STEP | CLI `--print-parts dir` |
| Mass / CoM / inertia | `comp.total_mass_kg()`, `.mass_kg()`, `.center_of_mass_m()`, `.combined_inertial()` |
| Static torque report | `comp.analyze()` (per-joint gravity torque, safety = effort / |torque|, warning < 1.5) |
| Inspection JSON | `comp.inspect_json()`; CLI `--inspect-json` |
| BOM CSV | `comp.bom().to_csv()`; CLI `--bom file.csv` |
| Assembly plan | `comp.assembly_plan_text()` |

`analysis` at zero pose uses gravity 9.81 m/s², and `inspect_json()` torque margins use
9.80665 m/s² (passive joints with zero effort report safety factor 0 and `ok` true); revolute and
continuous joints report torque about their axis from the subtree mass below them. Orient links
horizontally relative to a horizontal hinge axis to see meaningful gravity torques.
