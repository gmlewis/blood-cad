//! C ABI bridge from the blood-cad packages to the SolidCore B-rep kernel.
//!
//! Every body lives in a process-wide registry behind a mutex and is addressed by a `u64`
//! handle. Handles are affine: boolean operations and STEP export sessions consume their input
//! handles; every other operation keeps its handle alive.
//!
//! All lengths are millimeters, angles passed to transforms are degrees, and errors are read
//! back with [`bc_last_error_copy`].

use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Mutex, OnceLock};

use solidcore_ops::blend::{Blend, BlendOptions, Corners};
use solidcore_ops::boolean::{boolean, BooleanOp};
use solidcore_ops::prism::extrude_planar_regions;
use solidcore_ops::sweep::{revolve, Curve as SweepCurve};
use solidcore_ops::{make_box, make_cone, make_cylinder, make_sphere, make_torus};
use solidcore_record::brep::{Curve as RCurve, Surface as RSurface};
use solidcore_record::{BoundaryLoop, InputBoundary, Loop2, Plane, Region2, Seg2, Vec2 as RVec2};
use solidcore_tess::MeshTolerance;

// ---------------------------------------------------------------------------------------------
// Registry

struct StepBodyItem {
    name: String,
    record: solidcore_record::brep::Brep,
    color: Option<([f32; 3], f32)>,
}

struct StepSession {
    bodies: Vec<StepBodyItem>,
}

struct MeshData {
    positions: Vec<f64>,
    indices: Vec<u32>,
}

struct AsmProduct {
    name: String,
    part_number: String,
    bodies: Vec<StepBodyItem>,
    children: Vec<(usize, [[f64; 4]; 4], String)>,
}

struct AsmSession {
    products: Vec<AsmProduct>,
    root: usize,
}

struct PlanarFaceData {
    normal: [f64; 3],
    point: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    area: f64,
    boundary: Vec<[f64; 3]>,
    face_id: i32,
    surface_id: i32,
}

struct SectionRegionData {
    area: f64,
    perimeter: f64,
    centroid: [f64; 3],
    outer: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
}

struct SectionData {
    regions: Vec<SectionRegionData>,
}

struct State {
    bodies: HashMap<u64, solidcore_ops::Body>,
    meshes: HashMap<u64, MeshData>,
    imports: HashMap<u64, Vec<solidcore_ops::Body>>,
    steps: HashMap<u64, StepSession>,
    asms: HashMap<u64, AsmSession>,
    faces: HashMap<u64, Vec<PlanarFaceData>>,
    sections: HashMap<u64, SectionData>,
    next_id: u64,
    last_error: String,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State {
            bodies: HashMap::new(),
            meshes: HashMap::new(),
            imports: HashMap::new(),
            steps: HashMap::new(),
            asms: HashMap::new(),
            faces: HashMap::new(),
            sections: HashMap::new(),
            next_id: 2,
            last_error: String::new(),
        })
    })
}

impl State {
    fn new_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn put_body(&mut self, body: solidcore_ops::Body) -> u64 {
        let id = self.new_id();
        self.bodies.insert(id, body);
        id
    }

    fn take_body(&mut self, h: u64) -> Result<solidcore_ops::Body, String> {
        self.bodies.remove(&h).ok_or_else(|| format!("invalid body handle {h}"))
    }
}

fn fail(state: &mut State, msg: String) -> u64 {
    state.last_error = msg;
    0
}

fn err0(state: &mut State, msg: String) -> i32 {
    state.last_error = msg;
    -1
}

unsafe fn slice<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if ptr.is_null() || len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

unsafe fn str_arg(ptr: *const u8, len: usize) -> String {
    String::from_utf8_lossy(slice(ptr, len)).into_owned()
}

unsafe fn vec3_arg(ptr: *const f64, len: usize) -> Result<[f64; 3], String> {
    let s = slice(ptr, len);
    if s.len() < 3 {
        return Err("expected 3 f64 values".to_string());
    }
    Ok([s[0], s[1], s[2]])
}

fn set_ok(state: &mut State) {
    state.last_error.clear();
}

// ---------------------------------------------------------------------------------------------
// Error reporting

/// Copy the last error message into `out` (up to `cap` bytes); returns the full length.
#[no_mangle]
pub unsafe extern "C" fn bc_last_error_copy(out: *mut u8, cap: usize) -> usize {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let bytes = st.last_error.as_bytes();
    let n = bytes.len().min(cap);
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    }
    bytes.len()
}

// ---------------------------------------------------------------------------------------------
// Body registry

#[no_mangle]
pub extern "C" fn bc_body_free(h: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.bodies.remove(&h).is_some() { 1 } else { 0 }
}

// ---------------------------------------------------------------------------------------------
// Primitives

#[no_mangle]
pub extern "C" fn bc_box(ox: f64, oy: f64, oz: f64, sx: f64, sy: f64, sz: f64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    match make_box([ox, oy, oz], [sx, sy, sz]) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("box: {e}")),
    }
}

#[no_mangle]
pub extern "C" fn bc_cylinder(cx: f64, cy: f64, cz: f64, radius: f64, height: f64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    match make_cylinder([cx, cy, cz], radius, height) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("cylinder: {e}")),
    }
}

#[no_mangle]
pub extern "C" fn bc_cone(
    cx: f64, cy: f64, cz: f64, r_base: f64, r_top: f64, height: f64,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    match make_cone([cx, cy, cz], r_base, r_top, height) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("cone: {e}")),
    }
}

#[no_mangle]
pub extern "C" fn bc_sphere(cx: f64, cy: f64, cz: f64, radius: f64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    match make_sphere([cx, cy, cz], radius) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("sphere: {e}")),
    }
}

#[no_mangle]
pub extern "C" fn bc_torus(cx: f64, cy: f64, cz: f64, major: f64, minor: f64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    match make_torus([cx, cy, cz], major, minor) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("torus: {e}")),
    }
}

/// A cylinder whose base circle center is `p0` and whose axis points to `p1`.
#[no_mangle]
pub extern "C" fn bc_cylinder_between(
    x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, radius: f64,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return fail(&mut st, "cylinder_between: zero length".to_string());
    }
    let body = match make_cylinder([0.0, 0.0, 0.0], radius, len) {
        Ok(b) => b,
        Err(e) => return fail(&mut st, format!("cylinder_between: {e}")),
    };
    // Rotation taking +Z to the direction (column-vector convention, row-major).
    let (ux, uy, uz) = (dx / len, dy / len, dz / len);
    let r = if uz > -1.0 + 1e-12 {
        let a = 1.0 / (1.0 + uz); // Rodrigues for axis (-uy, ux, 0)
        let (ax, ay) = (-uy, ux);
        let c = uz;
        let t = a;
        // R = I + [v]_x + [v]_x^2 / (1+c) with v = (ax, ay, 0)
        [
            [t * ax * ax + c, t * ax * ay - 0.0, ay],
            [t * ax * ay + 0.0, t * ay * ay + c, -ax],
            [-ay, ax, c],
        ]
        .map(|row| [row[0], row[1], row[2]])
    } else {
        // 180 degrees about X.
        [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]
    };
    let m = row_vec_matrix(&r, [x0, y0, z0]);
    if let Err(e) = body.transform(&m) {
        return fail(&mut st, format!("cylinder_between transform: {e}"));
    }
    set_ok(&mut st);
    st.put_body(body)
}

/// Convert a column-vector affine `p' = R p + t` into solidcore's row-vector 4x4 matrix.
fn row_vec_matrix(r: &[[f64; 3]; 3], t: [f64; 3]) -> [[f64; 4]; 4] {
    [
        [r[0][0], r[1][0], r[2][0], 0.0],
        [r[0][1], r[1][1], r[2][1], 0.0],
        [r[0][2], r[1][2], r[2][2], 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

// ---------------------------------------------------------------------------------------------
// Profile extrusion / revolve

fn signed_area_2d(segs: &[Seg2]) -> f64 {
    // Sample each segment and apply the shoelace formula.
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for s in segs {
        match s {
            Seg2::Line { a, b } => {
                pts.push((a.x, a.y));
                let _ = b;
            }
            Seg2::Arc { center, radius, start, sweep } => {
                let n = 8.max((sweep.abs() * 8.0).ceil() as usize);
                for i in 0..n {
                    let ang = start + sweep * (i as f64) / (n as f64);
                    pts.push((center.x + radius * ang.cos(), center.y + radius * ang.sin()));
                }
            }
            Seg2::Cubic { p0, p1, p2, p3 } => {
                for i in 0..8 {
                    let t = (i as f64) / 8.0;
                    let u = 1.0 - t;
                    let x = u * u * u * p0.x + 3.0 * u * u * t * p1.x + 3.0 * u * t * t * p2.x + t * t * t * p3.x;
                    let y = u * u * u * p0.y + 3.0 * u * u * t * p1.y + 3.0 * u * t * t * p2.y + t * t * t * p3.y;
                    pts.push((x, y));
                }
            }
            _ => {}
        }
    }
    let mut area = 0.0;
    let n = pts.len();
    for i in 0..n {
        let (x0, y0) = pts[i];
        let (x1, y1) = pts[(i + 1) % n];
        area += x0 * y1 - x1 * y0;
    }
    area * 0.5
}

fn reverse_seg(s: &Seg2) -> Seg2 {
    match *s {
        Seg2::Line { a, b } => Seg2::Line { a: b, b: a },
        Seg2::Arc { center, radius, start, sweep } => Seg2::Arc {
            center,
            radius,
            start: start + sweep,
            sweep: -sweep,
        },
        Seg2::Cubic { p0, p1, p2, p3 } => Seg2::Cubic { p0: p3, p1: p2, p2: p1, p3: p0 },
        other => other,
    }
}

fn reverse_loop(segs: &mut Vec<Seg2>) {
    *segs = segs.iter().rev().map(reverse_seg).collect();
}

/// Decode encoded profile loops into `Region2` values.
///
/// Segment encoding: `types[i]` 0 = line (`data`: x0,y0,x1,y1), 1 = arc (`data`: cx,cy,r,start,sweep),
/// 2 = cubic Bezier (`data`: p0.x,p0.y,p1.x,p1.y,p2.x,p2.y,p3.x,p3.y).
/// Loop `l` spans segments `starts[l] .. starts[l] + counts[l]`; `roles[l]` 0 starts a region
/// with this loop as its outer boundary, 1 adds it as a hole to the current region.
unsafe fn decode_regions(
    types: *const u8, types_len: usize,
    data: *const f64, data_len: usize,
    roles: *const u8, roles_len: usize,
    starts: *const u32, starts_len: usize,
    counts: *const u32, counts_len: usize,
) -> Result<Vec<Region2>, String> {
    let types = slice(types, types_len);
    let data = slice(data, data_len);
    let roles = slice(roles, roles_len);
    let starts = slice(starts, starts_len);
    let counts = slice(counts, counts_len);
    let nloops = starts.len();
    if counts.len() != nloops || roles.len() != nloops {
        return Err("profile loop arrays must have equal lengths".to_string());
    }
    let mut regions: Vec<Region2> = Vec::new();
    let mut cursor = 0usize;
    for l in 0..nloops {
        let start = starts[l] as usize;
        let count = counts[l] as usize;
        let mut segs: Vec<Seg2> = Vec::with_capacity(count);
        for i in start..start + count {
            let ty = *types.get(i).ok_or("profile segment index out of range")?;
            let seg = if ty == 0 {
                if cursor + 4 > data.len() {
                    return Err("profile line data out of range".to_string());
                }
                let a = RVec2::new(data[cursor], data[cursor + 1]);
                let b = RVec2::new(data[cursor + 2], data[cursor + 3]);
                cursor += 4;
                Seg2::Line { a, b }
            } else if ty == 1 {
                if cursor + 5 > data.len() {
                    return Err("profile arc data out of range".to_string());
                }
                let center = RVec2::new(data[cursor], data[cursor + 1]);
                let radius = data[cursor + 2];
                let start = data[cursor + 3];
                let sweep = data[cursor + 4];
                cursor += 5;
                Seg2::Arc { center, radius, start, sweep }
            } else if ty == 2 {
                if cursor + 8 > data.len() {
                    return Err("profile cubic data out of range".to_string());
                }
                let p0 = RVec2::new(data[cursor], data[cursor + 1]);
                let p1 = RVec2::new(data[cursor + 2], data[cursor + 3]);
                let p2 = RVec2::new(data[cursor + 4], data[cursor + 5]);
                let p3 = RVec2::new(data[cursor + 6], data[cursor + 7]);
                cursor += 8;
                Seg2::Cubic { p0, p1, p2, p3 }
            } else {
                return Err(format!("unknown profile segment type {ty}"));
            };
            segs.push(seg);
        }
        let role = *roles.get(l).ok_or("profile role out of range")?;
        let area = signed_area_2d(&segs);
        if role == 0 {
            if area < 0.0 {
                reverse_loop(&mut segs);
            }
            regions.push(Region2 { outer: Loop2 { segs }, holes: Vec::new() });
        } else {
            if area > 0.0 {
                reverse_loop(&mut segs);
            }
            match regions.last_mut() {
                Some(region) => region.holes.push(Loop2 { segs }),
                None => return Err("profile hole before outer loop".to_string()),
            }
        }
    }
    if regions.is_empty() {
        return Err("profile has no loops".to_string());
    }
    Ok(regions)
}

/// Extrude encoded profile loops on a plane between levels `lo` and `hi` along the plane normal.
#[no_mangle]
pub unsafe extern "C" fn bc_extrude(
    types: *const u8, types_len: usize,
    data: *const f64, data_len: usize,
    roles: *const u8, roles_len: usize,
    starts: *const u32, starts_len: usize,
    counts: *const u32, counts_len: usize,
    origin: *const f64, origin_len: usize,
    x_axis: *const f64, x_axis_len: usize,
    y_axis: *const f64, y_axis_len: usize,
    lo: f64,
    hi: f64,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let regions = match decode_regions(types, types_len, data, data_len, roles, roles_len, starts, starts_len, counts, counts_len) {
        Ok(r) => r,
        Err(e) => return fail(&mut st, e),
    };
    let origin = match vec3_arg(origin, origin_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let x = match vec3_arg(x_axis, x_axis_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let y = match vec3_arg(y_axis, y_axis_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let plane = Plane {
        origin: solidcore_record::Vec3::new(origin[0], origin[1], origin[2]),
        x: solidcore_record::Vec3::new(x[0], x[1], x[2]),
        y: solidcore_record::Vec3::new(y[0], y[1], y[2]),
    };
    match extrude_planar_regions(&plane, &regions, lo, hi) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("extrude: {e}")),
    }
}

/// Revolve encoded profile loops (in the given plane's coordinates) about any 3D axis.
#[no_mangle]
pub unsafe extern "C" fn bc_revolve(
    types: *const u8, types_len: usize,
    data: *const f64, data_len: usize,
    roles: *const u8, roles_len: usize,
    starts: *const u32, starts_len: usize,
    counts: *const u32, counts_len: usize,
    origin: *const f64, origin_len: usize,
    x_axis: *const f64, x_axis_len: usize,
    y_axis: *const f64, y_axis_len: usize,
    axis_pt: *const f64, axis_pt_len: usize,
    axis_dir: *const f64, axis_dir_len: usize,
    angle_deg: f64,
    cap: u32,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let regions = match decode_regions(types, types_len, data, data_len, roles, roles_len, starts, starts_len, counts, counts_len) {
        Ok(r) => r,
        Err(e) => return fail(&mut st, e),
    };
    let origin = match vec3_arg(origin, origin_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let x = match vec3_arg(x_axis, x_axis_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let y = match vec3_arg(y_axis, y_axis_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let axis_pt = match vec3_arg(axis_pt, axis_pt_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let axis_dir = match vec3_arg(axis_dir, axis_dir_len) {
        Ok(v) => v,
        Err(e) => return fail(&mut st, e),
    };
    let plane = Plane {
        origin: solidcore_record::Vec3::new(origin[0], origin[1], origin[2]),
        x: solidcore_record::Vec3::new(x[0], x[1], x[2]),
        y: solidcore_record::Vec3::new(y[0], y[1], y[2]),
    };
    let angle_rad = angle_deg * PI / 180.0;
    let mut result: Option<solidcore_ops::Body> = None;
    for region in &regions {
        let mut curves: Vec<SweepCurve> = Vec::new();
        for seg in &region.outer.segs {
            match SweepCurve::from_seg2(seg, &plane) {
                Some(c) => curves.push(c),
                None => return fail(&mut st, "revolve: invalid profile segment".to_string()),
            }
        }
        let mut body = match revolve(&curves, axis_pt, axis_dir, angle_rad, cap != 0) {
            Ok(b) => b,
            Err(e) => return fail(&mut st, format!("revolve: {e}")),
        };
        for hole in &region.holes {
            let mut hcurves: Vec<SweepCurve> = Vec::new();
            for seg in &hole.segs {
                match SweepCurve::from_seg2(seg, &plane) {
                    Some(c) => hcurves.push(c),
                    None => return fail(&mut st, "revolve: invalid hole segment".to_string()),
                }
            }
            let hbody = match revolve(&hcurves, axis_pt, axis_dir, angle_rad, cap != 0) {
                Ok(b) => b,
                Err(e) => return fail(&mut st, format!("revolve hole: {e}")),
            };
            body = match boolean(body, hbody, BooleanOp::Subtract) {
                Ok(Some(b)) => b,
                Ok(None) => return fail(&mut st, "revolve: hole subtraction produced an empty body".to_string()),
                Err(e) => return fail(&mut st, format!("revolve hole: {e}")),
            };
        }
        result = match result {
            None => Some(body),
            Some(prev) => match boolean(prev, body, BooleanOp::Union) {
                Ok(Some(b)) => Some(b),
                Ok(None) => return fail(&mut st, "revolve: union produced an empty body".to_string()),
                Err(e) => return fail(&mut st, format!("revolve union: {e}")),
            },
        };
    }
    match result {
        Some(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        None => fail(&mut st, "revolve: profile has no loops".to_string()),
    }
}

// ---------------------------------------------------------------------------------------------
// Booleans and transforms

/// Combine two bodies: `op` 0 = union, 1 = subtract (a - b), 2 = intersect. Consumes both handles.
#[no_mangle]
pub extern "C" fn bc_boolean(a: u64, b: u64, op: u32) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let a = match st.take_body(a) {
        Ok(x) => x,
        Err(e) => return fail(&mut st, e),
    };
    let b = match st.take_body(b) {
        Ok(x) => x,
        Err(e) => return fail(&mut st, e),
    };
    let bop = match op {
        0 => BooleanOp::Union,
        1 => BooleanOp::Subtract,
        2 => BooleanOp::Intersect,
        _ => return fail(&mut st, format!("unknown boolean op {op}")),
    };
    match boolean(a, b, bop) {
        Ok(Some(body)) => {
            set_ok(&mut st);
            st.put_body(body)
        }
        Ok(None) => fail(&mut st, "boolean produced an empty body".to_string()),
        Err(e) => fail(&mut st, format!("boolean: {e}")),
    }
}

/// Apply `p' = R p + t` to a body in place. `r` has 9 row-major values.
#[no_mangle]
pub unsafe extern "C" fn bc_transform(
    h: u64,
    r: *const f64, r_len: usize,
    t: *const f64, t_len: usize,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let r = slice(r, r_len);
    let t = slice(t, t_len);
    if r.len() < 9 || t.len() < 3 {
        return err0(&mut st, "transform expects 9 rotation + 3 translation values".to_string());
    }
    let m = row_vec_matrix(
        &[[r[0], r[1], r[2]], [r[3], r[4], r[5]], [r[6], r[7], r[8]]],
        [t[0], t[1], t[2]],
    );
    match st.bodies.get(&h) {
        Some(body) => match body.transform(&m) {
            Ok(()) => {
                set_ok(&mut st);
                1
            }
            Err(e) => err0(&mut st, format!("transform: {e}")),
        },
        None => err0(&mut st, format!("invalid body handle {h}")),
    }
}

// ---------------------------------------------------------------------------------------------
// Queries: bounds, mass properties, tessellation

/// Write `[xmin, ymin, zmin, xmax, ymax, zmax]` into `out`.
#[no_mangle]
pub unsafe extern "C" fn bc_bounds(h: u64, out: *mut f64, out_len: usize) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if slice(out, out_len).len() < 6 {
        return err0(&mut st, "bounds expects 6 output values".to_string());
    }
    let result = match st.bodies.get(&h) {
        Some(body) => body.bounds(),
        None => return err0(&mut st, format!("invalid body handle {h}")),
    };
    match result {
        Ok((lo, hi)) => {
            let o = slice_mut(out, out_len);
            o[0] = lo[0];
            o[1] = lo[1];
            o[2] = lo[2];
            o[3] = hi[0];
            o[4] = hi[1];
            o[5] = hi[2];
            set_ok(&mut st);
            1
        }
        Err(e) => err0(&mut st, format!("bounds: {e}")),
    }
}

unsafe fn slice_mut<'a, T>(ptr: *mut T, len: usize) -> &'a mut [T] {
    if ptr.is_null() || len == 0 {
        &mut []
    } else {
        std::slice::from_raw_parts_mut(ptr, len)
    }
}

/// Write mass properties at unit density into 14 values:
/// `[volume, area, cx, cy, cz, t00..t22]` where `t` is the 3x3 centroidal inertia tensor
/// (row major, off-diagonals = `-products`).
#[no_mangle]
pub unsafe extern "C" fn bc_mass(h: u64, out: *mut f64, out_len: usize) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if slice_mut(out, out_len).len() < 14 {
        return err0(&mut st, "mass expects 14 output values".to_string());
    }
    let mp = match st.bodies.get(&h) {
        Some(body) => body.mass_properties(1.0e-7),
        None => return err0(&mut st, format!("invalid body handle {h}")),
    };
    match mp {
        Ok(m) => {
            let o = slice_mut(out, out_len);
            let c = m.centroid;
            let vol = m.volume;
            let mass = vol;
            // Moments about origin (axial), then shift to the centroid.
            let ixx_o = m.moments[0];
            let iyy_o = m.moments[1];
            let izz_o = m.moments[2];
            // products are [Iyz, Izx, Ixy] = ∫yz, ∫zx, ∫xy.
            let ixy_o = m.products[2];
            let ixz_o = m.products[1];
            let iyz_o = m.products[0];
            let ixx_c = ixx_o - mass * (c[1] * c[1] + c[2] * c[2]);
            let iyy_c = iyy_o - mass * (c[0] * c[0] + c[2] * c[2]);
            let izz_c = izz_o - mass * (c[0] * c[0] + c[1] * c[1]);
            let ixy_c = ixy_o - mass * c[0] * c[1];
            let ixz_c = ixz_o - mass * c[0] * c[2];
            let iyz_c = iyz_o - mass * c[1] * c[2];
            o[0] = vol;
            o[1] = m.area;
            o[2] = c[0];
            o[3] = c[1];
            o[4] = c[2];
            o[5] = ixx_c;
            o[6] = -ixy_c;
            o[7] = -ixz_c;
            o[8] = -ixy_c;
            o[9] = iyy_c;
            o[10] = -iyz_c;
            o[11] = -ixz_c;
            o[12] = -iyz_c;
            o[13] = izz_c;
            set_ok(&mut st);
            1
        }
        Err(e) => err0(&mut st, format!("mass: {e}")),
    }
}

/// Tessellate a body; `chord` <= 0 selects the export default for the body size.
#[no_mangle]
pub extern "C" fn bc_tessellate(h: u64, chord: f64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let body = match st.bodies.get(&h) {
        Some(b) => b,
        None => return fail(&mut st, format!("invalid body handle {h}")),
    };
    let bounds = match body.bounds() {
        Ok(b) => b,
        Err(e) => return fail(&mut st, format!("tessellate bounds: {e}")),
    };
    let (lo, hi) = bounds;
    let dx = hi[0] - lo[0];
    let dy = hi[1] - lo[1];
    let dz = hi[2] - lo[2];
    let size = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0e-3);
    let (record, _order) = match body.to_record() {
        Ok(r) => r,
        Err(e) => return fail(&mut st, format!("tessellate record: {e}")),
    };
    let tol = if chord > 0.0 && chord.is_finite() {
        MeshTolerance::chord(chord)
    } else {
        MeshTolerance::export_of(size)
    };
    let (plan, _stats) = match solidcore_tess::plan(&record, &tol, size) {
        Ok(p) => p,
        Err(e) => return fail(&mut st, format!("tessellate plan: {e}")),
    };
    let (mesh, refused) = plan.evaluate();
    if let Some(first) = refused.first() {
        return fail(
            &mut st,
            format!(
                "tessellate: {} face(s) refused (face {}: {})",
                refused.len(),
                first.face,
                first.reason
            ),
        );
    }
    let mut positions = Vec::with_capacity(mesh.positions.len() * 3);
    for p in &mesh.positions {
        positions.push(p.x);
        positions.push(p.y);
        positions.push(p.z);
    }
    let mut indices = Vec::with_capacity(mesh.triangles.len() * 3);
    for t in &mesh.triangles {
        indices.push(t[0]);
        indices.push(t[1]);
        indices.push(t[2]);
    }
    let id = st.new_id();
    st.meshes.insert(id, MeshData { positions, indices });
    set_ok(&mut st);
    id
}

#[no_mangle]
pub extern "C" fn bc_mesh_vertex_count(m: u64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    st.meshes.get(&m).map_or(0, |d| (d.positions.len() / 3) as u32)
}

#[no_mangle]
pub extern "C" fn bc_mesh_triangle_count(m: u64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    st.meshes.get(&m).map_or(0, |d| (d.indices.len() / 3) as u32)
}

/// Copy `3 * vertex_count` floats into `out`; returns vertices copied.
#[no_mangle]
pub unsafe extern "C" fn bc_mesh_copy_positions(m: u64, out: *mut f64, out_len: usize) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let Some(d) = st.meshes.get(&m) else { return 0 };
    let n = d.positions.len().min(out_len);
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(d.positions.as_ptr(), out, n);
    }
    (n / 3) as u32
}

/// Copy `3 * triangle_count` indices into `out`; returns triangles copied.
#[no_mangle]
pub unsafe extern "C" fn bc_mesh_copy_indices(m: u64, out: *mut u32, out_len: usize) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let Some(d) = st.meshes.get(&m) else { return 0 };
    let n = d.indices.len().min(out_len);
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(d.indices.as_ptr(), out, n);
    }
    (n / 3) as u32
}

#[no_mangle]
pub extern "C" fn bc_mesh_free(m: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.meshes.remove(&m).is_some() { 1 } else { 0 }
}

// ---------------------------------------------------------------------------------------------
// Edge and face selection

struct Selector {
    kind: u32,
    axis: [f64; 3],
    point: [f64; 3],
    tol: f64,
}

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l <= 1e-15 { v } else { [v[0] / l, v[1] / l, v[2] / l] }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn on_plane(p: [f64; 3], n: [f64; 3], origin: [f64; 3], tol: f64) -> bool {
    dot3(sub3(p, origin), n).abs() <= tol
}

fn select_edges(record: &solidcore_record::brep::Brep, sel: &Selector) -> Vec<usize> {
    let n = normalize3(sel.axis);
    let mut out = Vec::new();
    for (i, edge) in record.edges.iter().enumerate() {
        let keep = match sel.kind {
            0 => true,
            1 => {
                // Edges lying on the plane through sel.point with normal sel.axis.
                let p0 = record.vertices.get(edge.vertices[0] as usize).map(|v| v.point);
                let p1 = record.vertices.get(edge.vertices[1] as usize).map(|v| v.point);
                match edge.curve {
                    RCurve::Line { start, end } => {
                        on_plane(start, n, sel.point, sel.tol) && on_plane(end, n, sel.point, sel.tol)
                    }
                    RCurve::Circle { ref frame, .. } | RCurve::Ellipse { ref frame, .. } => {
                        let z = normalize3(cross3(frame.x_axis, frame.y_axis));
                        dot3(z, n).abs() >= 1.0 - 1.0e-5 && on_plane(frame.origin, n, sel.point, sel.tol)
                    }
                    _ => match (p0, p1) {
                        (Some(a), Some(b)) => on_plane(a, n, sel.point, sel.tol) && on_plane(b, n, sel.point, sel.tol),
                        _ => false,
                    },
                }
            }
            2 => {
                // Straight edges parallel to sel.axis.
                match edge.curve {
                    RCurve::Line { start, end } => {
                        let d = normalize3(sub3(end, start));
                        cross3(d, n).iter().all(|c| c.abs() <= 1.0e-4)
                    }
                    _ => false,
                }
            }
            3 => {
                // Edges with an endpoint or midpoint within tol of sel.point.
                let p0 = record.vertices.get(edge.vertices[0] as usize).map(|v| v.point);
                let p1 = record.vertices.get(edge.vertices[1] as usize).map(|v| v.point);
                match (p0, p1) {
                    (Some(a), Some(b)) => {
                        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
                        dist3(a, sel.point) <= sel.tol || dist3(b, sel.point) <= sel.tol || dist3(mid, sel.point) <= sel.tol
                    }
                    _ => false,
                }
            }
            4 => {
                // Edges whose both endpoints lie inside the box [point - axis, point + axis].
                let p0 = record.vertices.get(edge.vertices[0] as usize).map(|v| v.point);
                let p1 = record.vertices.get(edge.vertices[1] as usize).map(|v| v.point);
                let inside = |p: [f64; 3]| {
                    (p[0] - sel.point[0]).abs() <= sel.axis[0].abs() + sel.tol
                        && (p[1] - sel.point[1]).abs() <= sel.axis[1].abs() + sel.tol
                        && (p[2] - sel.point[2]).abs() <= sel.axis[2].abs() + sel.tol
                };
                match (p0, p1) {
                    (Some(a), Some(b)) => inside(a) && inside(b),
                    _ => false,
                }
            }
            5 => {
                // Edges at radius sel.axis[0] about the Z axis; when sel.axis[1] is
                // non-zero, the edge must also lie on the plane z = sel.point[2].
                let target_r = sel.axis[0];
                let z_flag = sel.axis[1] != 0.0;
                let z_want = sel.point[2];
                let r_tol = sel.tol.max(1.0e-4);
                let at_radius = |p: [f64; 3]| {
                    let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
                    (r - target_r).abs() <= r_tol && (!z_flag || (p[2] - z_want).abs() <= r_tol)
                };
                match edge.curve {
                    RCurve::Circle { ref frame, radius } => {
                        let axis = normalize3(cross3(frame.x_axis, frame.y_axis));
                        let centered = (frame.origin[0] * frame.origin[0]
                            + frame.origin[1] * frame.origin[1])
                            .sqrt() <= r_tol;
                        axis[2].abs() >= 1.0 - 1.0e-5
                            && centered
                            && (radius - target_r).abs() <= r_tol
                            && (!z_flag || (frame.origin[2] - z_want).abs() <= r_tol)
                    }
                    _ => {
                        let p0 = record.vertices.get(edge.vertices[0] as usize).map(|v| v.point);
                        let p1 = record.vertices.get(edge.vertices[1] as usize).map(|v| v.point);
                        match (p0, p1) {
                            (Some(a), Some(b)) => at_radius(a) && at_radius(b),
                            _ => false,
                        }
                    }
                }
            }
            _ => false,
        };
        if keep {
            out.push(i);
        }
    }
    out
}

/// Round (`kind` 1) or chamfer (`kind` 0) the selected edges by `size`.
/// Selector kinds: 0 all, 1 on plane (axis=normal, point=on plane, tol), 2 parallel to axis,
/// 3 near point (point, tol), 4 inside box (point=center, axis=half extents, tol),
/// 5 circular/line edges at Z-axis radius axis[0] (axis[1] non-zero also filters to the
/// plane z = point[2], tol).
#[no_mangle]
pub unsafe extern "C" fn bc_blend_edges(
    h: u64,
    kind: u32,
    size: f64,
    selector: u32,
    ax: f64, ay: f64, az: f64,
    px: f64, py: f64, pz: f64,
    tol: f64,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let sel = Selector { kind: selector, axis: [ax, ay, az], point: [px, py, pz], tol: tol.max(1.0e-6) };
    let body = match st.bodies.get(&h) {
        Some(b) => b,
        None => return err0(&mut st, format!("invalid body handle {h}")),
    };
    let (record, order) = match body.to_record() {
        Ok(r) => r,
        Err(e) => return err0(&mut st, format!("blend record: {e}")),
    };
    let edges = select_edges(&record, &sel);
    if edges.is_empty() {
        return err0(&mut st, "blend: no edges matched the selector".to_string());
    }
    let blend_kind = if kind == 0 { Blend::Chamfer } else { Blend::Round };
    let sizes: Vec<f64> = vec![size; edges.len()];
    match solidcore_ops::blend::blend_ordered(
        body,
        &order,
        blend_kind,
        &edges,
        &sizes,
        &[],
        Corners::Filled,
        BlendOptions::default(),
    ) {
        Ok(_) => {
            set_ok(&mut st);
            1
        }
        Err(e) => err0(&mut st, format!("blend: {e}")),
    }
}

/// Hollow a body to `thickness`, opening the selected faces.
/// Selector kinds: 0 none (closed hollow), 1 faces on plane (axis=normal, point, tol),
/// 3 face nearest point within tol, 4 face center inside box.
#[no_mangle]
pub unsafe extern "C" fn bc_shell(
    h: u64,
    thickness: f64,
    selector: u32,
    ax: f64, ay: f64, az: f64,
    px: f64, py: f64, pz: f64,
    tol: f64,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let body = match st.bodies.get(&h) {
        Some(b) => b,
        None => return err0(&mut st, format!("invalid body handle {h}")),
    };
    let (record, order) = match body.to_record() {
        Ok(r) => r,
        Err(e) => return err0(&mut st, format!("shell record: {e}")),
    };
    let n = normalize3([ax, ay, az]);
    let pt = [px, py, pz];
    let tol = tol.max(1.0e-6);
    let mut open: Vec<usize> = Vec::new();
    if selector != 0 {
        for (i, face) in record.faces.iter().enumerate() {
            let mut hit = false;
            let mut planar: Option<([f64; 3], [f64; 3])> = None;
            match &face.surface {
                RSurface::Plane { origin, u_axis, v_axis } => {
                    let fnorm = normalize3(cross3(*u_axis, *v_axis));
                    planar = Some((fnorm, *origin));
                    if selector == 1 {
                        hit = dot3(fnorm, n).abs() >= 1.0 - 1.0e-4 && on_plane(*origin, n, pt, tol);
                    }
                }
                RSurface::PlaneThrough { origin, u_point, v_point } => {
                    let fnorm = normalize3(cross3(sub3(*u_point, *origin), sub3(*v_point, *origin)));
                    planar = Some((fnorm, *origin));
                    if selector == 1 {
                        hit = dot3(fnorm, n).abs() >= 1.0 - 1.0e-4 && on_plane(*origin, n, pt, tol);
                    }
                }
                _ => {}
            }
            if selector == 3 || selector == 4 {
                let mut any = false;
                let mut lo = [f64::MAX; 3];
                let mut hi = [f64::MIN; 3];
                for lp in &face.loops {
                    if let solidcore_record::brep::Loop::Edges { edges } = lp {
                        for u in edges {
                            if let Some(edge) = record.edges.get(u.edge as usize) {
                                for vi in edge.vertices {
                                    if let Some(v) = record.vertices.get(vi as usize) {
                                        any = true;
                                        for k in 0..3 {
                                            lo[k] = lo[k].min(v.point[k]);
                                            hi[k] = hi[k].max(v.point[k]);
                                        }
                                        if selector == 3 && dist3(v.point, pt) <= tol {
                                            hit = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if selector == 3 && !hit && any {
                    if let Some((fnorm, origin)) = planar {
                        if dot3(sub3(pt, origin), fnorm).abs() <= tol {
                            hit = (0..3).all(|k| pt[k] >= lo[k] - tol && pt[k] <= hi[k] + tol);
                        }
                    }
                }
                if selector == 4 && !hit && any {
                    let half = [ax.abs(), ay.abs(), az.abs()];
                    let overlap = (0..3)
                        .all(|k| lo[k] <= pt[k] + half[k] + tol && hi[k] >= pt[k] - half[k] - tol);
                    if overlap {
                        match planar {
                            Some((fnorm, origin)) => {
                                hit = dot3(sub3(pt, origin), fnorm).abs() <= tol;
                            }
                            None => {
                                hit = (0..3).all(|k| {
                                    pt[k] >= lo[k] - tol && pt[k] <= hi[k] + tol
                                });
                            }
                        }
                    }
                }
            }
            if hit {
                open.push(i);
            }
        }
        if open.is_empty() {
            return err0(&mut st, "shell: no faces matched the selector".to_string());
        }
    }
    match solidcore_ops::offset::shell(body, &order, &open, thickness) {
        Ok(()) => {
            set_ok(&mut st);
            1
        }
        Err(e) => err0(&mut st, format!("shell: {e}")),
    }
}

// ---------------------------------------------------------------------------------------------
// STEP export

#[no_mangle]
pub extern "C" fn bc_step_session_new() -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let id = st.new_id();
    st.steps.insert(id, StepSession { bodies: Vec::new() });
    set_ok(&mut st);
    id
}

/// Add a body (consuming its handle) to a STEP session with a name and optional colour.
#[no_mangle]
pub unsafe extern "C" fn bc_step_add(
    sess: u64,
    h: u64,
    name: *const u8, name_len: usize,
    r: f32, g: f32, b: f32, opacity: f32,
    has_color: u32,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if !st.steps.contains_key(&sess) {
        return err0(&mut st, format!("invalid STEP session {sess}"));
    }
    let body = match st.take_body(h) {
        Ok(b) => b,
        Err(e) => return err0(&mut st, e),
    };
    let (record, _order) = match body.to_record() {
        Ok(r) => r,
        Err(e) => return err0(&mut st, format!("step record: {e}")),
    };
    let name = {
        let s = str_arg(name, name_len);
        if s.is_empty() { "Body".to_string() } else { s }
    };
    let color = if has_color != 0 { Some(([r, g, b], opacity)) } else { None };
    if let Some(session) = st.steps.get_mut(&sess) {
        session.bodies.push(StepBodyItem { name, record, color });
    }
    set_ok(&mut st);
    1
}

/// Write the STEP session to `path`; returns bytes written or -1 on error.
#[no_mangle]
pub unsafe extern "C" fn bc_step_write(
    sess: u64,
    path: *const u8, path_len: usize,
    file_name: *const u8, file_name_len: usize,
    part_number: *const u8, part_number_len: usize,
    description: *const u8, description_len: usize,
    time_stamp: *const u8, time_stamp_len: usize,
) -> i64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = st.steps.get(&sess) else {
        return err0(&mut st, format!("invalid STEP session {sess}")) as i64;
    };
    if session.bodies.is_empty() {
        return err0(&mut st, "STEP session has no bodies".to_string()) as i64;
    }
    let mut header = solidcore_step::write::product::Header::default();
    header.file_name = str_arg(file_name, file_name_len);
    header.part_number = str_arg(part_number, part_number_len);
    let description = str_arg(description, description_len);
    header.description = if description.is_empty() { "blood-cad model".to_string() } else { description };
    header.time_stamp = str_arg(time_stamp, time_stamp_len);
    header.originating_system = "blood-cad".to_string();
    header.preprocessor_version = "blood-cad".to_string();

    let export_bodies: Vec<solidcore_step::write::product::ExportBody> = session
        .bodies
        .iter()
        .map(|item| solidcore_step::write::product::ExportBody {
            name: item.name.clone(),
            record: &item.record,
            color: item.color.map(|(rgb, opacity)| solidcore_step::write::product::Colour {
                rgb,
                opacity,
                name: String::new(),
            }),
            faces: Vec::new(),
            layer: String::new(),
            material: None,
        })
        .collect();
    let text = match solidcore_step::write::product::bodies(export_bodies, &header) {
        Ok(t) => t,
        Err(e) => return err0(&mut st, format!("step write: {e}")) as i64,
    };
    let path = str_arg(path, path_len);
    match std::fs::write(&path, text.as_bytes()) {
        Ok(()) => {
            set_ok(&mut st);
            text.len() as i64
        }
        Err(e) => err0(&mut st, format!("write {path}: {e}")) as i64,
    }
}

fn render_step(st: &State, sess: u64, file_name: &str, description: &str, time_stamp: &str) -> Result<String, String> {
    let session = st.steps.get(&sess).ok_or_else(|| format!("invalid STEP session {sess}"))?;
    if session.bodies.is_empty() {
        return Err("STEP session has no bodies".to_string());
    }
    let mut header = solidcore_step::write::product::Header::default();
    header.file_name = if file_name.is_empty() { "model.step".to_string() } else { file_name.to_string() };
    header.description = if description.is_empty() { "blood-cad model".to_string() } else { description.to_string() };
    header.time_stamp = time_stamp.to_string();
    header.originating_system = "blood-cad".to_string();
    header.preprocessor_version = "blood-cad".to_string();
    let export_bodies: Vec<solidcore_step::write::product::ExportBody> = session
        .bodies
        .iter()
        .map(|item| solidcore_step::write::product::ExportBody {
            name: item.name.clone(),
            record: &item.record,
            color: item.color.map(|(rgb, opacity)| solidcore_step::write::product::Colour {
                rgb,
                opacity,
                name: String::new(),
            }),
            faces: Vec::new(),
            layer: String::new(),
            material: None,
        })
        .collect();
    solidcore_step::write::product::bodies(export_bodies, &header)
        .map_err(|e| format!("step write: {e}"))
}

/// Copy the STEP text of a session into `out`. With `out_len == 0` returns the required byte
/// length; otherwise copies `min(out_len, required)` bytes and returns the full length.
#[no_mangle]
pub unsafe extern "C" fn bc_step_render(
    sess: u64,
    out: *mut u8, out_len: usize,
    file_name: *const u8, file_name_len: usize,
    description: *const u8, description_len: usize,
    time_stamp: *const u8, time_stamp_len: usize,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let text = match render_step(&st, sess, &str_arg(file_name, file_name_len), &str_arg(description, description_len), &str_arg(time_stamp, time_stamp_len)) {
        Ok(t) => t,
        Err(e) => {
            st.last_error = e;
            return 0;
        }
    };
    let bytes = text.as_bytes();
    let n = bytes.len().min(out_len);
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    }
    set_ok(&mut st);
    bytes.len() as u64
}

#[no_mangle]
pub extern "C" fn bc_step_session_free(sess: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.steps.remove(&sess).is_some() { 1 } else { 0 }
}

// ---------------------------------------------------------------------------------------------
// STEP import

/// Parse STEP text and build kernel bodies from every solid it contains.
#[no_mangle]
pub unsafe extern "C" fn bc_step_import(data: *const u8, data_len: usize) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let text = String::from_utf8_lossy(slice(data, data_len)).into_owned();
    let exchange = match solidcore_step::p21::parse(&text) {
        Ok(e) => e,
        Err(e) => return fail(&mut st, format!("STEP parse: {e}")),
    };
    let solids = solidcore_step::topology::read_solids(&exchange);
    if solids.solids.is_empty() {
        let reason = solids
            .failures
            .first()
            .map(|f| f.message.clone())
            .unwrap_or_else(|| "no solid found".to_string());
        return fail(&mut st, format!("STEP import: {reason}"));
    }
    let mut bodies = Vec::new();
    for solid in &solids.solids {
        match solidcore_ops::Body::from_record(&solid.brep, false) {
            Ok((body, _order)) => bodies.push(body),
            Err(e) => return fail(&mut st, format!("STEP convert: {e}")),
        }
    }
    let id = st.new_id();
    st.imports.insert(id, bodies);
    set_ok(&mut st);
    id
}

#[no_mangle]
pub extern "C" fn bc_import_count(imp: u64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    st.imports.get(&imp).map_or(0, |v| v.len() as u32)
}

/// Move imported body `index` into the body registry and return its handle.
#[no_mangle]
pub extern "C" fn bc_import_take(imp: u64, index: u32) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let Some(list) = st.imports.get_mut(&imp) else {
        return fail(&mut st, format!("invalid import handle {imp}"));
    };
    if (index as usize) >= list.len() {
        return fail(&mut st, format!("import index {index} out of range"));
    }
    let body = list.remove(index as usize);
    set_ok(&mut st);
    st.put_body(body)
}

#[no_mangle]
pub extern "C" fn bc_import_free(imp: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.imports.remove(&imp).is_some() { 1 } else { 0 }
}

// Keep the unused import warning-free when the boundary helper is compiled out.
#[allow(dead_code)]
fn _unused(_: BoundaryLoop, _: InputBoundary) {}

// ---------------------------------------------------------------------------------------------
// Loft through rotated / translated planar sections (herringbone and helical gears)

/// Loft through `n` closed 2D loops lying in planes `z = z[k]` (XY orientation).
/// `types[i]` 0 = line (x0,y0,x1,y1), 1 = arc (cx,cy,r,start_rad,sweep_rad);
/// section `k` uses segments `starts[k] .. starts[k] + counts[k]`.
#[no_mangle]
pub unsafe extern "C" fn bc_loft(
    types: *const u8, types_len: usize,
    data: *const f64, data_len: usize,
    starts: *const u32, starts_len: usize,
    counts: *const u32, counts_len: usize,
    zs: *const f64, zs_len: usize,
    degree: u32,
    cap: u32,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let types = slice(types, types_len);
    let data = slice(data, data_len);
    let starts = slice(starts, starts_len);
    let counts = slice(counts, counts_len);
    let zs = slice(zs, zs_len);
    if starts.len() != counts.len() || starts.len() != zs.len() || starts.len() < 2 {
        return fail(&mut st, "loft expects at least two sections with matching arrays".to_string());
    }
    let mut sections: Vec<Vec<SweepCurve>> = Vec::new();
    let mut cursor = 0usize;
    for k in 0..starts.len() {
        let start = starts[k] as usize;
        let count = counts[k] as usize;
        let plane = Plane {
            origin: solidcore_record::Vec3::new(0.0, 0.0, zs[k]),
            x: solidcore_record::Vec3::new(1.0, 0.0, 0.0),
            y: solidcore_record::Vec3::new(0.0, 1.0, 0.0),
        };
        let mut segs: Vec<Seg2> = Vec::with_capacity(count);
        for i in start..start + count {
            let ty = match types.get(i) {
                Some(t) => *t,
                None => return fail(&mut st, "loft segment index out of range".to_string()),
            };
            let seg = if ty == 0 {
                if cursor + 4 > data.len() {
                    return fail(&mut st, "loft line data out of range".to_string());
                }
                let a = RVec2::new(data[cursor], data[cursor + 1]);
                let b = RVec2::new(data[cursor + 2], data[cursor + 3]);
                cursor += 4;
                Seg2::Line { a, b }
            } else if ty == 1 {
                if cursor + 5 > data.len() {
                    return fail(&mut st, "loft arc data out of range".to_string());
                }
                let center = RVec2::new(data[cursor], data[cursor + 1]);
                let radius = data[cursor + 2];
                let start = data[cursor + 3];
                let sweep = data[cursor + 4];
                cursor += 5;
                Seg2::Arc { center, radius, start, sweep }
            } else if ty == 2 {
                if cursor + 8 > data.len() {
                    return fail(&mut st, "loft cubic data out of range".to_string());
                }
                let p0 = RVec2::new(data[cursor], data[cursor + 1]);
                let p1 = RVec2::new(data[cursor + 2], data[cursor + 3]);
                let p2 = RVec2::new(data[cursor + 4], data[cursor + 5]);
                let p3 = RVec2::new(data[cursor + 6], data[cursor + 7]);
                cursor += 8;
                Seg2::Cubic { p0, p1, p2, p3 }
            } else {
                return fail(&mut st, format!("unknown loft segment type {ty}"));
            };
            segs.push(seg);
        }
        let mut curves: Vec<SweepCurve> = Vec::with_capacity(segs.len());
        for seg in &segs {
            match SweepCurve::from_seg2(seg, &plane) {
                Some(c) => curves.push(c),
                None => return fail(&mut st, "loft: invalid profile segment".to_string()),
            }
        }
        sections.push(curves);
    }
    let deg = if degree == 0 { 1 } else { degree };
    match solidcore_ops::sweep::loft(&sections, deg, cap != 0) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("loft: {e}")),
    }
}

// ---------------------------------------------------------------------------------------------
// STEP assembly export (AP242 product structure with placed child products)

// ---------------------------------------------------------------------------------------------
// Loft through arbitrary 3D closed sections (swept profiles, bevel bodies)

/// Loft through `n` closed 3D polygonal sections. `starts[k]` and `counts[k]` index the
/// flattened point array `pts` (xyz triples) for section `k`; each section's points form a
/// closed polygon (the last point joins the first). Consecutive identical points are skipped.
#[no_mangle]
pub unsafe extern "C" fn bc_loft_3d(
    starts: *const u32, starts_len: usize,
    counts: *const u32, counts_len: usize,
    pts: *const f64, pts_len: usize,
    degree: u32,
    cap: u32,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let starts = slice(starts, starts_len);
    let counts = slice(counts, counts_len);
    let pts = slice(pts, pts_len);
    if starts.len() != counts.len() || starts.len() < 2 {
        return fail(&mut st, "loft_3d expects at least two sections with matching arrays".to_string());
    }
    let total = pts.len() / 3;
    let mut sections: Vec<Vec<SweepCurve>> = Vec::with_capacity(starts.len());
    for k in 0..starts.len() {
        let start = starts[k] as usize;
        let count = counts[k] as usize;
        if count < 3 || start + count > total {
            return fail(&mut st, "loft_3d section point range out of bounds".to_string());
        }
        let mut curves: Vec<SweepCurve> = Vec::with_capacity(count);
        for j in 0..count {
            let a_idx = (start + j) * 3;
            let b_idx = (start + (j + 1) % count) * 3;
            let a = [pts[a_idx], pts[a_idx + 1], pts[a_idx + 2]];
            let b = [pts[b_idx], pts[b_idx + 1], pts[b_idx + 2]];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let dz = b[2] - a[2];
            if dx * dx + dy * dy + dz * dz <= 1e-18 {
                continue;
            }
            curves.push(SweepCurve::Line { start: a, end: b });
        }
        if curves.len() < 3 {
            return fail(&mut st, "loft_3d section has fewer than three distinct segments".to_string());
        }
        sections.push(curves);
    }
    let deg = if degree == 0 { 1 } else { degree };
    match solidcore_ops::sweep::loft(&sections, deg, cap != 0) {
        Ok(b) => {
            set_ok(&mut st);
            st.put_body(b)
        }
        Err(e) => fail(&mut st, format!("loft_3d: {e}")),
    }
}

fn asm_render(st: &State, sess: u64, file_name: &str, description: &str, time_stamp: &str) -> Result<String, String> {
    let session = st.asms.get(&sess).ok_or_else(|| format!("invalid assembly session {sess}"))?;
    if session.products.is_empty() {
        return Err("assembly session has no products".to_string());
    }
    let mut header = solidcore_step::write::product::Header::default();
    header.file_name = file_name.to_string();
    header.description = description.to_string();
    header.time_stamp = time_stamp.to_string();
    header.originating_system = "blood-cad".to_string();
    header.preprocessor_version = "blood-cad".to_string();
    let products: Vec<solidcore_step::write::product::ExportProduct> = session
        .products
        .iter()
        .map(|p| solidcore_step::write::product::ExportProduct {
            part_number: p.part_number.clone(),
            revision: String::new(),
            name: p.name.clone(),
            bodies: p
                .bodies
                .iter()
                .map(|item| solidcore_step::write::product::ExportBody {
                    name: item.name.clone(),
                    record: &item.record,
                    color: item.color.map(|(rgb, opacity)| solidcore_step::write::product::Colour {
                        rgb,
                        opacity,
                        name: String::new(),
                    }),
                    faces: Vec::new(),
                    layer: String::new(),
                    material: None,
                })
                .collect(),
            children: p.children.clone(),
        })
        .collect();
    let root = session.root.min(products.len() - 1);
    solidcore_step::write::product::products(&products, root, &header)
        .map_err(|e| format!("assembly step write: {e}"))
}

#[no_mangle]
pub extern "C" fn bc_asm_new() -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let id = st.new_id();
    st.asms.insert(id, AsmSession { products: Vec::new(), root: 0 });
    set_ok(&mut st);
    id
}

/// Add a product; returns its index (0xFFFFFFFF on error).
#[no_mangle]
pub unsafe extern "C" fn bc_asm_add_product(
    sess: u64,
    name: *const u8, name_len: usize,
    part_number: *const u8, part_number_len: usize,
) -> u32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let name = str_arg(name, name_len);
    let part_number = str_arg(part_number, part_number_len);
    let Some(session) = st.asms.get_mut(&sess) else {
        st.last_error = format!("invalid assembly session {sess}");
        return u32::MAX;
    };
    let idx = session.products.len();
    session.products.push(AsmProduct {
        name: if name.is_empty() { format!("Product{}", idx + 1) } else { name },
        part_number,
        bodies: Vec::new(),
        children: Vec::new(),
    });
    set_ok(&mut st);
    idx as u32
}

#[no_mangle]
pub extern "C" fn bc_asm_set_root(sess: u64, product_idx: u32) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = st.asms.get_mut(&sess) else {
        return err0(&mut st, format!("invalid assembly session {sess}"));
    };
    if product_idx as usize >= session.products.len() {
        return err0(&mut st, format!("invalid product index {product_idx}"));
    }
    session.root = product_idx as usize;
    set_ok(&mut st);
    1
}

/// Add a body (consuming its handle) to product `product_idx`.
#[no_mangle]
pub unsafe extern "C" fn bc_asm_add_body(
    sess: u64,
    product_idx: u32,
    h: u64,
    name: *const u8, name_len: usize,
    r: f32, g: f32, b: f32, opacity: f32,
    has_color: u32,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let valid = st.asms.get(&sess).map_or(false, |s| (product_idx as usize) < s.products.len());
    if !valid {
        return err0(&mut st, format!("invalid assembly session or product {product_idx}"));
    }
    let body = match st.take_body(h) {
        Ok(body) => body,
        Err(e) => return err0(&mut st, e),
    };
    let (record, _order) = match body.to_record() {
        Ok(r) => r,
        Err(e) => return err0(&mut st, format!("step record: {e}")),
    };
    let name = {
        let s = str_arg(name, name_len);
        if s.is_empty() { "Body".to_string() } else { s }
    };
    let color = if has_color != 0 { Some(([r, g, b], opacity)) } else { None };
    if let Some(session) = st.asms.get_mut(&sess) {
        session.products[product_idx as usize].bodies.push(StepBodyItem { name, record, color });
    }
    set_ok(&mut st);
    1
}

/// Place child product `child_idx` in `parent_idx`; `m` is a column-major 4x4 rigid matrix
/// (columns 0..2 are the rotated x/y/z axes with 0 last, column 3 the origin with 1 last).
#[no_mangle]
pub unsafe extern "C" fn bc_asm_add_child(
    sess: u64,
    parent_idx: u32,
    child_idx: u32,
    occ_name: *const u8, occ_name_len: usize,
    m: *const f64, m_len: usize,
) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let vals = slice(m, m_len);
    if vals.len() < 16 {
        return err0(&mut st, "assembly placement expects 16 f64 values".to_string());
    }
    let mut mat = [[0.0f64; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            mat[col][row] = vals[col * 4 + row];
        }
    }
    let occ = str_arg(occ_name, occ_name_len);
    let Some(session) = st.asms.get_mut(&sess) else {
        return err0(&mut st, format!("invalid assembly session {sess}"));
    };
    if parent_idx as usize >= session.products.len() || child_idx as usize >= session.products.len() {
        { let n = session.products.len(); return err0(&mut st, format!("invalid parent or child product index parent={parent_idx} child={child_idx} len={n}")); }
    }
    session.products[parent_idx as usize].children.push((child_idx as usize, mat, occ));
    set_ok(&mut st);
    1
}

#[no_mangle]
pub unsafe extern "C" fn bc_asm_write(
    sess: u64,
    path: *const u8, path_len: usize,
    file_name: *const u8, file_name_len: usize,
    description: *const u8, description_len: usize,
    time_stamp: *const u8, time_stamp_len: usize,
) -> i64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let path = str_arg(path, path_len);
    let file_name = str_arg(file_name, file_name_len);
    let description = str_arg(description, description_len);
    let time_stamp = str_arg(time_stamp, time_stamp_len);
    let text = match asm_render(&st, sess, &file_name, &description, &time_stamp) {
        Ok(t) => t,
        Err(e) => return err0(&mut st, e) as i64,
    };
    match std::fs::write(&path, text.as_bytes()) {
        Ok(()) => {
            set_ok(&mut st);
            text.len() as i64
        }
        Err(e) => err0(&mut st, format!("write {path}: {e}")) as i64,
    }
}

/// Render assembly STEP into a buffer (`out_len == 0` returns required length).
#[no_mangle]
pub unsafe extern "C" fn bc_asm_render(
    sess: u64,
    out: *mut u8, out_len: usize,
    file_name: *const u8, file_name_len: usize,
    description: *const u8, description_len: usize,
    time_stamp: *const u8, time_stamp_len: usize,
) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let fn_arg = str_arg(file_name, file_name_len);
    let file_name = if fn_arg.is_empty() { "assembly.step".to_string() } else { fn_arg };
    let desc_arg = str_arg(description, description_len);
    let description = if desc_arg.is_empty() { "blood-cad assembly".to_string() } else { desc_arg };
    let time_stamp = str_arg(time_stamp, time_stamp_len);
    let text = match asm_render(&st, sess, &file_name, &description, &time_stamp) {
        Ok(t) => t,
        Err(e) => {
            st.last_error = e;
            return 0;
        }
    };
    let bytes = text.as_bytes();
    let n = bytes.len().min(out_len);
    if !out.is_null() && n > 0 {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    }
    set_ok(&mut st);
    bytes.len() as u64
}

#[no_mangle]
pub extern "C" fn bc_asm_free(sess: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.asms.remove(&sess).is_some() { 1 } else { 0 }
}

// ---------------------------------------------------------------------------------------------
// Planar face queries

fn face_loop_area_3d(pts: &[[f64; 3]]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    let mut ax = 0.0;
    let mut ay = 0.0;
    let mut az = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        ax += p[1] * q[2] - p[2] * q[1];
        ay += p[2] * q[0] - p[0] * q[2];
        az += p[0] * q[1] - p[1] * q[0];
    }
    (ax * ax + ay * ay + az * az).sqrt() / 2.0
}

fn neg3(v: [f64; 3]) -> [f64; 3] {
    [-v[0], -v[1], -v[2]]
}

fn collect_planar_faces(record: &solidcore_record::brep::Brep) -> Vec<PlanarFaceData> {
    use solidcore_record::brep::{Loop as RLoop, Shell as RShell};
    let mut out = Vec::new();
    for (i, face) in record.faces.iter().enumerate() {
        let mut forward = true;
        for shell in &record.shells {
            if let RShell::Faces { faces, .. } = shell {
                for of in faces {
                    if of.face as usize == i {
                        forward = of.forward;
                    }
                }
            }
        }
        let (normal, point, u_base) = match &face.surface {
            RSurface::Plane { origin, u_axis, v_axis } => {
                let natural = normalize3(cross3(*u_axis, *v_axis));
                let outward = if forward { natural } else { neg3(natural) };
                (outward, *origin, normalize3(*u_axis))
            }
            RSurface::PlaneThrough { origin, u_point, v_point } => {
                let pu = sub3(*u_point, *origin);
                let pv = sub3(*v_point, *origin);
                let natural = normalize3(cross3(pu, pv));
                let outward = if forward { natural } else { neg3(natural) };
                (outward, *origin, normalize3(pu))
            }
            _ => continue,
        };
        let u = normalize3(u_base);
        let v = normalize3(cross3(normal, u));
        let mut boundary: Vec<[f64; 3]> = Vec::new();
        let mut edge_count = 0usize;
        let mut circle_radius: Option<f64> = None;
        let mut circle_center: Option<[f64; 3]> = None;
        if let Some(lp) = face.loops.first() {
            match lp {
                RLoop::Edges { edges } => {
                    edge_count = edges.len();
                    for oe in edges {
                        if let Some(edge) = record.edges.get(oe.edge as usize) {
                            match &edge.curve {
                                RCurve::Circle { frame, radius } => {
                                    circle_radius = Some(*radius);
                                    circle_center = Some(frame.origin);
                                }
                                _ => {
                                    circle_radius = None;
                                    circle_center = None;
                                }
                            }
                            let vi = if oe.forward { edge.vertices[0] } else { edge.vertices[1] };
                            if let Some(vtx) = record.vertices.get(vi as usize) {
                                boundary.push(vtx.point);
                            }
                        }
                    }
                }
                RLoop::Vertex { vertex } => {
                    if let Some(vtx) = record.vertices.get(*vertex as usize) {
                        boundary.push(vtx.point);
                    }
                }
            }
        }
        let mut area = face_loop_area_3d(&boundary);
        let mut face_point = point;
        if area < 1.0e-9 {
            if edge_count == 1 {
                if let Some(r) = circle_radius {
                    area = PI * r * r;
                }
                if let Some(center) = circle_center {
                    face_point = center;
                }
            }
        }
        out.push(PlanarFaceData {
            normal,
            point: face_point,
            u,
            v,
            area,
            boundary,
            face_id: i as i32,
            surface_id: i as i32,
        });
    }
    out
}

/// Planar faces of a body; returns a face-list handle, or 0 on error.
#[no_mangle]
pub extern "C" fn bc_planar_faces(h: u64) -> u64 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let (record, _order) = {
        let body = match st.bodies.get(&h) {
            Some(b) => b,
            None => return fail(&mut st, format!("invalid body handle {h}")),
        };
        match body.to_record() {
            Ok(r) => r,
            Err(e) => return fail(&mut st, format!("planar faces: {e}")),
        }
    };
    let faces = collect_planar_faces(&record);
    let id = st.new_id();
    st.faces.insert(id, faces);
    set_ok(&mut st);
    id
}

#[no_mangle]
pub extern "C" fn bc_faces_count(fh: u64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    st.faces.get(&fh).map(|v| v.len() as u32).unwrap_or(0)
}

/// Fill 16 f64 values: normal[3], point[3], u[3], v[3], area, boundary_len,
/// face_id, surface_id.
#[no_mangle]
pub unsafe extern "C" fn bc_face_info(fh: u64, index: u32, out: *mut f64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let face = match st.faces.get(&fh).and_then(|v| v.get(index as usize)) {
        Some(f) => f,
        None => return -1,
    };
    let values = [
        face.normal[0], face.normal[1], face.normal[2],
        face.point[0], face.point[1], face.point[2],
        face.u[0], face.u[1], face.u[2],
        face.v[0], face.v[1], face.v[2],
        face.area,
        face.boundary.len() as f64,
        face.face_id as f64,
        face.surface_id as f64,
    ];
    if !out.is_null() {
        for (i, v) in values.iter().enumerate() {
            *out.add(i) = *v;
        }
    }
    set_ok(&mut st);
    0
}

#[no_mangle]
pub unsafe extern "C" fn bc_face_boundary(fh: u64, index: u32, out: *mut f64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let face = match st.faces.get(&fh).and_then(|v| v.get(index as usize)) {
        Some(f) => f,
        None => return 0,
    };
    if !out.is_null() {
        for (i, p) in face.boundary.iter().enumerate() {
            *out.add(i * 3) = p[0];
            *out.add(i * 3 + 1) = p[1];
            *out.add(i * 3 + 2) = p[2];
        }
    }
    face.boundary.len() as u32
}

#[no_mangle]
pub extern "C" fn bc_faces_free(fh: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.faces.remove(&fh).is_some() { 1 } else { 0 }
}

/// Count faces by surface class: plane, cylinder, cone, sphere, torus, bspline, swept, other.
#[no_mangle]
pub unsafe extern "C" fn bc_surface_inventory(h: u64, out: *mut i32) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let (record, _order) = {
        let body = match st.bodies.get(&h) {
            Some(b) => b,
            None => return err0(&mut st, format!("invalid body handle {h}")),
        };
        match body.to_record() {
            Ok(r) => r,
            Err(e) => return err0(&mut st, format!("surface inventory: {e}")),
        }
    };
    let mut counts = [0i32; 8];
    for face in &record.faces {
        let idx = match &face.surface {
            RSurface::Plane { .. } | RSurface::PlaneThrough { .. } => 0,
            RSurface::Cylinder { .. } => 1,
            RSurface::Cone { .. } => 2,
            RSurface::Sphere { .. } | RSurface::BallPatch { .. } => 3,
            RSurface::Torus { .. } => 4,
            RSurface::Spline { .. } | RSurface::RationalSpline { .. } => 5,
            RSurface::PlacedRevolution { .. } => 6,
            _ => 7,
        };
        counts[idx] += 1;
    }
    if !out.is_null() {
        for (i, c) in counts.iter().enumerate() {
            *out.add(i) = *c;
        }
    }
    set_ok(&mut st);
    1
}

// ---------------------------------------------------------------------------------------------
// Planar sections

fn sample_loop2(loop2: &solidcore_record::Loop2, tol: f64) -> Vec<[f64; 2]> {
    use solidcore_record::Seg2;
    let mut out: Vec<[f64; 2]> = Vec::new();
    let chord = tol.max(1.0e-5);
    for seg in &loop2.segs {
        match seg {
            Seg2::Line { a, .. } => out.push([a.x, a.y]),
            Seg2::Arc { center, radius, start, sweep } => {
                let r = *radius;
                let step = if r > chord {
                    2.0 * ((r - chord) / r).clamp(-1.0, 1.0).acos()
                } else {
                    PI / 4.0
                };
                let n = ((sweep.abs() / step).ceil() as i64).max(1).min(4096) as usize;
                for k in 0..n {
                    let ang = start + sweep * (k as f64) / (n as f64);
                    out.push([center.x + r * ang.cos(), center.y + r * ang.sin()]);
                }
            }
            Seg2::Cubic { p0, p1, p2, p3 } => {
                let n = 16usize;
                for k in 0..n {
                    let t = (k as f64) / (n as f64);
                    let mt = 1.0 - t;
                    let b0 = mt * mt * mt;
                    let b1 = 3.0 * mt * mt * t;
                    let b2 = 3.0 * mt * t * t;
                    let b3 = t * t * t;
                    out.push([
                        b0 * p0.x + b1 * p1.x + b2 * p2.x + b3 * p3.x,
                        b0 * p0.y + b1 * p1.y + b2 * p2.y + b3 * p3.y,
                    ]);
                }
            }
            Seg2::Conic { a, apex, b, w } => {
                let n = 16usize;
                for k in 0..n {
                    let t = (k as f64) / (n as f64);
                    let mt = 1.0 - t;
                    let w0 = mt * mt;
                    let w1 = 2.0 * t * mt * w;
                    let w2 = t * t;
                    let denom = w0 + w1 + w2;
                    out.push([
                        (w0 * a.x + w1 * apex.x + w2 * b.x) / denom,
                        (w0 * a.y + w1 * apex.y + w2 * b.y) / denom,
                    ]);
                }
            }
            Seg2::Bezier { n, p } => {
                let deg = (*n as usize).min(solidcore_record::profile::MAX_BEZIER_DEGREE);
                let steps = 16usize;
                for k in 0..steps {
                    let t = (k as f64) / (steps as f64);
                    let mt = 1.0 - t;
                    let mut x = 0.0;
                    let mut y = 0.0;
                    for i in 0..=deg {
                        let c = binom(deg, i) as f64 * mt.powi((deg - i) as i32) * t.powi(i as i32);
                        x += c * p[i].x;
                        y += c * p[i].y;
                    }
                    out.push([x, y]);
                }
            }
        }
    }
    out
}

fn binom(n: usize, k: usize) -> u64 {
    let mut r: u64 = 1;
    for i in 1..=k {
        r = r * (n - k + i) as u64 / i as u64;
    }
    r
}

/// Plane section of a body. Plane origin `(ox, oy, oz)` with in-plane axes `u` and `v`.
/// Returns a section handle, or 0 on error.
#[no_mangle]
pub unsafe extern "C" fn bc_section(
    h: u64,
    ox: f64, oy: f64, oz: f64,
    ux: f64, uy: f64, uz: f64,
    vx: f64, vy: f64, vz: f64,
    tol_in: f64,
) -> u64 {
    use solidcore_record::{Plane as RPlane, Vec2 as RVec2, Vec3 as RVec3};
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let tol = if tol_in.is_finite() && tol_in > 0.0 { tol_in } else { 1.0e-6 };
    let plane = RPlane {
        origin: RVec3::new(ox, oy, oz),
        x: RVec3::new(ux, uy, uz),
        y: RVec3::new(vx, vy, vz),
    };
    let (regions, _) = {
        let body = match st.bodies.get(&h) {
            Some(b) => b,
            None => return fail(&mut st, format!("invalid body handle {h}")),
        };
        let measured = match solidcore_ops::prism::section_measure(body, &plane, tol) {
            Ok(r) => r,
            Err(e) => return fail(&mut st, format!("section: {e}")),
        };
        let chord = tol.max(1.0e-4);
        let mut out: Vec<SectionRegionData> = Vec::new();
        for reg in measured {
            let outer = sample_loop2(&reg.region.outer, chord);
            let mut holes: Vec<Vec<[f64; 2]>> = Vec::new();
            for hole in &reg.region.holes {
                let mut pts: Vec<[f64; 2]> = sample_loop2(hole, chord);
                let _ = (&mut pts, RVec2::new(0.0, 0.0));
                holes.push(pts);
            }
            out.push(SectionRegionData {
                area: reg.area,
                perimeter: reg.perimeter,
                centroid: [reg.centroid.x, reg.centroid.y, reg.centroid.z],
                outer,
                holes,
            });
        }
        (out, ())
    };
    let id = st.new_id();
    st.sections.insert(id, SectionData { regions });
    set_ok(&mut st);
    id
}

#[no_mangle]
pub extern "C" fn bc_section_count(sh: u64) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    st.sections.get(&sh).map(|s| s.regions.len() as u32).unwrap_or(0)
}

/// Fill 7 f64 values: area, perimeter, centroid[3], hole_count, outer_len.
#[no_mangle]
pub unsafe extern "C" fn bc_section_info(sh: u64, index: u32, out: *mut f64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    let reg = match st.sections.get(&sh).and_then(|s| s.regions.get(index as usize)) {
        Some(r) => r,
        None => return -1,
    };
    let values = [
        reg.area,
        reg.perimeter,
        reg.centroid[0], reg.centroid[1], reg.centroid[2],
        reg.holes.len() as f64,
        reg.outer.len() as f64,
    ];
    if !out.is_null() {
        for (i, v) in values.iter().enumerate() {
            *out.add(i) = *v;
        }
    }
    set_ok(&mut st);
    0
}

#[no_mangle]
pub extern "C" fn bc_section_loop_len(sh: u64, index: u32, loop_index: u32) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let reg = match st.sections.get(&sh).and_then(|s| s.regions.get(index as usize)) {
        Some(r) => r,
        None => return 0,
    };
    if loop_index == 0 {
        reg.outer.len() as u32
    } else {
        reg.holes.get((loop_index - 1) as usize).map(|l| l.len() as u32).unwrap_or(0)
    }
}

#[no_mangle]
pub unsafe extern "C" fn bc_section_loop_points(
    sh: u64, index: u32, loop_index: u32, out: *mut f64,
) -> u32 {
    let st = state().lock().unwrap_or_else(|e| e.into_inner());
    let reg = match st.sections.get(&sh).and_then(|s| s.regions.get(index as usize)) {
        Some(r) => r,
        None => return 0,
    };
    let pts: &[[f64; 2]] = if loop_index == 0 {
        &reg.outer
    } else {
        match reg.holes.get((loop_index - 1) as usize) {
            Some(l) => l,
            None => return 0,
        }
    };
    if !out.is_null() {
        for (i, p) in pts.iter().enumerate() {
            *out.add(i * 2) = p[0];
            *out.add(i * 2 + 1) = p[1];
        }
    }
    pts.len() as u32
}

#[no_mangle]
pub extern "C" fn bc_section_free(sh: u64) -> i32 {
    let mut st = state().lock().unwrap_or_else(|e| e.into_inner());
    if st.sections.remove(&sh).is_some() { 1 } else { 0 }
}
