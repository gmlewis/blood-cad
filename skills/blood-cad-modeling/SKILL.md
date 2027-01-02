---
name: blood-cad-modeling
description: Author parametric parts in Blood with the fluent brep/sketch/cad/components API — sketches, profiles, primitives, booleans, fillets, chamfers, shells, patterns, gears, components and BOM metadata. Use when writing or changing model geometry.
---

# Modeling with blood-cad

All models are Blood values in a workspace package. Build a value, then evaluate it through the
kernel when you need mass properties, tessellation, or a STEP file.

## 1. Fluent single parts (`brep`)

`brep.Shape` constructors return shapes; `.with_name(...)` / `.with_color(...)` / `.to_node()`
turn a shape into a placed `brep.SceneNode`. Builders take ownership (`move` receiver), so chain
them directly.

```blood
let plate = brep.Shape.extruded_sketch_centered(
        sketch.Sketch2D.rounded_rect(80.0, 50.0, 8.0)
            .with_bolt_circle(0.0, 0.0, 4, 56.0, 5.0, 45.0)
            .with_rect_hole(0.0, 0.0, 30.0, 16.0),
        geom.Plane.XY,
        6.0,
    )
    .with_name("plate")
    .with_color(geom.Rgb.blue())
    .fillet(1.0, brep.EdgeSelector.on_horizontal_plane(3.0))
    .union_with(brep.Shape.cylinder(18.0, 12.0).with_name("boss").translate(0.0, 0.0, 9.0))
```

Shape constructors (all centered unless noted):

| Constructor | Geometry |
| --- | --- |
| `brep.Shape.box(sx, sy, sz)` | box centered on origin |
| `brep.Shape.cylinder(diameter, height)` | cylinder along Z, centered |
| `brep.Shape.cone(base_diameter, top_diameter, height)` | frustum along Z, centered |
| `brep.Shape.sphere(diameter)` | sphere |
| `brep.Shape.torus(major_diameter, minor_diameter)` | ring torus about Z |
| `brep.Shape.extruded(profile, plane, thickness)` | `sketch.Profile2D` from level 0 to +thickness |
| `brep.Shape.extruded_between(profile, plane, lo, hi)` | explicit levels along the plane normal |
| `brep.Shape.extruded_sketch(s, plane, thickness)` / `extruded_sketch_centered` | `sketch.Sketch2D` |
| `brep.Shape.revolved_z(profile, angle_deg)` | profile in XZ (x=radius, y=height) revolved about Z |
| `brep.Shape.revolved_about(profile, plane, axis_point, axis_dir, angle_deg)` | general revolution |
| `brep.Shape.lofted(sections, degree)` | loft through `Vec<LoftSection>`; `LoftSection.new(profile, z)` and `.rotated_deg(deg)` define sections, `degree` 1 = ruled and 3 = smooth |
| `brep.Shape.lofted_3d(sections, degree)` | loft through closed 3D polygon sections |
| `brep.Shape.imported_step(text)` | solid parsed/imported from STEP text |
| `brep.ExtrudedArcProfile.new(segments, height, round_bore, holes)` | analytic line/arc extrusion (`.with_pattern_holes(pattern, diam)`, `.as_shape()`, `.volume()`) |
| `brep.SweptProfile.new(path, profile, ...)` | profile swept along a `SweepPath` (`SweepPath.from_helix(helix_path(...))`); flags for caps, straight outline/holes, smooth sides, scales and sections (`.as_shape()`, `.volume()`, `.bounding_box()`) |
| `brep.BevelGearBody.new(back, front, teeth, root_z, front_z, bore_r, apex_z, tan_half)` | front-to-back bevel tooth loft with analytic bore (`.with_tips/.with_smooth/.with_chamfer`, `.validate()`, `.as_shape()`, `.volume()`) |
| `brep.text_at(text, x, y, z, font, ...)` | embossed text nodes from a `brep.Font`; `brep.load_font("baloo")` loads the bundled gzip JSON font, `Design.add_text_on_face(target, text, Face.Top, font)` places text on a bounding-box face |
| `components.CapstanParams.new(...)` / `capstan_layout` / `capstan_drive(params)` | capstan/cable drive `step_common.Component` with drums, tangent strands and mate connectors |
| `components.WormGearParams.new(...)` / `worm_gear_layout` / `worm_gear_drive(params)` | 90° worm gear drive `step_common.Component` with involute wheel and swept helical threads |

`brep.SceneNode` methods: `.with_name`, `.with_color(geom.Rgb)`, `.translate(x,y,z)`,
`.translate_vec`, `.rotate_x/y/z(deg)`, `.rotate_axis(axis, deg)`, `.transform(t)`,
`.with_placement(t)`, `.union_with(other)`, `.cut_with(cutter)`, `.intersect_with(other)`,
`.fillet(radius, selector)`, `.chamfer(size, selector)`,
`.shell(thickness, face_selector)`, `.drill(pattern, hole_diameter, z0_mm, depth_mm)`.
Free helpers: `union_all(nodes, name)`, `difference(base, cutters, name)`.

Edge selectors (`brep.EdgeSelector`): `.all()`, `.on_plane(normal, point)`,
`.on_horizontal_plane(z_mm)`, `.parallel_to(dir)`, `.near_point(point, tol)`,
`.in_box(center, half)`.
Face selectors (`brep.FaceSelector`): `.none()`, `.on_plane(normal, point)`,
`.on_horizontal_plane(z_mm)`, `.near_point(point, tol)`, `.in_box(center, half)`.

Queries on a node (all need `kernel.Solidcore`, fail `kernel.Error`):
`.mass_properties()`, `.volume_mm3()`, `.bounds()`, `.tessellate(chord_mm)`,
`.to_step_text()`, `.write_step(path)`, `.write_stl(path, chord_mm)`.

## 2. Sketches and 2D profiles (`sketch`)

`sketch.Sketch2D` — centered fluent 2D kit with exact line/arc/cubic segments:

```blood
let s = sketch.Sketch2D.rounded_rect(60.0, 40.0, 6.0)   // width, height, corner radius
    .with_hole_circle(0.0, 0.0, 8.0)                     // x, y, diameter
    .with_bolt_circle(0.0, 0.0, 6, 34.0, 3.4, 0.0)       // cx, cy, count, bcd, hole diam, start deg
    .with_rect_hole(0.0, 0.0, 20.0, 10.0)
    .with_slot_hole(0.0, 0.0, 20.0, 6.0, 0.0)
    .with_polygon_hole(0.0, 0.0, 6, 4.0, 0.0)            // hex socket
    .with_pattern_holes(pattern, 3.0)
```

Constructors: `Sketch2D.rect(w, h)`, `rect_corner(w, h)`, `rounded_rect(w, h, r)`,
`circle(radius)`, `slot(length, width)`, `polygon(points: Vec<Vec2>)`,
`regular_polygon(sides, radius, start_deg)`, `from_loop(loop)`.
Transforms: `.translate(dx, dy)`, `.rotate_deg(deg)`, `.scale(f)`. Convert with `.to_profile()`.

Lower level `sketch.Loop2` / `sketch.Seg2` / `sketch.Profile2D`:
`Loop2.rect`, `centered_rect`, `rounded_rect`, `circle(center, radius)`, `slot(length, width)`,
`regular_polygon(sides, radius, start_deg)`, `polygon(points)`; `Loop2.signed_area`,
`bounds(arc_segs)`, `polyline(arc_segs)`, `translate`, `rotate_deg`, `scale`, `reversed`.
`Seg2` segments are `Seg2.Line`, `Seg2.Arc`, and `Seg2.Cubic` (cubic Bezier control points
`p0`, `p1`, `p2`, `p3`); `Seg2.sample(n)` and `Loop2.signed_area` cover all three.
`Profile2D.new(outer)`, `.add_hole(loop)`, `.with_hole_circle(x, y, diam)`,
`.with_bolt_circle(cx, cy, count, bcd_radius, hole_diam, start_deg)`, `.area()`, `.normalized()`.

Point patterns: `PointPattern2D.ring(count, diam_mm, phase_deg, cx, cy)`,
`.grid(cols, rows, dx, dy, cx, cy)`, `.line(count, spacing, angle_deg, x0, y0)`,
`.rect(width, height, cx, cy)`, `.from_points`, `.translate`, `.rotate_deg`, `.combine`.

`sketch.Fit`: `.Nominal`, `.Close`, `.Free`, `.Press` with `.per_face_mm()` and `.hole_diam(nominal)`.
`sketch.HolePattern`: `.bolt_circle(count, bcd_mm, hole_diam_mm, pilot_diam_mm, start_deg)`,
`.bearing_seat(outer_diam_mm, bore_diam_mm)`, `.single_bore(diam_mm)`, `.describe()`.

## 3. Components, bodies and metadata (`cad`)

`cad.BodyPart` keeps geometry (mm) and inertial data (kg/m²) in sync:

| Constructor | Notes |
| --- | --- |
| `cad.BodyPart.box_mm(name, sx, sy, sz)` | centered box |
| `cad.BodyPart.cylinder_mm(name, diameter, length)` | along Z, centered |
| `cad.BodyPart.tube_mm(name, outer_diam, inner_diam, length)` | hollow along Z |
| `cad.BodyPart.sphere_mm(name, diameter)` | sphere |
| `cad.BodyPart.cone_mm(name, base_diam, top_diam, height)` | frustum |
| `cad.BodyPart.extruded_profile_mm(name, outer_pts, height, hole_loops)` | polygon prism centered on Z |
| `cad.BodyPart.extruded_sketch_mm(name, sketch, plane, thickness)` | from plane level 0 |
| `cad.BodyPart.extruded_sketch_centered_mm(name, sketch, plane, thickness)` | centered on plane |
| `cad.BodyPart.rect_plate_mm(name, w, h, thickness, corner_r)` | XY centered |
| `cad.BodyPart.round_plate_mm(name, outer_diam, thickness)` | XY centered |
| `cad.BodyPart.from_node(name, node, density)` | arbitrary `brep.SceneNode`, inertial from tessellation (kernel) |
| `cad.BodyPart.from_node_best_effort(name, node, density)` | same, falls back to bounding box, never fails |
| `cad.BodyPart.imported_step(name, step_text, density)` | imported solid (also `imported_step_sourced`, `imported_step_placed`; queries/edits via `imported_step_*` and `edit_imported_step`) |

Fluent: `.with_name`, `.with_color(geom.Rgb)`, `.with_density(geom.Density)` (rescales mass),
`.at(x_mm, y_mm, z_mm)`, `.rotated(rx_deg, ry_deg, rz_deg)`,
`.place_mm_deg(x, y, z, rx, ry, rz)`, `.transform_by_mm(t)`, `.with_part(PartMeta)`,
`.with_part_group(name)`.

`cad.Component` (immutable fluent builders):

```blood
let comp = cad.Component.new("base_link")
    .with_description("…")
    .with_robot_name("arm")
    .with_param_f64("link_length_mm", 120.0)
    .add_body(cad.BodyPart.box_mm("block", 40.0, 30.0, 20.0)
        .with_part(cad.PartMeta.new("BLOCK-1").with_material("PLA").with_cost_usd(2.0)))
    .add_mate_mm_deg("axis", 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, geom.Vec3.unit_z())
    .attach("child_joint", "axis", child, "origin",
        cad.JointSpec.revolute_deg(-90.0, 90.0, 5.0, 2.0))
```

`Component.new` pre-registers an `"origin"` mate (identity, axis +Z). Methods:
`.with_description`, `.with_robot_name`, `.with_param(key, value)`, `.with_param_f64`,
`.with_part(PartMeta)`, `.add_body`, `.add_bodies`, `.add_mate(MateConnector)`,
`.add_mate_mm_deg(name, x, y, z, rx_deg, ry_deg, rz_deg, axis)`, `.get_mate(name)`,
`.attach(joint_name, parent_mate, child, child_mate, spec)`,
`.attach_internal(…, spec)` (not in BOM),
`.attach_exploded(…, spec, explode)`, `.add_loop_constraint(name, body1, anchor1_mm, body2, anchor2_mm)`,
`.display_name()`, `.total_mass_kg()`, `.body_count()`, `.mass_kg()`, `.center_of_mass_m()`,
`.combined_inertial()`, `.compile()`, `.compile_exploded(scale)`, `.to_robot()`,
`.to_design()`, `.to_exploded_design(scale)`, `.to_design_posed(joint_positions)`,
`.write_step(path)`, `.write_step_exploded(path, scale)`, `.write_step_posed(path, positions)`,
`.to_assembly_step()`, `.write_assembly_step(path)`, `.write_link_step(link, path)`, `.bom()`,
`.inspect_json()`, `.analyze()`, `.summary_text()`,
`.assembly_plan_text()`, `.to_urdf_xml()`, `.add_fastener(Fastener)`, `.add_port(Port)`,
`.add_fit(Fit)`, `.with_stack_chain(names, Option<f64>)`, `.stack_up()`,
`.assembly_checks(PrintBedSpec)`, `.with_print_bed_orient(orient)`,
`.with_supplier_links(links)`, `.printable_parts()`, `.print_settings_line(part_number, process)`,
`.print_list_csv(bed)`, `.sourcing_csv()`, `.fastener_table_csv()`,
`.audit_bodies(joint_positions)`, `.audit_report(filter, joint_positions)`,
`.audit_neighbors(filter, radius_mm, joint_positions)`,
`.profile_holes(joint_positions)`, `.hole_report(filter, min_wall_mm, joint_positions)`,
`.with_actuator(ActuatorSpec)`, `.with_sensor(SensorSpec)`, `.with_pcb(PcbSpec)`,
`.add_wire_run(WireRun)`, `.add_cable_route(CableRoute)`, `.cable_routes()`,
`.add_control_binding(ControlBinding)`, `.control_bindings()`, `.power_budget()`,
`.report_text()`, `.to_ros2_control_yaml()`, `.to_pin_map_csv()`, `.firmware_header()`,
`.control_checks()`, `.harness_checks()`, `.wiring_checks()`, `.build_procedure_text()`,
`.start_here_text(name, bed)`, `.name_key_text(name)`, `.build_manifest(name)`,
`.link_parts_csv()`, `.pcb_placements_csv()`, `.control_params_header(joint_positions)`,
`.lqr_model_python(joint_positions)`, `.lqr_poses(joint_positions)`,
`.control_constants(joint_positions)`, `.to_urdf_bundle(package_name, include_step_parts,
joint_positions)`, `.build_package_files(name, bed, joint_positions)`.
`cad.analyze_robot(component, poses)` returns per-pose `PoseAnalysis` with mass, CoM, inertia,
joint static torques/safety margins, and wheel/foot contact alignment.

Mates: `cad.MateConnector.new(name).at(x,y,z).with_axis(v).with_kind(MateKind.CylindricalBore)
.with_gender(MateGender.Female).with_diameter(20.0).with_depth(8.0).with_fit(sketch.Fit.Press)
.with_hole_pattern(...)`, or `MateConnector.from_mm_deg(name, x, y, z, rx, ry, rz, axis)`.
Mating direction is `placement.apply_dir(axis)`; the default axis is +Z of the mate frame.
`cad.snap_mates(parent, child, offset_mm, angle_deg, flip_axis)` aligns the child's direction
**anti-parallel** to the parent's (shaft into bore) unless `flip_axis = true` (parallel, used
for coaxial stacking and hinges that keep the same axis direction).

`cad.JointSpec`: `.fixed()`, `.merge_rigid()` (fuses child bodies into the parent link, no URDF
joint), `.revolute(limit)`, `.revolute_deg(lower_deg, upper_deg, effort, velocity)`,
`.continuous()`, `.continuous_limit(effort, velocity)`, `.prismatic(limit)`,
`.prismatic_mm(lower_mm, upper_mm, effort, velocity)`; modifiers `.with_offset(offset_mm, angle_deg)`,
`.with_flip_axis()`, `.with_dynamics(JointDynamics)`, `.with_mimic(JointMimic)`,
`.with_reduction(r)` (adds a URDF transmission).
`cad.ExplodeSpec.along_mate(distance_mm, order)` / `.offset_mm(dx, dy, dz, order)`.

`cad.PartMeta.new(part_number)` + `.with_description/.with_material/.with_process/.with_finish/
.with_supplier(name,url)/.with_supplier_url/.with_cost_usd/.with_notes/.with_bom_quantity/
.with_detail(DetailLevel)/.with_print_bed_orient(PrintBedOrient)/.with_single_body_print`.

Assembly metadata: `cad.Fastener.new(name, FastenerKind.Screw)` + `.with_thread/.with_length_mm/
.with_engagement_mm/.with_quantity/.with_torque_nm/.with_references/.with_part/.with_host`;
`cad.Port.new(name, PortKind.Power).with_spec(text)`;
`cad.Fit.new(name, FitClass.Clearance).with_nominal_mm(v).with_range(min, max)`;
`cad.PrintBedSpec.default()` / `.new(w, d, h)` / `.parse("220x220x250")` / `.fits(w, d, h)` /
`.describe()`; `cad.PrintBedOrient.AutoFlatLargestFace` / `KeepAsIs` / `.rotate_deg(rx, ry, rz)`.
`cad.parse_double_list/int_list/string_list(text, count, label)` return `Result` and repeat the
last value; `cad.parse_supplier_links(text)` parses `part | supplier | url | notes | cost` lines and
`cad.merge_supplier_links(defaults, overrides)` overlays them.
Patterns: `cad.pattern_ring_mm(count, diam_mm, phase_deg, cx, cy)`,
`pattern_rect_mm(w, h, cx, cy)`, `pattern_grid_mm(cols, rows, pitch_x, pitch_y, cx, cy)`,
`pattern_line_mm(count, pitch_mm, angle_deg, cx, cy)`; attach with
`Component.attach_pattern(prefix, points, fn(i) { ... }, z_mm, axis, child_mate, spec,
bom_external, explode)`, `.attach_ring(...)`, `.attach_rect(...)`.
Electronics: `ActuatorSpec.new(kind, model).with_voltage_v/...`, `SensorSpec.new(kind, model)`,
`PcbSpec.new(model).with_outline_mm/...`, `PcbPlacement`, `WireRun.new(name).from(c, port).to(c, port)
.with_gauge_awg/.with_length_mm`, `CableRoute.new(name).with_points/.with_jacket_diameter_mm/
.with_wire_names/.from/.to`, `ControlBinding.new(joint).with_actuator/.with_channel/.with_mcu_pins/
.with_direction/.with_gear_ratio/.with_soft_limits/.with_homing_input/.with_limit_input`.
Bridging/primitives: `cad.rgb_to_rgba(c, a)`, `cad.rgba_to_rgb(c)`,
`cad.urdf_to_step_transform(t)` / `cad.step_to_urdf_transform(t)`,
`cad.transform_scene_node_urdf(node, t)`, `cad.urdf_transform_from_mm_deg(...)`,
`cad.centered_cuboid_node/centered_cylinder_node/centered_tube_node/
centered_extruded_profile_node`.

## 4. Gears and gearboxes (`components`)

Gear geometry (pure math, mm):
`involute_inv(a_rad)`, `gear_pitch_radius(module_mm, teeth)`, `gear_root_radius`,
`gear_tip_radius`, `safe_bore_radius(module_mm, teeth)`,
`external_gear_loop(module_mm, teeth, pressure_angle_deg, backlash_mm)`,
`internal_gear_loop(...)`, `spur_gear_profile(module_mm, teeth, pressure_angle_deg, backlash_mm, bore_diam_mm)`,
`ring_gear_profile(module_mm, ring_teeth, pressure_angle_deg, backlash_mm, outer_radius_mm)`,
`cycloidal_disk_loop(lobes, pin_circle_radius_mm, ring_pin_radius_mm, eccentricity_mm, points_per_lobe)`,
`cycloidal_disk_profile(lobes, R, r, e, bore_radius, output_pin_circle_r, output_pin_r, output_pin_count)`.

Six topologies (all builders need `kernel.Solidcore` and are validated by `*_problems`):

| Topology | Params (`new()` defaults) | Ratio | Builder |
| --- | --- | --- | --- |
| Planetary | `PlanetaryParams` m=2, sun 12, planet 20, count 4, L=10 | `1 + (Zs+2Zp)/Zs` | `planetary_gearbox(p)` |
| Stepped | `SteppedParams` m=1.5, sun 12, p1 24, p2 10, count 3 | `1 + (Zs+Zp1+Zp2)Zp1/(Zs Zp2)` | `stepped_gearbox(p)` |
| Wolfrom | `WolfromParams` m=1.5, sun 12, planet 18, diff 3, count 3 | `(Zs+Zr1)(Zr1+diff)/(Zs diff)` | `wolfrom_gearbox(p)` |
| Cycloidal | `CycloidalParams` lobes 11, R=42, pin r=3, e=1.5, disks 2 | `lobes` | `cycloidal_gearbox(p)` |
| Harmonic (cup) | `HarmonicParams` m=1, flex 60, diff 2, L=12, cup 24, wall 1.2 | `flex/diff` | `harmonic_gearbox(p)` |
| Flat harmonic | `FlatHarmonicParams` m=1, flex 60, diff 2, ring L=10, wall 1.2 | `flex/diff` | `flat_harmonic_gearbox(p)` |

Every params type has fluent `.with_*` setters and `…_ratio(p)` / `…_problems(p)` helpers.
Planetary, stepped and Wolfrom accept `.with_num_elbows(n)` and `.with_helix_deg(deg)`
(herringbone zig-zag loft when `n > 0`, straight spur when `n = 0`). Cycloidal, harmonic and
flat-harmonic builders generate their full ring/disk/cam/plate and stub-tooth flexspline,
circular-spline and wave-generator body sets. Printable two-piece snap cartridges for stepped
and Wolfrom stages come from `stepped_snap_cartridge(p)`, `wolfrom_snap_cartridge(p)` and
`snap_cartridge(stage_spec) -> Option[SnapCartridge]` (`bottom_print`, `top_print`, `assembled`,
`exploded` designs).
`StageSpec` wraps any of the six: `.kind()`, `.display_name()`, `.ratio()`, `.efficiency()`,
`.problems()`, `.build()`. `parse_goal_ratio("85:1")`, `recommend_default(goal)`,
`recommend_stages(goal, bases, within)` return `StageRecommendation { spec, stages, ratio,
total_ratio }` with `.label()`.

Motors: `components.motor_presets()` (14 presets: 5 BLDC + A12 + 8 NEMA),
`motor_preset("nema17" | "a12" | "5010_360kv" | …) -> Option<MotorPreset>`, `bldc_presets()`,
`nema_presets()`, `a12_preset()`, `motor_preset_names()`, `bldc_torque_constant(kv)`.

Actuator: `ActuatorSpec.new(stage_spec, motor_preset)` with `.with_stages(1|2)`,
`.with_output_hub(bool)`, `.with_hub_thickness(mm)`, `.with_free_length(mm)`,
`.with_heat_set_inserts(bool)`, `.with_moteus_shroud(bool)`, `.with_motor_enclosure(bool)`,
`.with_tire_mount_flush(bool)`; build with `motorized_gearbox(name, spec)` (needs kernel).

## Blood ownership idioms that matter here

- Fluent builders take `move` receivers (`Component.add_body(move c, move b)`), so write
  `c = c.add_body(b)` or chain directly. A read-only parameter cannot be moved into a result;
  `.clone()` it when you still need it.
- `for x in move xs` consumes an owned `Vec`; use `for i in 0..xs.len()` and `.clone()` the
  element when you need both indexing and ownership.
- Strings: no `+`; use `"a$b"` / `"${expr}"` and `.push(...)`. `str` has no `to_lowercase`;
  use `std.text.ascii_lower_str(s)`.
- No `let mut` (locals are mutable), no `as` casts (`.to_i64()`/`.to_f64()`), no `use`.
