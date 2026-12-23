//! Shape Generator: technical shapes. Gears (involute teeth: spur, ring
//! and rack), polyhedra, a wireframe sphere, a folding box, ruled grids
//! (Cartesian, polar, isometric) and a book cover. Each is a pure
//! function of [`TechSettings`], drawn from the published geometry of the
//! shape. See docs/behavior/shape-generator.md, "Technical shapes".

use crate::shape_gen::{polygon, Generated, Paint, ShapeGenSettings};
use std::f64::consts::{PI, TAU};
use tracedraw_core::geometry::{BezPath, Circle, Point, Rect, Shape as _, Vec2};

macro_rules! choices {
    ($(#[$doc:meta])* $name:ident, $first:ident => $fk:literal $(, $v:ident => $k:literal)* $(,)?) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { #[default] $first, $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$name::$first $(, $name::$v)*];
            pub fn key(self) -> &'static str {
                match self { $name::$first => $fk $(, $name::$v => $k)* }
            }
        }
    };
}

choices!(
    /// The gear drawn.
    GearType, Spur => "shapegen.gear_spur", Ring => "shapegen.gear_ring", Rack => "shapegen.gear_rack");
choices!(
    /// The solid drawn.
    Solid, Icosahedron => "shapegen.poly_icosa", Tetrahedron => "shapegen.poly_tetra",
    Cube => "shapegen.poly_cube", Octahedron => "shapegen.poly_octa",
    Dodecahedron => "shapegen.poly_dodeca", Cuboctahedron => "shapegen.poly_cubocta",
    Football => "shapegen.poly_football");
choices!(
    /// How the solid's faces are shown.
    SolidLook, Shaded => "shapegen.poly_shaded", Visible => "shapegen.poly_visible",
    Wire => "shapegen.poly_wire");
choices!(
    /// The ruled grid drawn.
    GridType, Cartesian => "shapegen.grid_cartesian", Polar => "shapegen.grid_polar",
    Isometric => "shapegen.grid_isometric");
choices!(
    /// Which measures of a triangle are given.
    TriangleBy, Sides => "shapegen.tri_sides", Between => "shapegen.tri_between",
    Opposite => "shapegen.tri_opposite", Ends => "shapegen.tri_ends");

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TechSettings {
    pub gear: GearType,
    pub teeth: u32,
    /// Pitch diameter / teeth, mm.
    pub module: f64,
    /// Pressure angle, degrees.
    pub pressure: f64,
    /// Hole diameter of a spur gear, or the width of the rim or bar, mm.
    pub hole: f64,
    pub rim: f64,

    pub solid: Solid,
    pub look: SolidLook,
    /// Turns about x, y and z, degrees.
    pub turn: [f64; 3],

    pub meridians: u32,
    pub parallels: u32,
    pub tilt: f64,
    pub hide_back: bool,

    /// Width, depth and height of the box, mm, and its glue tab.
    pub box_size: [f64; 3],
    pub box_tab: f64,

    pub grid: GridType,
    /// Divisions across and up (rings and spokes of the polar grid).
    pub major: [u32; 2],
    pub minor: u32,
    pub log: [bool; 2],

    /// Page size, mm; pages; thickness of a sheet, mm; bleed and flaps.
    pub page: [f64; 2],
    pub pages: u32,
    pub sheet: f64,
    pub bleed: f64,
    pub flap: f64,

    pub triangle: TriangleBy,
    /// Sides, mm, and angles, degrees, of the triangle.
    pub sides: [f64; 3],
    pub angles: [f64; 2],
}

impl Default for TechSettings {
    fn default() -> Self {
        TechSettings {
            gear: GearType::Spur,
            teeth: 24,
            module: 3.0,
            pressure: 20.0,
            hole: 10.0,
            rim: 8.0,
            solid: Solid::Icosahedron,
            look: SolidLook::Shaded,
            turn: [20.0, 30.0, 0.0],
            meridians: 12,
            parallels: 8,
            tilt: 25.0,
            hide_back: true,
            box_size: [60.0, 30.0, 80.0],
            box_tab: 12.0,
            grid: GridType::Cartesian,
            major: [10, 10],
            minor: 5,
            log: [false, false],
            page: [148.0, 210.0],
            pages: 200,
            sheet: 0.1,
            bleed: 3.0,
            flap: 0.0,
            triangle: TriangleBy::Sides,
            sides: [60.0, 50.0, 40.0],
            angles: [60.0, 45.0],
        }
    }
}

fn fix(v: &mut f64, lo: f64, hi: f64, d: f64) {
    *v = if v.is_finite() { v.clamp(lo, hi) } else { d };
}

impl TechSettings {
    pub fn sanitize(&mut self) {
        let d = TechSettings::default();
        self.teeth = self.teeth.clamp(4, 400);
        fix(&mut self.module, 0.1, 100.0, d.module);
        fix(&mut self.pressure, 10.0, 35.0, d.pressure);
        fix(&mut self.hole, 0.0, 5000.0, d.hole);
        fix(&mut self.rim, 0.1, 1000.0, d.rim);
        for (v, dv) in self.turn.iter_mut().zip(d.turn) {
            fix(v, -360.0, 360.0, dv);
        }
        self.meridians = self.meridians.clamp(2, 180);
        self.parallels = self.parallels.clamp(2, 90);
        fix(&mut self.tilt, -90.0, 90.0, d.tilt);
        for (v, dv) in self.box_size.iter_mut().zip(d.box_size) {
            fix(v, 1.0, 3000.0, dv);
        }
        let tab = self.box_size[0].min(self.box_size[1]);
        fix(&mut self.box_tab, 0.0, tab, tab.min(d.box_tab));
        for v in &mut self.major {
            *v = (*v).clamp(1, 200);
        }
        self.minor = self.minor.clamp(1, 20);
        for (v, dv) in self.page.iter_mut().zip(d.page) {
            fix(v, 10.0, 3000.0, dv);
        }
        self.pages = self.pages.clamp(2, 20_000);
        fix(&mut self.sheet, 0.01, 5.0, d.sheet);
        fix(&mut self.bleed, 0.0, 50.0, d.bleed);
        fix(&mut self.flap, 0.0, 1000.0, 0.0);
        for (v, dv) in self.sides.iter_mut().zip(d.sides) {
            fix(v, 0.1, 5000.0, dv);
        }
        for (v, dv) in self.angles.iter_mut().zip(d.angles) {
            fix(v, 0.1, 179.9, dv);
        }
    }
}

fn line(a: Point, b: Point) -> BezPath {
    let mut p = BezPath::new();
    p.move_to(a);
    p.line_to(b);
    p
}

fn at(c: Point, r: f64, a: f64) -> Point {
    c + Vec2::from_angle(a) * r
}

/// How far the flank at radius `r` lies from the middle of its tooth, in
/// radians: half the tooth on the pitch circle, plus the involute of the
/// pressure angle, less the involute at `r`.
pub fn flank_angle(r: f64, teeth: u32, module: f64, pressure: f64) -> f64 {
    let inv = |a: f64| a.tan() - a;
    let a = pressure.to_radians();
    let base = module * teeth as f64 / 2.0 * a.cos();
    PI / (2.0 * teeth as f64) + inv(a) - inv((base / r.max(base)).clamp(-1.0, 1.0).acos())
}

/// The outline of a toothed wheel about `c`, teeth from radius `root` to
/// `tip`.
fn toothed(t: &TechSettings, c: Point, root: f64, tip: f64) -> BezPath {
    let n = t.teeth;
    let base = t.module * n as f64 / 2.0 * t.pressure.to_radians().cos();
    let low = root.max(base);
    // A tooth that would end in a point is cut where its sides meet.
    let mut top = tip.max(low);
    if flank_angle(top, n, t.module, t.pressure) < 0.0 {
        let (mut a, mut b) = (low, top);
        for _ in 0..50 {
            let m = (a + b) / 2.0;
            if flank_angle(m, n, t.module, t.pressure) > 0.0 {
                a = m;
            } else {
                b = m;
            }
        }
        top = a;
    }
    const STEPS: usize = 8;
    let mut pts = Vec::with_capacity(n as usize * (2 * STEPS + 8));
    for i in 0..n {
        let mid = TAU * i as f64 / n as f64 + PI / 2.0;
        let side = |k: usize| {
            let r = low + (top - low) * k as f64 / STEPS as f64;
            (r, flank_angle(r, n, t.module, t.pressure))
        };
        let foot = side(0).1;
        pts.push(at(c, root, mid - foot));
        for k in 0..=STEPS {
            let (r, a) = side(k);
            pts.push(at(c, r, mid - a));
        }
        pts.push(at(c, top, mid));
        for k in (0..=STEPS).rev() {
            let (r, a) = side(k);
            pts.push(at(c, r, mid + a));
        }
        pts.push(at(c, root, mid + foot));
        // The bottom land, on the root circle.
        let gap = TAU / n as f64 - 2.0 * foot;
        for k in 1..4 {
            pts.push(at(c, root, mid + foot + gap * k as f64 / 4.0));
        }
    }
    polygon(&pts)
}

pub(crate) fn gear(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let m = t.module;
    let pitch = m * t.teeth as f64 / 2.0;
    match t.gear {
        GearType::Spur => {
            let r = pitch + m;
            let c = Point::new(r, r);
            let root = (pitch - 1.25 * m).max(m * 0.2);
            let mut p = toothed(t, c, root, r);
            if t.hole > 0.0 && t.hole / 2.0 < root {
                p.extend(Circle::new(c, t.hole / 2.0).reversed_path());
            }
            out.push(p, true, Paint::Line);
        }
        GearType::Ring => {
            // The space a mating gear's teeth need, cut out of a disc.
            let r = pitch + 1.25 * m + t.rim;
            let c = Point::new(r, r);
            let mut p = Circle::new(c, r).to_path(1e-3);
            let inner = toothed(t, c, (pitch - m).max(m * 0.2), pitch + 1.25 * m);
            p.extend(inner.reverse_subpaths());
            out.push(p, true, Paint::Line);
        }
        GearType::Rack => {
            let step = PI * m;
            let slope = t.pressure.to_radians().tan();
            let y = t.rim;
            let mut pts = vec![Point::new(0.0, 0.0)];
            for i in 0..t.teeth {
                let mid = step * (i as f64 + 0.5);
                let half = |h: f64| (step / 4.0 - h * slope).max(0.0);
                let foot = (step / 4.0 + 1.25 * m * slope).min(step / 2.0);
                if i == 0 {
                    pts.push(Point::new(0.0, y));
                }
                pts.push(Point::new(mid - foot, y));
                pts.push(Point::new(mid - half(m), y + 2.25 * m));
                pts.push(Point::new(mid + half(m), y + 2.25 * m));
                pts.push(Point::new(mid + foot, y));
            }
            let end = step * t.teeth as f64;
            pts.push(Point::new(end, y));
            pts.push(Point::new(end, 0.0));
            out.push(polygon(&pts), true, Paint::Line);
        }
    }
}

trait Reversed {
    fn reversed_path(self) -> BezPath;
}
impl Reversed for Circle {
    fn reversed_path(self) -> BezPath {
        self.to_path(1e-3).reverse_subpaths()
    }
}

type P3 = [f64; 3];
fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: P3) -> P3 {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Every sign and cyclic order of `v`, each once.
fn signed_cycles(v: P3) -> Vec<P3> {
    let mut out: Vec<P3> = Vec::new();
    for turn in 0..3 {
        for signs in 0..8 {
            let mut p = [v[turn], v[(turn + 1) % 3], v[(turn + 2) % 3]];
            for (k, x) in p.iter_mut().enumerate() {
                if signs >> k & 1 == 1 {
                    *x = -*x;
                }
            }
            if !out.iter().any(|q| dot(sub(*q, p), sub(*q, p)) < 1e-9) {
                out.push(p);
            }
        }
    }
    out
}

/// The corners of a solid, on the unit sphere.
pub fn corners(solid: Solid) -> Vec<P3> {
    let phi = (1.0 + 5f64.sqrt()) / 2.0;
    let mut v = match solid {
        Solid::Tetrahedron => vec![
            [1.0, 1.0, 1.0],
            [1.0, -1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
        ],
        Solid::Cube => signed_cycles([1.0, 1.0, 1.0]),
        Solid::Octahedron => signed_cycles([1.0, 0.0, 0.0]),
        Solid::Icosahedron => signed_cycles([0.0, 1.0, phi]),
        Solid::Dodecahedron => {
            let mut v = signed_cycles([1.0, 1.0, 1.0]);
            v.extend(signed_cycles([0.0, 1.0 / phi, phi]));
            v
        }
        Solid::Cuboctahedron => signed_cycles([0.0, 1.0, 1.0]),
        Solid::Football => {
            let mut v = signed_cycles([0.0, 1.0, 3.0 * phi]);
            v.extend(signed_cycles([1.0, 2.0 + phi, 2.0 * phi]));
            v.extend(signed_cycles([phi, 2.0, 2.0 * phi + 1.0]));
            v
        }
    };
    for p in &mut v {
        *p = unit(*p);
    }
    v
}

/// The faces of the convex solid with corners `v`: each a ring of corner
/// numbers, counterclockwise seen from outside, with its outward normal.
pub fn faces(v: &[P3]) -> Vec<(Vec<usize>, P3)> {
    let mut out: Vec<(Vec<usize>, P3)> = Vec::new();
    for a in 0..v.len() {
        for b in a + 1..v.len() {
            for c in b + 1..v.len() {
                let mut n = unit(cross(sub(v[b], v[a]), sub(v[c], v[a])));
                let mut d = dot(n, v[a]);
                if d < 0.0 {
                    n = [-n[0], -n[1], -n[2]];
                    d = -d;
                }
                if d < 1e-6
                    || out.iter().any(|(_, m)| dot(*m, n) > 1.0 - 1e-6)
                    || v.iter().any(|p| dot(n, *p) > d + 1e-6)
                {
                    continue;
                }
                let mut ring: Vec<usize> =
                    (0..v.len()).filter(|&i| dot(n, v[i]) > d - 1e-6).collect();
                let e1 = unit(sub(v[a], [n[0] * d, n[1] * d, n[2] * d]));
                let e2 = cross(n, e1);
                ring.sort_by(|&i, &j| {
                    let ang = |k: usize| dot(v[k], e2).atan2(dot(v[k], e1));
                    ang(i).total_cmp(&ang(j))
                });
                out.push((ring, n));
            }
        }
    }
    out
}

fn turned(p: P3, turn: [f64; 3]) -> P3 {
    let [ax, ay, az] = turn.map(f64::to_radians);
    let p = [
        p[0],
        p[1] * ax.cos() - p[2] * ax.sin(),
        p[1] * ax.sin() + p[2] * ax.cos(),
    ];
    let p = [
        p[0] * ay.cos() + p[2] * ay.sin(),
        p[1],
        p[2] * ay.cos() - p[0] * ay.sin(),
    ];
    [
        p[0] * az.cos() - p[1] * az.sin(),
        p[0] * az.sin() + p[1] * az.cos(),
        p[2],
    ]
}

pub(crate) fn polyhedron(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let v = corners(t.solid);
    let r = s.width.min(s.height) / 2.0;
    let c = Point::new(s.width / 2.0, s.height / 2.0);
    let flat: Vec<(Point, f64)> = v
        .iter()
        .map(|p| {
            let q = turned(*p, t.turn);
            (Point::new(c.x + q[0] * r, c.y + q[1] * r), q[2])
        })
        .collect();
    let light = unit([-0.4, 0.6, 0.7]);
    out.palette = vec![[70, 90, 120], [235, 242, 250]];
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (ring, n) in faces(&v) {
        let n = turned(n, t.turn);
        let seen = n[2] > 1e-9;
        if !seen && t.look != SolidLook::Wire {
            continue;
        }
        if t.look == SolidLook::Shaded {
            let pts: Vec<Point> = ring.iter().map(|&i| flat[i].0).collect();
            let k = (dot(n, light) * 0.5 + 0.5).clamp(0.0, 1.0);
            out.push(polygon(&pts), true, Paint::Tone((k * 255.0) as u8));
        }
        // Each edge once, over the faces.
        for (k, &i) in ring.iter().enumerate() {
            let j = ring[(k + 1) % ring.len()];
            let e = (i.min(j), i.max(j));
            if !edges.contains(&e) {
                edges.push(e);
            }
        }
    }
    for (i, j) in edges {
        out.push(line(flat[i].0, flat[j].0), false, Paint::Line);
    }
}

pub(crate) fn wire_sphere(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let r = s.width.min(s.height) / 2.0;
    let c = Point::new(s.width / 2.0, s.height / 2.0);
    let turn = [t.tilt, 0.0, 0.0];
    let put = |ring: &dyn Fn(f64) -> P3, out: &mut Generated| {
        const N: usize = 96;
        let pts: Vec<(Point, bool)> = (0..=N)
            .map(|i| {
                let q = turned(ring(TAU * i as f64 / N as f64), turn);
                (Point::new(c.x + q[0] * r, c.y + q[1] * r), q[2] >= -1e-9)
            })
            .collect();
        if !t.hide_back || pts.iter().all(|p| p.1) {
            let ring: Vec<Point> = pts[..N].iter().map(|p| p.0).collect();
            out.push(crate::shape_gen::smooth_through(&ring, true), true, Paint::Line);
            return;
        }
        // The runs in front; one that goes past the start is one run.
        let Some(gap) = pts[..N].iter().position(|p| !p.1) else {
            return;
        };
        let mut run: Vec<Point> = Vec::new();
        for k in 0..=N {
            let (p, seen) = pts[(gap + k) % N];
            if seen {
                run.push(p);
            } else if !run.is_empty() {
                if run.len() > 1 {
                    out.push(crate::shape_gen::smooth_through(&run, false), false, Paint::Line);
                }
                run.clear();
            }
        }
    };
    out.push(Circle::new(c, r).to_path(1e-3), true, Paint::Line);
    // Whole circles through the poles: half as many as meridians.
    for i in 0..t.meridians {
        let a = PI * i as f64 / t.meridians as f64;
        put(
            &|u| [u.sin() * a.cos(), u.cos(), u.sin() * a.sin()],
            out,
        );
    }
    for i in 1..t.parallels {
        let b = PI * i as f64 / t.parallels as f64 - PI / 2.0;
        put(
            &|u| [b.cos() * u.sin(), b.sin(), b.cos() * u.cos()],
            out,
        );
    }
}

/// The flat pattern of a tuck box: the cut line, then the folds
/// (second colour).
pub(crate) fn folding_box(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let [w, d, h] = t.box_size;
    let tab = t.box_tab;
    let slope = (tab * 0.4).min(h * 0.2);
    let dust = (w / 2.0).min(d) * 0.9;
    let nip = (d * 0.12).min(dust * 0.5);
    let tuck = (d * 0.35).min(tab.max(5.0));
    let bite = (w * 0.06).min(tuck);
    let x = [tab, tab + w, tab + w + d, tab + 2.0 * w + d, tab + 2.0 * (w + d)];
    let low = d + tuck;
    let y0 = low;
    let y1 = low + h;
    let mut p: Vec<Point> = Vec::new();
    let mut go = |x: f64, y: f64| p.push(Point::new(x, y));
    // Bottom, left to right: the lid on the front, a dust flap, the
    // plain back, a dust flap.
    go(x[0], y0);
    go(x[0], y0 - d);
    go(x[0] + bite, y0 - low);
    go(x[1] - bite, y0 - low);
    go(x[1], y0 - d);
    go(x[1], y0);
    go(x[1] + nip, y0 - dust);
    go(x[2] - nip, y0 - dust);
    go(x[2], y0);
    go(x[3], y0);
    go(x[3] + nip, y0 - dust);
    go(x[4] - nip, y0 - dust);
    go(x[4], y0);
    // Top, right to left: the lid on the back.
    go(x[4], y1);
    go(x[4] - nip, y1 + dust);
    go(x[3] + nip, y1 + dust);
    go(x[3], y1);
    go(x[3], y1 + d);
    go(x[3] - bite, y1 + low);
    go(x[2] + bite, y1 + low);
    go(x[2], y1 + d);
    go(x[2], y1);
    go(x[2] - nip, y1 + dust);
    go(x[1] + nip, y1 + dust);
    go(x[1], y1);
    go(x[0], y1);
    if tab > 0.0 {
        go(0.0, y1 - slope);
        go(0.0, y0 + slope);
    }
    out.push(polygon(&p), true, Paint::Line);
    let mut fold = |a: (f64, f64), b: (f64, f64)| {
        out.push(
            line(Point::new(a.0, a.1), Point::new(b.0, b.1)),
            false,
            Paint::Accent,
        )
    };
    for (i, x) in x[..4].iter().enumerate() {
        if i > 0 || tab > 0.0 {
            fold((*x, y0), (*x, y1));
        }
    }
    fold((x[0], y0), (x[1], y0));
    fold((x[0], y0 - d), (x[1], y0 - d));
    fold((x[2], y1), (x[3], y1));
    fold((x[2], y1 + d), (x[3], y1 + d));
    for (a, b) in [(x[1], x[2]), (x[3], x[4])] {
        fold((a, y0), (b, y0));
        fold((a, y1), (b, y1));
    }
}

/// Where the lines of one axis lie, 0 to 1, with whether each is a main
/// line; logarithmic: `major` decades.
fn ticks(major: u32, minor: u32, log: bool) -> Vec<(f64, bool)> {
    let mut out = Vec::new();
    for i in 0..major {
        let i = i as f64;
        out.push((i / major as f64, true));
        if log {
            for k in 2..10 {
                out.push(((i + (k as f64).log10()) / major as f64, false));
            }
        } else {
            for k in 1..minor {
                out.push(((i + k as f64 / minor as f64) / major as f64, false));
            }
        }
    }
    out.push((1.0, true));
    out
}

pub(crate) fn ruled_grid(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let (w, h) = (s.width, s.height);
    let paint = |main: bool| if main { Paint::Line } else { Paint::Accent };
    // Minor lines first, under the main ones.
    let mut items: Vec<(BezPath, bool, bool)> = Vec::new();
    match t.grid {
        GridType::Cartesian => {
            for (k, main) in ticks(t.major[0], t.minor, t.log[0]) {
                items.push((line(Point::new(k * w, 0.0), Point::new(k * w, h)), false, main));
            }
            for (k, main) in ticks(t.major[1], t.minor, t.log[1]) {
                items.push((line(Point::new(0.0, k * h), Point::new(w, k * h)), false, main));
            }
        }
        GridType::Polar => {
            let c = Point::new(w / 2.0, h / 2.0);
            let r = w.min(h) / 2.0;
            for (k, main) in ticks(t.major[0], t.minor, t.log[0]) {
                if k > 1e-9 {
                    items.push((Circle::new(c, r * k).to_path(1e-3), true, main));
                }
            }
            let first = r / t.major[0] as f64;
            for (k, main) in ticks(t.major[1], t.minor, false) {
                if k < 1.0 - 1e-9 {
                    let a = PI / 2.0 - TAU * k;
                    // Minor spokes stop at the first ring, off the middle.
                    let from = if main { 0.0 } else { first };
                    items.push((line(at(c, from, a), at(c, r, a)), false, main));
                }
            }
        }
        GridType::Isometric => {
            let n = t.major[0] * t.minor;
            let step = w / n as f64;
            let tan = PI / 6.0;
            let boxed = Rect::new(0.0, 0.0, w, h);
            for i in 0..=n {
                let x = step * i as f64;
                let main = i % t.minor == 0;
                items.push((line(Point::new(x, 0.0), Point::new(x, h)), false, main));
            }
            // The slanted lines cross the uprights every step / cos 30.
            let rise = 2.0 * step * tan.tan();
            let lift = w * tan.tan();
            let first = -(lift / rise).ceil() as i64;
            let last = ((h + lift) / rise).ceil() as i64;
            for i in first..=last {
                let y = rise * i as f64;
                let main = i.rem_euclid(t.minor as i64) == 0;
                for (a, b) in [
                    (Point::new(0.0, y), Point::new(w, y + lift)),
                    (Point::new(0.0, y), Point::new(w, y - lift)),
                ] {
                    if let Some((a, b)) = clip_line(a, b, boxed) {
                        items.push((line(a, b), false, main));
                    }
                }
            }
        }
    }
    items.sort_by_key(|i| i.2);
    for (p, closed, main) in items {
        out.push(p, closed, paint(main));
    }
}

/// The part of the segment inside `r` (Liang-Barsky).
fn clip_line(a: Point, b: Point, r: Rect) -> Option<(Point, Point)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-d.x, a.x - r.x0),
        (d.x, r.x1 - a.x),
        (-d.y, a.y - r.y0),
        (d.y, r.y1 - a.y),
    ] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else if p < 0.0 {
            t0 = t0.max(q / p);
        } else {
            t1 = t1.min(q / p);
        }
    }
    (t1 - t0 > 1e-9).then(|| (a + d * t0, a + d * t1))
}

/// Thickness of the book's spine, mm.
pub fn spine(t: &TechSettings) -> f64 {
    t.pages.div_ceil(2) as f64 * t.sheet
}

/// A perfect-bound cover laid open: the bleed, the trim, the folds of
/// the spine and flaps (second colour) and crop marks.
pub(crate) fn book_cover(s: &ShapeGenSettings, out: &mut Generated) {
    let t = &*s.tech;
    let [pw, ph] = t.page;
    let mark = 5.0;
    let edge = t.bleed + mark + 2.0;
    let folds = [
        t.flap,
        t.flap + pw,
        t.flap + pw + spine(t),
        t.flap + 2.0 * pw + spine(t),
    ];
    let trim = Rect::new(edge, edge, edge + folds[3] + t.flap, edge + ph);
    if t.bleed > 0.0 {
        out.push(trim.inflate(t.bleed, t.bleed).to_path(1e-3), true, Paint::Accent);
    }
    out.push(trim.to_path(1e-3), true, Paint::Line);
    for (i, x) in folds.iter().enumerate() {
        if t.flap > 0.0 || i == 1 || i == 2 {
            let x = trim.x0 + x;
            out.push(
                line(Point::new(x, trim.y0), Point::new(x, trim.y1)),
                false,
                Paint::Accent,
            );
        }
    }
    let off = t.bleed + 2.0;
    for (x, dx) in [(trim.x0, -1.0), (trim.x1, 1.0)] {
        for (y, dy) in [(trim.y0, -1.0), (trim.y1, 1.0)] {
            for (a, b) in [
                (Point::new(x + dx * off, y), Point::new(x + dx * (off + mark), y)),
                (Point::new(x, y + dy * off), Point::new(x, y + dy * (off + mark))),
            ] {
                out.push(line(a, b), false, Paint::Line);
            }
        }
    }
}

/// The three corners of the triangle the measures give, its first side
/// lying level at the bottom. None when they close no triangle.
pub fn triangle_corners(t: &TechSettings) -> Option<[Point; 3]> {
    let [a, b, c] = t.sides;
    let [p, q] = t.angles.map(f64::to_radians);
    // The level side, the side up from its left end and the angle there.
    let (base, left, turn) = match t.triangle {
        TriangleBy::Sides => (a, b, ((a * a + b * b - c * c) / (2.0 * a * b)).acos()),
        TriangleBy::Between => (a, b, p),
        TriangleBy::Opposite => {
            // The first side faces the angle, the second lies beside it;
            // of the two triangles possible, the larger.
            let k = a * a - (b * p.sin()).powi(2);
            let rest = b * p.cos() + k.max(0.0).sqrt();
            if k < -1e-9 || rest <= 1e-9 {
                return None;
            }
            (b, rest, p)
        }
        TriangleBy::Ends => (a, a * q.sin() / (p + q).sin(), p),
    };
    let top = Point::ORIGIN + Vec2::from_angle(turn) * left;
    let whole = turn.is_finite() && turn > 1e-6 && turn < PI - 1e-6 && left.is_finite() && left > 0.0;
    (whole && (t.triangle != TriangleBy::Ends || p + q < PI - 1e-6)).then(|| [Point::ORIGIN, Point::new(base, 0.0), top])
}

/// The triangle of the measures given; nothing when they close none.
pub(crate) fn triangle(s: &ShapeGenSettings, out: &mut Generated) {
    let Some([a, b, c]) = triangle_corners(&s.tech) else { return };
    let mut p = line(a, b);
    p.line_to(c);
    p.close_path();
    out.push(p, true, Paint::Line);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape_gen::{generate, GenKind};

    fn with(kind: GenKind, f: impl FnOnce(&mut TechSettings)) -> Generated {
        let mut s = ShapeGenSettings {
            kind,
            ..Default::default()
        };
        f(&mut s.tech);
        generate(&s)
    }

    /// On the pitch circle tooth and space are equal, and the wheel is as
    /// large as its module and teeth say.
    #[test]
    fn a_gear_has_the_size_and_tooth_of_its_module() {
        let g = with(GenKind::Gear, |t| {
            t.teeth = 30;
            t.module = 2.0;
        });
        let b = g.bounds().expect("gear");
        assert!((b.height() - 64.0).abs() < 0.2, "{b:?}");
        assert!((flank_angle(30.0, 30, 2.0, 20.0) - PI / 60.0).abs() < 1e-12);
        // A rack's teeth are one circular pitch apart.
        let r = with(GenKind::Gear, |t| {
            t.gear = GearType::Rack;
            t.teeth = 10;
            t.module = 2.0;
        });
        assert!((r.bounds().expect("rack").width() - 20.0 * PI).abs() < 1e-6);
    }

    #[test]
    fn solids_have_their_faces_edges_and_corners() {
        for (solid, v, f) in [
            (Solid::Tetrahedron, 4, 4),
            (Solid::Cube, 8, 6),
            (Solid::Octahedron, 6, 8),
            (Solid::Icosahedron, 12, 20),
            (Solid::Dodecahedron, 20, 12),
            (Solid::Cuboctahedron, 12, 14),
            (Solid::Football, 60, 32),
        ] {
            let c = corners(solid);
            let fs = faces(&c);
            assert_eq!((c.len(), fs.len()), (v, f), "{solid:?}");
            // Euler: corners - edges + faces = 2.
            let edges = fs.iter().map(|f| f.0.len()).sum::<usize>() / 2;
            assert_eq!(v + f, edges + 2, "{solid:?}");
        }
    }

    #[test]
    fn a_triangle_has_the_measures_given() {
        let sides = |by, sides, angles| {
            let t = TechSettings { triangle: by, sides, angles, ..Default::default() };
            triangle_corners(&t).map(|[a, b, c]| [(b - a).hypot(), (c - a).hypot(), (c - b).hypot()])
        };
        let near = |s: Option<[f64; 3]>, w: [f64; 3]| {
            let s = s.expect("a triangle");
            assert!(s.iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-9), "{s:?} {w:?}");
        };
        near(sides(TriangleBy::Sides, [3.0, 4.0, 5.0], [0.0; 2]), [3.0, 4.0, 5.0]);
        near(sides(TriangleBy::Between, [3.0, 4.0, 1.0], [90.0, 0.0]), [3.0, 4.0, 5.0]);
        // 5 faces the right angle, 3 lies beside it.
        near(sides(TriangleBy::Opposite, [5.0, 3.0, 1.0], [90.0, 0.0]), [3.0, 4.0, 5.0]);
        near(sides(TriangleBy::Ends, [2.0, 1.0, 1.0], [60.0, 60.0]), [2.0; 3]);
        assert_eq!(sides(TriangleBy::Sides, [1.0, 1.0, 5.0], [0.0; 2]), None);
        assert_eq!(sides(TriangleBy::Opposite, [1.0, 5.0, 5.0], [80.0, 0.0]), None);
        assert_eq!(sides(TriangleBy::Ends, [1.0; 3], [100.0, 90.0]), None);
        assert!(with(GenKind::Triangle, |t| t.sides = [1.0, 1.0, 5.0]).items.is_empty());
    }

    #[test]
    fn a_box_unfolds_to_four_sides_and_two_lids() {
        let g = with(GenKind::FoldingBox, |t| {
            t.box_size = [60.0, 30.0, 80.0];
            t.box_tab = 10.0;
        });
        let b = g.bounds().expect("box");
        assert!((b.width() - 190.0).abs() < 1e-6, "{b:?}");
        assert!((b.height() - (80.0 + 2.0 * 40.0)).abs() < 1e-6, "{b:?}");
        assert_eq!(g.items.iter().filter(|i| i.paint == Paint::Accent).count(), 12);
    }

    #[test]
    fn a_cover_is_two_pages_and_the_spine_wide() {
        let g = with(GenKind::BookCover, |t| {
            t.page = [100.0, 200.0];
            t.pages = 300;
            t.sheet = 0.1;
            t.bleed = 0.0;
        });
        let trim = g.items[0].path.bounding_box();
        assert!((trim.width() - 215.0).abs() < 1e-6, "{trim:?}");
        assert!((trim.height() - 200.0).abs() < 1e-6);
    }

    #[test]
    fn grids_have_their_lines() {
        let n = |kind, log| {
            with(GenKind::RuledGrid, |t| {
                t.grid = kind;
                t.major = [4, 3];
                t.minor = 2;
                t.log = [log, false];
            })
            .items
            .len()
        };
        assert_eq!(n(GridType::Cartesian, false), 9 + 7);
        assert_eq!(n(GridType::Cartesian, true), 4 * 9 + 1 + 7);
        assert_eq!(n(GridType::Polar, false), 8 + 6);
        assert!(n(GridType::Isometric, false) > 9);
    }

    #[test]
    fn a_sphere_with_its_back_hidden_draws_less() {
        let len = |hide| {
            with(GenKind::WireSphere, |t| t.hide_back = hide)
                .items
                .iter()
                .map(|i| i.path.perimeter(0.1))
                .sum::<f64>()
        };
        assert!(len(true) < 0.7 * len(false));
    }
}
