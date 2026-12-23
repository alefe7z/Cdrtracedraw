//! Visio import: `.vsdx` (and `.vsdm`, `.vstx`, `.vssx`), the older XML
//! `.vdx` and the binary `.vsd` of Visio 2000 to 2010 (`visio_bin.rs`).
//! Each is read into the same sheets of named cells, as Visio itself
//! keeps a shape, and drawn from them: curves, fills, lines, texts,
//! pictures, groups, masters, styles, theme colours, layers and
//! backgrounds.

pub use crate::plt::Imported;

use std::collections::{BTreeMap, HashMap, HashSet};

use tracedraw_core::document::{ParagraphStyle, Shape, ShapeKind, TextAlign, TextSpan};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Size, Vec2};
use tracedraw_core::id::IdSource;
use tracedraw_core::style::{
    Arrowhead, Fountain, FountainKind, LineCap, LineJoin, Stop, Stroke,
};
use tracedraw_core::{Color, Fill};

/// Objects at most.
const MOST: usize = 500_000;
/// Groups inside groups at most.
const DEEPEST: usize = 40;
/// Bytes of one unpacked part at most.
const LARGEST: u64 = 256 << 20;

pub(crate) type Cells = HashMap<String, String>;

#[derive(Debug, Default, Clone)]
pub(crate) struct Row {
    pub kind: String,
    pub gone: bool,
    pub cells: Cells,
}

pub(crate) type Rows = BTreeMap<u32, Row>;

#[derive(Debug, Default, Clone)]
pub(crate) struct Geom {
    pub cells: Cells,
    pub rows: Rows,
}

/// A stretch of a text with the rows of its letters and paragraphs.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Run {
    pub text: String,
    pub chars: u32,
    pub para: u32,
}

/// A shape, a style or a page's own properties.
#[derive(Debug, Default, Clone)]
pub(crate) struct Sheet {
    pub id: u32,
    pub guide: bool,
    pub cells: Cells,
    pub geoms: BTreeMap<u32, Geom>,
    /// The outline is whole here, not laid over the master's.
    pub own_geoms: bool,
    pub chars: Rows,
    pub paras: Rows,
    pub stops: Rows,
    pub layers: Rows,
    pub text: Option<Vec<Run>>,
    /// What the bytes are ("png", "emf"…) and the bytes.
    pub picture: Option<(String, std::sync::Arc<Vec<u8>>)>,
    pub children: Vec<Sheet>,
    pub master: Option<u32>,
    /// The shape inside the master.
    pub part: Option<u32>,
    pub line: Option<u32>,
    pub fill: Option<u32>,
    pub letters: Option<u32>,
}

#[derive(Debug, Default)]
pub(crate) struct Page {
    pub id: u32,
    pub background: bool,
    pub back: Option<u32>,
    pub sheet: Sheet,
    pub shapes: Vec<Sheet>,
}

#[derive(Debug, Default)]
pub(crate) struct Book {
    pub pages: Vec<Page>,
    pub masters: HashMap<u32, Vec<Sheet>>,
    pub styles: HashMap<u32, Sheet>,
    pub colors: Vec<[u8; 3]>,
    pub fonts: HashMap<u32, String>,
    /// Theme colours by the numbers the quick styles use.
    pub theme: HashMap<u32, [u8; 3]>,
    pub theme_font: Option<String>,
    pub warnings: Vec<String>,
}

/// The first colours of every file.
const COLORS: [[u8; 3]; 24] = [
    [0, 0, 0], [255, 255, 255], [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0],
    [255, 0, 255], [0, 255, 255], [128, 0, 0], [0, 128, 0], [0, 0, 128], [128, 128, 0],
    [128, 0, 128], [0, 128, 128], [192, 192, 192], [230, 230, 230], [205, 205, 205],
    [179, 179, 179], [154, 154, 154], [128, 128, 128], [102, 102, 102], [77, 77, 77],
    [51, 51, 51], [26, 26, 26],
];

fn number(s: &str) -> Option<f64> {
    let s = s.trim();
    match s.parse::<f64>() {
        Ok(v) if v.is_finite() => Some(v),
        _ if s.eq_ignore_ascii_case("true") => Some(1.0),
        _ if s.eq_ignore_ascii_case("false") => Some(0.0),
        _ => None,
    }
}

pub(crate) fn hex_color(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// The numbers in the brackets of `RGB(1,2,3)` or `NURBS(…)`.
fn arguments(s: &str) -> Vec<f64> {
    let (Some(a), Some(b)) = (s.find('('), s.rfind(')')) else {
        return Vec::new();
    };
    s.get(a + 1..b)
        .unwrap_or("")
        .split([',', ';'])
        .map(|v| number(v).unwrap_or(0.0))
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Shape,
    Line,
    Fill,
    Text,
}

/// A shape with what it takes its missing cells from.
struct Seen<'a> {
    book: &'a Book,
    s: &'a Sheet,
    m: Option<&'a Sheet>,
}

impl<'a> Seen<'a> {
    fn style(&self, of: Of, sheet: &Sheet) -> Option<u32> {
        match of {
            Of::Line => sheet.line,
            Of::Fill => sheet.fill,
            Of::Text => sheet.letters,
            Of::Shape => None,
        }
    }

    /// The sheets a cell is looked up in, nearest first.
    fn chain(&self, of: Of) -> Vec<&'a Sheet> {
        let mut out = vec![self.s];
        let styles = |start: Option<u32>, out: &mut Vec<&'a Sheet>| {
            let mut next = start;
            for _ in 0..12 {
                let Some(s) = next.and_then(|n| self.book.styles.get(&n)) else {
                    break;
                };
                out.push(s);
                let up = self.style(of, s);
                next = up.filter(|u| Some(*u) != next);
            }
        };
        let own = self.style(of, self.s);
        let masters = self.m.and_then(|m| self.style(of, m));
        if own.is_some() && self.m.is_some() && own != masters {
            styles(own, &mut out);
        }
        out.extend(self.m);
        if masters.is_some() {
            styles(masters, &mut out);
        } else {
            styles(own, &mut out);
        }
        out
    }

    fn cell(&self, of: Of, name: &str) -> Option<&'a str> {
        self.chain(of)
            .into_iter()
            .find_map(|s| s.cells.get(name))
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    fn num(&self, of: Of, name: &str, or: f64) -> f64 {
        self.cell(of, name).and_then(number).unwrap_or(or)
    }

    fn row_cell(&self, pick: fn(&Sheet) -> &Rows, at: u32, name: &str) -> Option<&'a str> {
        self.chain(Of::Text).into_iter().find_map(|s| {
            let rows = pick(s);
            rows.get(&at).or_else(|| rows.get(&0)).and_then(|r| r.cells.get(name))
        }).map(String::as_str).filter(|v| !v.is_empty())
    }

    /// A colour written as `#rrggbb`, a number of the palette, `RGB()`,
    /// `HSL()` or left to the theme, which `quick` then names.
    fn color(&self, v: Option<&str>, quick: &str, or: [u8; 3]) -> [u8; 3] {
        let themed = || {
            let n = self.num(Of::Shape, quick, 0.0) as u32;
            self.book.theme.get(&n).copied().unwrap_or(or)
        };
        let Some(v) = v else { return or };
        let v = v.trim();
        if v.eq_ignore_ascii_case("themed") {
            return themed();
        }
        if v.starts_with('#') {
            return hex_color(v).unwrap_or(or);
        }
        let up = v.to_ascii_uppercase();
        let a = arguments(&up);
        if up.starts_with("RGB") && a.len() >= 3 {
            return [a[0] as u8, a[1] as u8, a[2] as u8];
        }
        if up.starts_with("HSL") && a.len() >= 3 {
            return hsl(a[0], a[1], a[2]);
        }
        match number(v) {
            Some(n) if n >= 0.0 => {
                let n = n as usize;
                self.book.colors.get(n).or_else(|| COLORS.get(n)).copied().unwrap_or(or)
            }
            _ => or,
        }
    }

    /// The outline's sections, the shape's own rows over its master's.
    fn geoms(&self) -> Vec<Geom> {
        let Some(m) = self.m.filter(|_| !(self.s.own_geoms && !self.s.geoms.is_empty())) else {
            return self.s.geoms.values().cloned().collect();
        };
        let mut all = m.geoms.clone();
        for (i, g) in &self.s.geoms {
            let to = all.entry(*i).or_default();
            to.cells.extend(g.cells.iter().map(|(k, v)| (k.clone(), v.clone())));
            for (j, r) in &g.rows {
                if r.gone {
                    to.rows.remove(j);
                    continue;
                }
                let row = to.rows.entry(*j).or_default();
                if !r.kind.is_empty() && r.kind != row.kind {
                    row.kind.clone_from(&r.kind);
                }
                row.cells.extend(r.cells.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
        all.into_values().collect()
    }
}

fn hsl(h: f64, s: f64, l: f64) -> [u8; 3] {
    let (h, s, l) = (h / 255.0 * 6.0, s / 240.0, l / 240.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r, g, b].map(|v| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The arc from `a` over `mid` to `b`, on the ellipse whose axis lies at
/// `turn` and is `ratio` times as long as the other.
fn arc_through(out: &mut BezPath, a: Point, mid: Point, b: Point, turn: f64, ratio: f64) {
    let ratio = if ratio.is_finite() && ratio.abs() > 1e-6 { ratio.abs() } else { 1.0 };
    let to = Affine::scale_non_uniform(1.0 / ratio, 1.0) * Affine::rotate(-turn);
    let back = to.inverse();
    let (p, m, q) = (to * a, to * mid, to * b);
    let (u, v) = (m - p, q - p);
    let cross = u.cross(v);
    if cross.abs() < 1e-12 * (1.0 + v.hypot2()) {
        out.line_to(b);
        return;
    }
    let c = p + Vec2::new(
        v.y * u.hypot2() - u.y * v.hypot2(),
        u.x * v.hypot2() - v.x * u.hypot2(),
    ) / (2.0 * cross);
    let r = (p - c).hypot();
    if !r.is_finite() || r > 1e7 {
        out.line_to(b);
        return;
    }
    let full = std::f64::consts::TAU;
    let (t0, t1) = ((p - c).atan2(), (q - c).atan2());
    // Counterclockwise when the middle point lies right of the chord.
    let sweep = if cross > 0.0 {
        (t1 - t0).rem_euclid(full)
    } else {
        -((t0 - t1).rem_euclid(full))
    };
    let arc = kurbo::Arc::new(c, (r, r), t0, sweep, 0.0);
    for e in arc.append_iter(1e-4) {
        out.push(back * e);
    }
}

/// A B-spline as Bézier pieces, from the point the path is at: each
/// piece's points are the spline's blossom at its two knots.
fn spline(out: &mut BezPath, pts: &[Point], weights: &[f64], knots: &[f64], degree: usize) {
    let n = pts.len();
    if degree == 0 || degree > 12 || n <= degree || pts.iter().any(|p| !p.is_finite()) {
        for p in pts.iter().skip(1) {
            out.line_to(*p);
        }
        return;
    }
    let mut k = knots.to_vec();
    let end = k.last().copied().unwrap_or(1.0);
    k.resize(n + degree + 1, end);
    for i in 1..k.len() {
        if !(k[i] >= k[i - 1]) {
            k[i] = k[i - 1];
        }
    }
    let w = |i: usize| weights.get(i).copied().filter(|w| *w > 0.0).unwrap_or(1.0);
    let plain = (0..n).all(|i| (w(i) - w(0)).abs() < 1e-9);
    // The blossom of the span at `s`, of `degree` arguments.
    let blossom = |s: usize, at: &dyn Fn(usize) -> f64| -> Point {
        let mut d: Vec<[f64; 3]> = (0..=degree)
            .map(|j| {
                let i = s - degree + j;
                [pts[i].x * w(i), pts[i].y * w(i), w(i)]
            })
            .collect();
        for r in 1..=degree {
            let u = at(r - 1);
            for j in (r..=degree).rev() {
                let i = s - degree + j;
                let (lo, hi) = (k[i], k[i + degree + 1 - r]);
                let t = if hi - lo > 1e-12 { (u - lo) / (hi - lo) } else { 0.0 };
                for c in 0..3 {
                    d[j][c] = d[j - 1][c] * (1.0 - t) + d[j][c] * t;
                }
            }
        }
        let q = d[degree];
        Point::new(q[0] / q[2], q[1] / q[2])
    };
    for s in degree..n {
        let (a, b) = (k[s], k[s + 1]);
        if b - a <= 1e-12 {
            continue;
        }
        if plain && degree <= 3 {
            // Point `j` of the piece: `j` of its arguments at the far knot.
            let at = |j: usize| blossom(s, &|r| if r < degree - j { a } else { b });
            match degree {
                1 => out.line_to(at(1)),
                2 => out.quad_to(at(1), at(2)),
                _ => out.curve_to(at(1), at(2), at(3)),
            }
        } else {
            // Weighted: short pieces with the curve's own directions.
            let at = |t: f64| blossom(s, &|_| t);
            let steps = 8;
            let h = (b - a) / f64::from(steps);
            let way = |t: f64| {
                let e = h * 1e-3;
                let (l, r) = ((t - e).max(a), (t + e).min(b));
                (at(r) - at(l)) / (r - l)
            };
            for i in 0..steps {
                let (t0, t1) = (a + h * f64::from(i), a + h * f64::from(i + 1));
                let (p, q) = (at(t0), at(t1));
                out.curve_to(p + way(t0) * (h / 3.0), q - way(t1) * (h / 3.0), q);
            }
        }
    }
    let last = pts[n - 1];
    if current(out).is_none_or(|p| (p - last).hypot() > 1e-9) {
        out.line_to(last);
    }
}

fn current(p: &BezPath) -> Option<Point> {
    match p.elements().last()? {
        kurbo::PathEl::MoveTo(p)
        | kurbo::PathEl::LineTo(p)
        | kurbo::PathEl::QuadTo(_, p)
        | kurbo::PathEl::CurveTo(_, _, p) => Some(*p),
        kurbo::PathEl::ClosePath => None,
    }
}

/// One section of an outline as a curve, in inches in the shape's box.
fn curve(g: &Geom, w: f64, h: f64) -> BezPath {
    let mut out = BezPath::new();
    let mut at = Point::ZERO;
    let mut knots: Option<(Vec<Point>, Vec<f64>, f64, usize)> = None;
    let finish = |out: &mut BezPath, k: &mut Option<(Vec<Point>, Vec<f64>, f64, usize)>| {
        if let Some((pts, mut ks, last, degree)) = k.take() {
            ks.push(last);
            spline(out, &pts, &[], &ks, degree);
        }
    };
    for r in g.rows.values() {
        if r.gone {
            continue;
        }
        let v = |n: &str| r.cells.get(n).and_then(|v| number(v)).unwrap_or(0.0);
        let (kind, rel) = match r.kind.strip_prefix("Rel") {
            Some(k) => (k, true),
            None => (r.kind.as_str(), false),
        };
        let pt = |x: &str, y: &str| {
            if rel {
                Point::new(v(x) * w, v(y) * h)
            } else {
                Point::new(v(x), v(y))
            }
        };
        let p = pt("X", "Y");
        if kind != "SplineKnot" {
            finish(&mut out, &mut knots);
        }
        if out.is_empty() && !matches!(kind, "MoveTo" | "Ellipse" | "InfiniteLine") {
            out.move_to(at);
        }
        match kind {
            "MoveTo" => out.move_to(p),
            "LineTo" => out.line_to(p),
            "ArcTo" => {
                let bow = v("A");
                let chord = p - at;
                if bow.abs() < 1e-9 || chord.hypot() < 1e-12 {
                    out.line_to(p);
                } else {
                    let side = Vec2::new(chord.y, -chord.x) / chord.hypot();
                    arc_through(&mut out, at, at.midpoint(p) + side * bow, p, 0.0, 1.0);
                }
            }
            "EllipticalArcTo" => {
                arc_through(&mut out, at, pt("A", "B"), p, v("C"), v("D"));
            }
            "CubBezTo" => out.curve_to(pt("A", "B"), pt("C", "D"), p),
            "QuadBezTo" => out.quad_to(pt("A", "B"), p),
            "Ellipse" => {
                let (a, b) = (pt("A", "B") - p, pt("C", "D") - p);
                let e = Affine::new([a.x, a.y, b.x, b.y, p.x, p.y])
                    * kurbo::Shape::to_path(&kurbo::Circle::new(Point::ZERO, 1.0), 1e-4);
                out.extend(e.elements().iter().copied());
            }
            "InfiniteLine" => {
                // As far as anyone will look.
                let d = pt("A", "B") - p;
                if d.hypot() > 1e-9 {
                    let d = d * (200.0 / d.hypot());
                    out.move_to(p - d);
                    out.line_to(p + d);
                }
            }
            "PolylineTo" => {
                let a = r.cells.get("A").map(|s| arguments(s)).unwrap_or_default();
                if a.len() >= 2 {
                    let sx = if a[0] == 0.0 { w } else { 1.0 };
                    let sy = if a[1] == 0.0 { h } else { 1.0 };
                    for c in a[2..].chunks_exact(2) {
                        out.line_to(Point::new(c[0] * sx, c[1] * sy));
                    }
                }
                out.line_to(p);
            }
            "NURBSTo" => {
                let e = r.cells.get("E").map(|s| arguments(s)).unwrap_or_default();
                if e.len() < 4 {
                    out.line_to(p);
                } else {
                    let sx = if e[2] == 0.0 { w } else { 1.0 };
                    let sy = if e[3] == 0.0 { h } else { 1.0 };
                    let (mut pts, mut ws, mut ks) = (vec![at], vec![v("D")], vec![v("C")]);
                    for c in e[4..].chunks_exact(4) {
                        pts.push(Point::new(c[0] * sx, c[1] * sy));
                        ks.push(c[2]);
                        ws.push(c[3]);
                    }
                    pts.push(p);
                    ws.push(v("B"));
                    ks.push(v("A"));
                    ks.push(e[0]);
                    spline(&mut out, &pts, &ws, &ks, e[1].clamp(1.0, 12.0) as usize);
                }
            }
            "SplineStart" => {
                knots = Some((vec![at, p], vec![v("B"), v("A")], v("C"), v("D").clamp(1.0, 12.0) as usize));
            }
            "SplineKnot" => {
                if let Some((pts, ks, ..)) = &mut knots {
                    pts.push(p);
                    ks.push(v("A"));
                }
            }
            _ => {}
        }
        at = p;
    }
    finish(&mut out, &mut knots);
    // A run that comes back to its start is closed.
    close_runs(&out)
}

fn close_runs(p: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    let mut start: Option<Point> = None;
    let finish = |out: &mut BezPath, start: Option<Point>| {
        if let (Some(a), Some(b)) = (start, current(out)) {
            let many = !matches!(out.elements().last(), Some(kurbo::PathEl::MoveTo(_)));
            if many && (a - b).hypot() < 1e-6 {
                out.close_path();
            }
        }
    };
    for e in p.elements() {
        if let kurbo::PathEl::MoveTo(q) = e {
            finish(&mut out, start);
            start = Some(*q);
        }
        out.push(*e);
    }
    finish(&mut out, start);
    out
}

fn dashes(pattern: i64) -> Vec<f64> {
    let (l, d, h, g) = (6.0, 1.0, 14.0, 3.0);
    match pattern {
        2 => vec![l, g],
        3 | 10 => vec![d, g],
        4 => vec![l, g, d, g],
        5 => vec![l, g, d, g, d, g],
        6 => vec![l, g, l, g, d, g],
        7 => vec![h, 2.0, l, 2.0],
        8 => vec![h, 2.0, l, 2.0, l, 2.0],
        9 => vec![3.0, 2.0],
        11 => vec![3.0, 2.0, 1.0, 2.0],
        12 => vec![3.0, 2.0, 1.0, 2.0, 1.0, 2.0],
        13 => vec![3.0, 2.0, 3.0, 2.0, 1.0, 2.0],
        14 => vec![7.0, 2.0, 3.0, 2.0],
        15 => vec![7.0, 2.0, 3.0, 2.0, 3.0, 2.0],
        16 => vec![11.0, 5.0],
        17 => vec![1.0, 5.0],
        18 => vec![11.0, 5.0, 1.0, 5.0],
        19 => vec![11.0, 5.0, 1.0, 5.0, 1.0, 5.0],
        20 => vec![11.0, 5.0, 11.0, 5.0, 1.0, 5.0],
        21 => vec![27.0, 5.0, 11.0, 5.0],
        22 => vec![27.0, 5.0, 11.0, 5.0, 11.0, 5.0],
        23 => vec![2.0, 2.0],
        _ => Vec::new(),
    }
}

fn arrow(n: i64) -> Arrowhead {
    match n {
        ..=0 => Arrowhead::None,
        1 | 3 | 12 | 24..=30 => Arrowhead::OpenArrow,
        9 | 23 => Arrowhead::Bar,
        10 | 20 | 42 => Arrowhead::Circle,
        11 | 21 => Arrowhead::Square,
        22 => Arrowhead::Diamond,
        _ => Arrowhead::Arrow,
    }
}

fn rgb(c: [u8; 3]) -> Color {
    Color::rgb8(c[0], c[1], c[2])
}

fn mix(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    std::array::from_fn(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round() as u8)
}

struct Draw<'a> {
    book: &'a Book,
    ids: &'a mut IdSource,
    /// mm for an inch of the drawing.
    k: f64,
    hidden: HashSet<String>,
    count: usize,
    lost: usize,
}

impl Draw<'_> {
    fn new(&mut self, kind: ShapeKind) -> Shape {
        self.count += 1;
        let mut s = Shape::new(self.ids.shape(), kind);
        s.fill = Fill::None;
        s.stroke = None;
        s
    }

    fn grouped(&mut self, mut list: Vec<Shape>) -> Option<Shape> {
        if list.len() < 2 {
            return list.pop();
        }
        Some(self.new(ShapeKind::Group { children: list }))
    }

    /// The fill and how opaque it is.
    fn fill(&self, s: &Seen) -> Option<(Fill, f64)> {
        let clear = |n: &str| 1.0 - s.num(Of::Fill, n, 0.0).clamp(0.0, 1.0);
        let fore = s.color(s.cell(Of::Fill, "FillForegnd"), "QuickStyleFillColor", [255, 255, 255]);
        let back = s.color(s.cell(Of::Fill, "FillBkgnd"), "QuickStyleFillColor", [255, 255, 255]);
        if s.num(Of::Fill, "FillGradientEnabled", 0.0) != 0.0 {
            let rows = s.chain(Of::Fill).into_iter().map(|s| &s.stops).find(|r| !r.is_empty());
            let mut stops: Vec<Stop> = rows
                .into_iter()
                .flat_map(|r| r.values())
                .filter(|r| !r.gone)
                .map(|r| {
                    let at = |n: &str| r.cells.get(n).map(String::as_str);
                    let c = s.color(at("GradientStopColor"), "QuickStyleFillColor", fore);
                    let mut stop = Stop::new(
                        at("GradientStopPosition").and_then(number).unwrap_or(0.0).clamp(0.0, 1.0),
                        rgb(c),
                    );
                    let t = at("GradientStopColorTrans").and_then(number).unwrap_or(0.0);
                    stop.opacity = (1.0 - t.clamp(0.0, 1.0)) as f32;
                    stop
                })
                .collect();
            stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
            if stops.len() >= 2 {
                let dir = s.num(Of::Fill, "FillGradientDir", 0.0) as i64;
                let angle = s.num(Of::Fill, "FillGradientAngle", 0.0).to_degrees();
                let mut f = Fountain::two(FountainKind::Linear, Color::BLACK, Color::WHITE, angle);
                if dir > 0 {
                    f.kind = if dir <= 7 { FountainKind::Radial } else { FountainKind::Square };
                    f.angle = 0.0;
                }
                f.stops = stops;
                return Some((Fill::Fountain(f), 1.0));
            }
        }
        let pattern = s.cell(Of::Fill, "FillPattern").map_or(1, |v| number(v).unwrap_or(1.0) as i64);
        let (a, b) = (clear("FillForegndTrans"), clear("FillBkgndTrans"));
        let blend = |kind, angle: f64, from: [u8; 3], to: [u8; 3], fa: f64, ta: f64| {
            let mut f = Fountain::two(kind, rgb(from), rgb(to), angle);
            f.stops[0].opacity = fa as f32;
            f.stops[1].opacity = ta as f32;
            f
        };
        Some(match pattern {
            ..=0 => return None,
            1 => (Fill::Solid(rgb(fore)), a),
            // Hatches: the colour they give from afar.
            2..=24 => (Fill::Solid(rgb(mix(back, fore, 0.25))), a.max(b)),
            25..=34 => {
                // The way from the first colour to the second.
                let angle = match pattern {
                    25 | 26 => 0.0,
                    27 => 180.0,
                    28 | 29 => 270.0,
                    30 => 90.0,
                    31 => 315.0,
                    32 => 45.0,
                    33 => 225.0,
                    _ => 135.0,
                };
                let mut f = blend(FountainKind::Linear, angle, fore, back, a, b);
                f.bilinear = matches!(pattern, 26 | 29);
                (Fill::Fountain(f), 1.0)
            }
            35 => (Fill::Fountain(blend(FountainKind::Square, 0.0, fore, back, a, b)), 1.0),
            36..=40 => {
                let mut f = blend(FountainKind::Radial, 0.0, fore, back, a, b);
                f.offset = match pattern {
                    36 => Point::new(-1.0, 1.0),
                    37 => Point::new(1.0, 1.0),
                    38 => Point::new(-1.0, -1.0),
                    39 => Point::new(1.0, -1.0),
                    _ => Point::ZERO,
                };
                (Fill::Fountain(f), 1.0)
            }
            _ => (Fill::Solid(rgb(fore)), a),
        })
    }

    fn stroke(&self, s: &Seen) -> Option<(Stroke, f64)> {
        let pattern = s.cell(Of::Line, "LinePattern").map_or(1, |v| number(v).unwrap_or(1.0) as i64);
        if pattern <= 0 {
            return None;
        }
        // Lines keep their width whatever the drawing's scale.
        let width = s.num(Of::Line, "LineWeight", 0.01).clamp(0.0, 40.0) * 25.4;
        let cap = match s.num(Of::Line, "LineCap", 0.0) as i64 {
            1 => LineCap::Butt,
            2 => LineCap::Square,
            _ => LineCap::Round,
        };
        let c = s.color(s.cell(Of::Line, "LineColor"), "QuickStyleLineColor", [0, 0, 0]);
        let stroke = Stroke {
            width: if width > 0.0 { width } else { Stroke::HAIRLINE },
            color: rgb(c),
            dash: dashes(pattern),
            cap: if pattern > 1 { LineCap::Butt } else { cap },
            join: if cap == LineCap::Round { LineJoin::Round } else { LineJoin::Miter },
            start_arrow: arrow(s.num(Of::Line, "BeginArrow", 0.0) as i64),
            end_arrow: arrow(s.num(Of::Line, "EndArrow", 0.0) as i64),
            ..Default::default()
        };
        Some((stroke, 1.0 - s.num(Of::Line, "LineColorTrans", 0.0).clamp(0.0, 1.0)))
    }

    fn outline(&mut self, s: &Seen, t: Affine, w: f64, h: f64, out: &mut Vec<Shape>) {
        let (mut both, mut filled, mut lined) = (BezPath::new(), BezPath::new(), BezPath::new());
        let round = s.num(Of::Line, "Rounding", 0.0) * t.determinant().abs().sqrt();
        for g in s.geoms() {
            let on = |n: &str| g.cells.get(n).and_then(|v| number(v)).unwrap_or(0.0) != 0.0;
            if on("NoShow") {
                continue;
            }
            let mut p = t * curve(&g, w, h);
            if round > 1e-9 && p.is_finite() {
                p = tracedraw_core::outline_fx::round_corners(&p, round, 180.0, Default::default());
            }
            if !p.is_finite() || p.elements().len() < 2 {
                continue;
            }
            // Open runs are not filled.
            let open = !p.elements().iter().any(|e| matches!(e, kurbo::PathEl::ClosePath));
            let to = match (on("NoFill") || open, on("NoLine")) {
                (true, true) => continue,
                (true, false) => &mut lined,
                (false, true) => &mut filled,
                (false, false) => &mut both,
            };
            to.extend(p.elements().iter().copied());
        }
        let fill = self.fill(s);
        let line = self.stroke(s);
        if both.is_empty() && filled.is_empty() && lined.is_empty() {
            return;
        }
        let mut put = |this: &mut Self, path: &BezPath, fill: Option<(Fill, f64)>, line: Option<(Stroke, f64)>| {
            if path.is_empty() || (fill.is_none() && line.is_none()) {
                return;
            }
            let closed = path.elements().iter().any(|e| matches!(e, kurbo::PathEl::ClosePath));
            let parts = match (fill, line) {
                (Some(f), Some(l)) if (f.1 - l.1).abs() > 1e-3 => vec![(Some(f), None), (None, Some(l))],
                both => vec![both],
            };
            for (f, l) in parts {
                let mut o = this.new(ShapeKind::Path { path: path.clone(), closed });
                o.opacity = f.as_ref().map(|f| f.1).or(l.as_ref().map(|l| l.1)).unwrap_or(1.0);
                o.fill = f.map_or(Fill::None, |f| f.0);
                o.stroke = l.map(|l| l.0);
                if o.opacity > 0.0 {
                    out.push(o);
                }
            }
        };
        put(self, &filled, fill.clone(), None);
        put(self, &both, fill, line.clone());
        put(self, &lined, None, line);
    }

    fn picture(&mut self, s: &Seen, t: Affine, w: f64, h: f64, out: &mut Vec<Shape>) {
        let Some((kind, bytes)) = s.s.picture.as_ref().or(s.m.and_then(|m| m.picture.as_ref())) else {
            return;
        };
        let at = Point::new(s.num(Of::Shape, "ImgOffsetX", 0.0), s.num(Of::Shape, "ImgOffsetY", 0.0));
        let (iw, ih) = (s.num(Of::Shape, "ImgWidth", w), s.num(Of::Shape, "ImgHeight", h));
        let (iw, ih) = (if iw.abs() > 1e-9 { iw } else { w }, if ih.abs() > 1e-9 { ih } else { h });
        let box_ = Rect::from_origin_size(at, (iw, ih));
        let Some(mut pic) = self.decoded(kind, bytes, box_) else {
            self.lost += 1;
            return;
        };
        pic.transform_by(t);
        // Cropped: what lies past the shape's box does not show.
        let e = 1e-3 * (w.abs() + h.abs());
        if at.x < -e || at.y < -e || at.x + iw > w + e || at.y + ih > h + e {
            let path = t * kurbo::Shape::to_path(&Rect::new(0.0, 0.0, w, h).abs(), 0.01);
            let frame = self.new(ShapeKind::Path { path, closed: true });
            pic = self.new(ShapeKind::ClipFrame { frame: Box::new(frame), contents: vec![pic] });
        }
        out.push(pic);
    }

    /// A picture's bytes as an object filling `r`.
    fn decoded(&mut self, kind: &str, bytes: &[u8], r: Rect) -> Option<Shape> {
        if crate::emf::is_emf(bytes) || crate::emf::is_wmf(bytes) || matches!(kind, "emf" | "wmf") {
            let i = crate::emf::parse(bytes, self.ids).ok()?;
            let mut g = self.grouped(i.shapes)?;
            let k = Affine::translate(r.origin().to_vec2())
                * Affine::scale_non_uniform(r.width() / i.size.width, r.height() / i.size.height);
            g.transform_by(k);
            return Some(g);
        }
        let img = crate::visio::raster(bytes)?;
        let (w, h) = img.dimensions();
        let png = crate::svg::encode_png(w, h, img.as_raw());
        if png.is_empty() {
            return None;
        }
        Some(self.new(ShapeKind::Bitmap {
            rect: r,
            width_px: w,
            height_px: h,
            png: png.into(),
            fx: None,
        }))
    }

    fn text(&mut self, s: &Seen, t: Affine, turn: f64, w: f64, h: f64, out: &mut Vec<Shape>) {
        let Some(runs) = s.s.text.as_ref().or(s.m.and_then(|m| m.text.as_ref())) else {
            return;
        };
        if s.num(Of::Shape, "HideText", 0.0) != 0.0 {
            return;
        }
        let mut spans: Vec<TextSpan> = Vec::new();
        let ch = |r: &Run, n: &str| s.row_cell(|s| &s.chars, r.chars, n);
        for r in runs {
            let text: String = r.text.chars().filter(|c| *c != '\r' && *c != '\u{fffc}').collect();
            let text = text.replace(['\u{2028}', '\u{b}'], "\n");
            if text.is_empty() {
                continue;
            }
            let family = match ch(r, "Font") {
                Some(f) if f.eq_ignore_ascii_case("themed") => self.book.theme_font.clone(),
                Some(f) => match f.trim().parse::<u32>() {
                    Ok(n) => self.book.fonts.get(&n).cloned(),
                    Err(_) => Some(f.to_string()),
                },
                None => None,
            }
            .filter(|f| !f.is_empty())
            .unwrap_or_else(|| "Arial".into());
            let size = ch(r, "Size").and_then(number).unwrap_or(12.0 / 72.0) * 72.0;
            let mut span = TextSpan::new(text, family, size.clamp(0.5, 5000.0));
            let style = ch(r, "Style").and_then(number).unwrap_or(0.0) as u32;
            span.bold = style & 1 != 0;
            span.italic = style & 2 != 0;
            if style & 4 != 0 {
                span.underline = tracedraw_core::document::LineStyle::SingleThin;
            }
            if ch(r, "Case").and_then(number) == Some(1.0) {
                span.text = span.text.to_uppercase();
            }
            let c = s.color(ch(r, "Color"), "QuickStyleFontColor", [0, 0, 0]);
            span.fill = (c != [0, 0, 0]).then(|| Fill::Solid(rgb(c)));
            spans.push(span);
        }
        // The mark every Visio text ends with.
        while let Some(l) = spans.last_mut() {
            if l.text.ends_with('\n') {
                l.text.pop();
            }
            if !l.text.is_empty() {
                break;
            }
            spans.pop();
        }
        if !spans.iter().any(|s| !s.text.trim().is_empty()) {
            return;
        }
        let pa = |n: &str| s.row_cell(|s| &s.paras, runs[0].para, n).and_then(number);
        let tb = |n: &str| s.num(Of::Text, n, 0.0).max(0.0) * 25.4;
        let k = self.k;
        let tw = s.num(Of::Shape, "TxtWidth", w).abs();
        let th = s.num(Of::Shape, "TxtHeight", h).abs();
        let (px, py) = (s.num(Of::Shape, "TxtPinX", w / 2.0), s.num(Of::Shape, "TxtPinY", h / 2.0));
        let lx = s.num(Of::Shape, "TxtLocPinX", tw / 2.0);
        let ly = s.num(Of::Shape, "TxtLocPinY", th / 2.0);
        let turn = turn + s.num(Of::Shape, "TxtAngle", 0.0);
        let pin = t * Point::new(px, py);
        // The box round its pin, in mm, less its margins.
        let (x0, x1) = (-lx * k + tb("LeftMargin"), (tw - lx) * k - tb("RightMargin"));
        let (y0, y1) = (-ly * k + tb("BottomMargin"), (th - ly) * k - tb("TopMargin"));
        let largest = spans.iter().map(|s| s.size_pt).fold(1.0, f64::max) * 25.4 / 72.0;
        let align = match pa("HorzAlign").unwrap_or(1.0) as i64 {
            0 => TextAlign::Left,
            2 => TextAlign::Right,
            3 | 4 => TextAlign::Justify,
            _ => TextAlign::Center,
        };
        // As wide as its widest letters ask for, when the box is not.
        let need = spans.iter().map(|s| s.text.split('\n').map(|l| l.chars().count()).max().unwrap_or(0) as f64 * s.size_pt * 0.5).fold(0.0, f64::max) * 25.4 / 72.0;
        let mut b = (x0, x1);
        if b.1 - b.0 < largest * 1.2 {
            let (mid, half) = ((x0 + x1) / 2.0, need.max(largest) * 0.75);
            b = match align {
                TextAlign::Left => (x0, x0 + 2.0 * half),
                TextAlign::Right => (x1 - 2.0 * half, x1),
                _ => (mid - half, mid + half),
            };
        }
        let wide = b.1 - b.0;
        // Lines the text takes, about; Visio's lines are 1.2 of the size.
        let spacing = match pa("SpLine").unwrap_or(-1.2) {
            v if v < 0.0 => -v * largest,
            v if v > 0.0 => v * 25.4,
            _ => 1.2 * largest,
        };
        let whole: String = spans.iter().map(|s| s.text.as_str()).collect();
        let rows = lines(&whole, wide / (largest * 0.5));
        let tall = rows * spacing;
        let top = match s.num(Of::Text, "VerticalAlign", 1.0) as i64 {
            0 => y1,
            2 => y0 + tall,
            _ => (y0 + y1 + tall) / 2.0,
        };
        let para = ParagraphStyle {
            leading_pct: (spacing / largest * 100.0).clamp(20.0, 1000.0),
            leading_from_size: true,
            space_before: pa("SpBefore").unwrap_or(0.0).clamp(0.0, 100.0) * 25.4,
            space_after: pa("SpAfter").unwrap_or(0.0).clamp(0.0, 100.0) * 25.4,
            ..Default::default()
        };
        // Room below for letters wider than thought: a frame hides what
        // does not fit.
        let most = (lines(&whole, wide / (largest * 0.65)) + 1.0) * spacing;
        let tall = most.max(top - y0).max(largest) + 0.2 * largest;
        let mut o = self.new(ShapeKind::Text {
            spans,
            origin: Point::new(b.0, top - tall),
            frame: Some(Size::new(wide, tall)),
            align,
            para,
            on_path: None,
        });
        o.fill = Fill::Solid(Color::BLACK);
        o.transform = Affine::translate(pin.to_vec2()) * Affine::rotate(turn);
        out.push(o);
    }

    /// `up`: the group's matrix, in mm, `turn` its turn as seen and
    /// `inside` the master its parts belong to.
    fn sheet(
        &mut self,
        s: &Sheet,
        up: Affine,
        turn: f64,
        inside: Option<u32>,
        depth: usize,
        out: &mut Vec<Shape>,
    ) {
        if depth > DEEPEST || self.count > MOST || s.guide {
            return;
        }
        let master = s.master.or(inside);
        let m = master.and_then(|m| self.book.masters.get(&m)).and_then(|list| {
            match (s.part, s.master) {
                (Some(p), _) => find(list, p, 0),
                (None, Some(_)) => list.first(),
                _ => None,
            }
        });
        let seen = Seen { book: self.book, s, m };
        if seen.cell(Of::Shape, "LayerMember").is_some_and(|l| {
            l.split(';').all(|l| self.hidden.contains(l.trim()))
        }) {
            return;
        }
        let v = |n: &str, or: f64| seen.num(Of::Shape, n, or);
        let (w, h) = (v("Width", 0.0), v("Height", 0.0));
        let angle = v("Angle", 0.0);
        let (fx, fy) = (v("FlipX", 0.0) != 0.0, v("FlipY", 0.0) != 0.0);
        let t = up
            * Affine::translate((v("PinX", 0.0), v("PinY", 0.0)))
            * Affine::rotate(angle)
            * Affine::scale_non_uniform(if fx { -1.0 } else { 1.0 }, if fy { -1.0 } else { 1.0 })
            * Affine::translate((-v("LocPinX", w / 2.0), -v("LocPinY", h / 2.0)));
        if !t.is_finite() {
            return;
        }
        let turn = turn + if up.determinant() < 0.0 { -angle } else { angle };
        let mut list = Vec::new();
        self.outline(&seen, t, w, h, &mut list);
        self.picture(&seen, t, w, h, &mut list);
        // A copy without parts of its own shows its master's.
        let (parts, inside) = match m {
            Some(m) if s.children.is_empty() => (&m.children, None),
            _ => (&s.children, master),
        };
        for c in parts {
            self.sheet(c, t, turn, inside, depth + 1, &mut list);
        }
        self.text(&seen, t, turn, w, h, &mut list);
        out.extend(self.grouped(list));
    }

    fn page(&mut self, p: &Page, out: &mut Vec<Shape>) {
        self.hidden = p
            .sheet
            .layers
            .iter()
            .filter(|(_, r)| r.cells.get("Visible").and_then(|v| number(v)) == Some(0.0))
            .map(|(i, _)| i.to_string())
            .collect();
        for s in &p.shapes {
            self.sheet(s, Affine::scale(self.k), 0.0, None, 0, out);
        }
    }
}

fn find(list: &[Sheet], id: u32, depth: usize) -> Option<&Sheet> {
    if depth > DEEPEST {
        return None;
    }
    list.iter().find_map(|s| if s.id == id { Some(s) } else { find(&s.children, id, depth + 1) })
}

/// A raster picture of any kind the image reader knows.
fn raster(bytes: &[u8]) -> Option<image::RgbaImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1 << 30);
    r.limits(limits);
    Some(r.decode().ok()?.to_rgba8())
}

/// Every drawn page, in order.
fn draw(book: &Book, ids: &mut IdSource) -> Result<Vec<Imported>, String> {
    let mut pages = Vec::new();
    let front: Vec<&Page> = book.pages.iter().filter(|p| !p.background).collect();
    let front = if front.is_empty() { book.pages.iter().collect() } else { front };
    for p in front {
        let v = |n: &str, or: f64| p.sheet.cells.get(n).and_then(|v| number(v)).unwrap_or(or);
        let scale = v("PageScale", 1.0) / v("DrawingScale", 1.0);
        let scale = if scale.is_finite() && scale > 1e-9 { scale } else { 1.0 };
        let k = 25.4 * scale;
        let size = Size::new(
            (v("PageWidth", 8.5) * k).clamp(1.0, 50_000.0),
            (v("PageHeight", 11.0) * k).clamp(1.0, 50_000.0),
        );
        let mut d = Draw { book, ids, k, hidden: HashSet::new(), count: 0, lost: 0 };
        let mut shapes = Vec::new();
        // The backgrounds, the farthest first.
        let mut behind = Vec::new();
        let mut next = p.back;
        while let Some(b) = next.and_then(|n| book.pages.iter().find(|p| p.id == n)) {
            if behind.len() > 20 || b.id == p.id {
                break;
            }
            behind.push(b);
            next = b.back;
        }
        for b in behind.iter().rev() {
            d.page(b, &mut shapes);
        }
        d.page(p, &mut shapes);
        let mut warnings = book.warnings.clone();
        if d.lost > 0 {
            warnings.push(format!("{} picture(s) of a kind not read were left out", d.lost));
        }
        shapes.retain(|s| s.bounds().is_finite());
        pages.push(Imported { shapes, size, warnings });
    }
    if pages.iter().all(|p| p.shapes.is_empty()) {
        return Err("nothing drawn in the file".into());
    }
    Ok(pages)
}

// ----- XML -------------------------------------------------------------------

type Node<'a, 'i> = roxmltree::Node<'a, 'i>;

fn kids<'a, 'i>(n: Node<'a, 'i>, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
    n.children().filter(move |c| c.is_element() && c.tag_name().name() == name)
}

fn id_of(n: Node, name: &str) -> Option<u32> {
    n.attribute(name).and_then(|v| v.trim().parse().ok())
}

fn cells(n: Node) -> Cells {
    kids(n, "Cell")
        .filter_map(|c| Some((c.attribute("N")?.to_string(), c.attribute("V").unwrap_or("").to_string())))
        .collect()
}

/// `.vdx`: a value is an element with its name.
fn leaves(n: Node) -> Cells {
    n.children()
        .filter(|c| c.is_element() && !c.children().any(|c| c.is_element()))
        .map(|c| (c.tag_name().name().to_string(), c.text().unwrap_or("").to_string()))
        .collect()
}

fn runs(n: Node) -> Vec<Run> {
    fn walk(n: Node, chars: &mut u32, para: &mut u32, out: &mut Vec<Run>, depth: usize) {
        for c in n.children() {
            if c.is_text() {
                let text = c.text().unwrap_or("").to_string();
                out.push(Run { text, chars: *chars, para: *para });
            } else {
                match c.tag_name().name() {
                    "cp" => *chars = id_of(c, "IX").unwrap_or(0),
                    "pp" => *para = id_of(c, "IX").unwrap_or(0),
                    _ if depth < 8 => walk(c, chars, para, out, depth + 1),
                    _ => {}
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(n, &mut 0, &mut 0, &mut out, 0);
    out
}

/// A `Shape`, `StyleSheet` or `PageSheet` of either XML kind. `parts`
/// gives the bytes a relation names.
fn sheet(n: Node, parts: &dyn Fn(&str) -> Option<Vec<u8>>, depth: usize) -> Sheet {
    let mut s = Sheet {
        id: id_of(n, "ID").unwrap_or(u32::MAX),
        guide: n.attribute("Type") == Some("Guide"),
        cells: cells(n),
        master: id_of(n, "Master"),
        part: id_of(n, "MasterShape"),
        line: id_of(n, "LineStyle"),
        fill: id_of(n, "FillStyle"),
        letters: id_of(n, "TextStyle"),
        ..Default::default()
    };
    for (at, c) in n.children().filter(|c| c.is_element()).enumerate() {
        let ix = id_of(c, "IX");
        let row = |c: Node, cells: Cells, kind: &str| Row {
            kind: kind.into(),
            gone: c.attribute("Del") == Some("1"),
            cells,
        };
        match c.tag_name().name() {
            "Cell" | "Trigger" => {}
            "Section" => {
                let rows = || -> Rows {
                    kids(c, "Row")
                        .enumerate()
                        .map(|(i, r)| {
                            (id_of(r, "IX").unwrap_or(i as u32), row(r, cells(r), r.attribute("T").unwrap_or("")))
                        })
                        .collect()
                };
                match c.attribute("N").unwrap_or("") {
                    "Geometry" if c.attribute("Del") != Some("1") => {
                        s.geoms.insert(ix.unwrap_or(0), Geom { cells: cells(c), rows: rows() });
                    }
                    "Geometry" => {
                        let g = s.geoms.entry(ix.unwrap_or(0)).or_default();
                        g.cells.insert("NoShow".into(), "1".into());
                    }
                    "Character" => s.chars = rows(),
                    "Paragraph" => s.paras = rows(),
                    "FillGradient" => s.stops = rows(),
                    "Layer" => s.layers = rows(),
                    _ => {}
                }
            }
            "Geom" => {
                let mut g = Geom { cells: leaves(c), rows: Rows::new() };
                if c.attribute("Del") == Some("1") {
                    g.cells.insert("NoShow".into(), "1".into());
                }
                for (i, r) in c.children().filter(|r| r.is_element() && r.attribute("IX").is_some()).enumerate() {
                    let i = id_of(r, "IX").unwrap_or(i as u32);
                    g.rows.insert(i, row(r, leaves(r), r.tag_name().name()));
                }
                s.geoms.insert(ix.unwrap_or(at as u32), g);
            }
            "Char" => {
                s.chars.insert(ix.unwrap_or(0), row(c, leaves(c), ""));
            }
            "Para" => {
                s.paras.insert(ix.unwrap_or(0), row(c, leaves(c), ""));
            }
            "Layer" => {
                s.layers.insert(ix.unwrap_or(0), row(c, leaves(c), ""));
            }
            "Text" => s.text = Some(runs(c)),
            "Shapes" if depth < DEEPEST => {
                s.children = kids(c, "Shape").map(|c| sheet(c, parts, depth + 1)).collect();
            }
            "ForeignData" => {
                let kind = c
                    .attribute("CompressionType")
                    .or(c.attribute("ForeignType"))
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let kind = match kind.as_str() {
                    "enhmetafile" => "emf",
                    "metafile" => "wmf",
                    k => k,
                };
                let rel = kids(c, "Rel").next().and_then(|r| {
                    r.attributes().find(|a| a.name() == "id").map(|a| a.value().to_string())
                });
                let bytes = match rel {
                    Some(r) => parts(&r),
                    None => {
                        use base64::Engine as _;
                        let t: String =
                            c.text().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
                        base64::engine::general_purpose::STANDARD.decode(t).ok()
                    }
                };
                // Kept even when it cannot be read, to be told of.
                s.picture = Some((kind.into(), std::sync::Arc::new(bytes.unwrap_or_default())));
            }
            // The groups of `.vdx`: XForm, Line, Fill, TextBlock…
            _ if c.tag_name().namespace().is_some_and(|n| n.contains("2003")) => {
                s.cells.extend(leaves(c));
            }
            _ => {}
        }
    }
    s
}

fn xml(b: &[u8]) -> Result<String, String> {
    let text = match b {
        [0xff, 0xfe, ..] => encoding_rs::UTF_16LE.decode(b).0,
        [0xfe, 0xff, ..] => encoding_rs::UTF_16BE.decode(b).0,
        _ => encoding_rs::UTF_8.decode(b).0,
    };
    Ok(text.into_owned())
}

fn tree(text: &str) -> Result<roxmltree::Document<'_>, String> {
    let o = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: 20_000_000, ..Default::default() };
    roxmltree::Document::parse_with_options(text, o).map_err(|e| e.to_string())
}

/// What a document's root holds: styles, colours and fonts.
fn read_root(n: Node, book: &mut Book) {
    for c in n.children().filter(|c| c.is_element()) {
        match c.tag_name().name() {
            "Colors" => {
                let mut list = COLORS.to_vec();
                for e in kids(c, "ColorEntry") {
                    let (Some(i), Some(v)) =
                        (id_of(e, "IX"), e.attribute("RGB").and_then(hex_color))
                    else {
                        continue;
                    };
                    let i = i as usize;
                    if i < 4096 {
                        if list.len() <= i {
                            list.resize(i + 1, [0, 0, 0]);
                        }
                        list[i] = v;
                    }
                }
                book.colors = list;
            }
            "FaceNames" => {
                for e in kids(c, "FaceName") {
                    if let (Some(i), Some(name)) =
                        (id_of(e, "ID"), e.attribute("NameU").or(e.attribute("Name")))
                    {
                        book.fonts.insert(i, name.into());
                    }
                }
            }
            "Fonts" => {
                for e in kids(c, "FontEntry") {
                    if let (Some(i), Some(name)) = (id_of(e, "ID"), e.attribute("Name")) {
                        book.fonts.insert(i, name.into());
                    }
                }
            }
            "StyleSheets" => {
                for e in kids(c, "StyleSheet") {
                    let s = sheet(e, &|_| None, DEEPEST);
                    book.styles.insert(s.id, s);
                }
            }
            _ => {}
        }
    }
}

fn page_head(n: Node) -> Page {
    Page {
        id: id_of(n, "ID").unwrap_or(u32::MAX),
        background: n.attribute("Background").is_some_and(|v| v == "1" || v == "true"),
        back: id_of(n, "BackPage"),
        sheet: kids(n, "PageSheet").next().map(|s| sheet(s, &|_| None, DEEPEST)).unwrap_or_default(),
        shapes: Vec::new(),
    }
}

fn read_vdx(text: &str) -> Result<Book, String> {
    let t = tree(text)?;
    let root = t.root_element();
    let mut book = Book::default();
    read_root(root, &mut book);
    let shapes = |n: Node| -> Vec<Sheet> {
        kids(n, "Shapes")
            .flat_map(|s| kids(s, "Shape"))
            .map(|s| sheet(s, &|_| None, 0))
            .collect()
    };
    for m in kids(root, "Masters").flat_map(|m| kids(m, "Master")) {
        book.masters.insert(id_of(m, "ID").unwrap_or(u32::MAX), shapes(m));
    }
    for p in kids(root, "Pages").flat_map(|m| kids(m, "Page")) {
        let mut page = page_head(p);
        page.shapes = shapes(p);
        book.pages.push(page);
    }
    Ok(book)
}

struct Parts<'a> {
    zip: std::cell::RefCell<zip::ZipArchive<std::io::Cursor<&'a [u8]>>>,
}

impl Parts<'_> {
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        use std::io::Read as _;
        let mut zip = self.zip.borrow_mut();
        let name = name.trim_start_matches('/');
        let real = zip
            .file_names()
            .flatten()
            .find(|n| n.replace('\\', "/").eq_ignore_ascii_case(name))?
            .into_owned();
        let mut out = Vec::new();
        zip.by_name(&real).ok()?.take(LARGEST).read_to_end(&mut out).ok()?;
        Some(out)
    }

    /// The parts `name` names: id, kind and path.
    fn links(&self, name: &str) -> Vec<(String, String, String)> {
        let (dir, file) = name.rsplit_once('/').unwrap_or(("", name));
        let Some(b) = self.get(&format!("{dir}/_rels/{file}.rels")) else {
            return Vec::new();
        };
        let Ok(text) = xml(&b) else { return Vec::new() };
        let Ok(t) = tree(&text) else { return Vec::new() };
        kids(t.root_element(), "Relationship")
            .filter(|r| r.attribute("TargetMode") != Some("External"))
            .filter_map(|r| {
                let target = r.attribute("Target")?;
                let mut path: Vec<&str> = if target.starts_with('/') {
                    Vec::new()
                } else {
                    dir.split('/').filter(|p| !p.is_empty()).collect()
                };
                for p in target.split('/') {
                    match p {
                        "" | "." => {}
                        ".." => {
                            path.pop();
                        }
                        p => path.push(p),
                    }
                }
                let kind = r.attribute("Type").unwrap_or("").rsplit('/').next().unwrap_or("");
                Some((r.attribute("Id")?.to_string(), kind.to_string(), path.join("/")))
            })
            .collect()
    }

    fn shapes(&self, name: &str) -> Vec<Sheet> {
        let Some(text) = self.get(name).and_then(|b| xml(&b).ok()) else {
            return Vec::new();
        };
        let Ok(t) = tree(&text) else { return Vec::new() };
        let links = self.links(name);
        let part = |id: &str| links.iter().find(|l| l.0 == id).and_then(|l| self.get(&l.2));
        kids(t.root_element(), "Shapes")
            .flat_map(|s| kids(s, "Shape"))
            .map(|s| sheet(s, &part, 0))
            .collect()
    }
}

fn read_theme(text: &str, book: &mut Book) {
    let Ok(t) = tree(text) else { return };
    let color = |n: Node| -> Option<[u8; 3]> {
        n.descendants().find_map(|c| match c.tag_name().name() {
            "srgbClr" => c.attribute("val").and_then(hex_color),
            "sysClr" => c.attribute("lastClr").and_then(hex_color),
            _ => None,
        })
    };
    let mut varied = 0;
    for n in t.descendants().filter(|n| n.is_element()) {
        let at = match n.tag_name().name() {
            "dk1" => Some(0),
            "lt1" => Some(1),
            "accent1" => Some(2),
            "accent2" => Some(3),
            "accent3" => Some(4),
            "accent4" => Some(5),
            "accent5" => Some(6),
            "accent6" => Some(7),
            "bkgnd" => Some(8),
            "variationClrScheme" => {
                varied += 1;
                None
            }
            v if varied == 1 && v.starts_with("varColor") => {
                v[8..].parse::<u32>().ok().filter(|v| (1..8).contains(v)).map(|v| 99 + v)
            }
            "minorFont" => {
                if book.theme_font.is_none() {
                    book.theme_font = kids(n, "latin")
                        .next()
                        .and_then(|l| l.attribute("typeface"))
                        .map(str::to_string);
                }
                None
            }
            _ => None,
        };
        if let (Some(at), Some(c)) = (at, color(n)) {
            book.theme.entry(at).or_insert(c);
            if at >= 100 {
                book.theme.entry(at + 100).or_insert(c);
            }
        }
    }
}

fn read_vsdx(b: &[u8]) -> Result<Book, String> {
    let zip = zip::ZipArchive::new(std::io::Cursor::new(b)).map_err(|e| e.to_string())?;
    let p = Parts { zip: std::cell::RefCell::new(zip) };
    let root = "visio/document.xml";
    let text = xml(&p.get(root).ok_or("not a Visio file")?)?;
    let mut book = Book::default();
    {
        let t = tree(&text)?;
        read_root(t.root_element(), &mut book);
    }
    for (_, kind, path) in p.links(root) {
        let Some(text) = p.get(&path).and_then(|b| xml(&b).ok()) else {
            continue;
        };
        if kind == "theme" {
            read_theme(&text, &mut book);
            continue;
        }
        if !matches!(kind.as_str(), "pages" | "masters") {
            continue;
        }
        let Ok(t) = tree(&text) else { continue };
        let links = p.links(&path);
        for n in t.root_element().children().filter(|n| n.is_element()) {
            let rel = kids(n, "Rel")
                .next()
                .and_then(|r| r.attributes().find(|a| a.name() == "id"))
                .and_then(|a| links.iter().find(|l| l.0 == a.value()));
            let shapes = rel.map(|l| p.shapes(&l.2)).unwrap_or_default();
            if kind == "masters" {
                book.masters.insert(id_of(n, "ID").unwrap_or(u32::MAX), shapes);
            } else {
                let mut page = page_head(n);
                page.shapes = shapes;
                book.pages.push(page);
            }
        }
    }
    // A stencil has no pages: its masters are drawn, one on each.
    if book.pages.is_empty() {
        stencil_pages(&mut book);
    }
    Ok(book)
}

pub(crate) fn stencil_pages(book: &mut Book) {
    let mut at: Vec<u32> = book.masters.keys().copied().collect();
    at.sort_unstable();
    for m in at {
        let shapes = book.masters[&m].clone();
        book.pages.push(Page { id: m, shapes, ..Default::default() });
    }
}

/// The extensions of Visio's drawings, stencils and templates.
pub const EXTENSIONS: &[&str] =
    &["vsd", "vss", "vst", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "vdx", "vsx", "vtx"];

/// True for a file of Visio, of any of its kinds.
pub fn is_visio(b: &[u8]) -> bool {
    if b.starts_with(b"PK") {
        return zip::ZipArchive::new(std::io::Cursor::new(b))
            .is_ok_and(|z| z.file_names().flatten().any(|n| n.eq_ignore_ascii_case("visio/document.xml")));
    }
    if crate::visio_bin::stream(b).is_some() {
        return true;
    }
    let head = xml(&b[..b.len().min(4096)]).unwrap_or_default();
    head.contains("<VisioDocument")
}

/// The pages of a Visio file, each with its size.
pub fn parse_pages(b: &[u8], ids: &mut IdSource) -> Result<Vec<Imported>, String> {
    // Deep groups are read by recursion: room of their own.
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .name("visio".into())
            .stack_size(32 << 20)
            .spawn_scoped(s, || {
                let book = if b.starts_with(b"PK") {
                    read_vsdx(b)?
                } else if let Some(v) = crate::visio_bin::stream(b) {
                    crate::visio_bin::read(&v)?
                } else {
                    let text = xml(b)?;
                    if !text.contains("<VisioDocument") {
                        return Err("not a Visio file".into());
                    }
                    read_vdx(&text)?
                };
                draw(&book, ids)
            })
            .map_err(|e| e.to_string())?
            .join()
            .unwrap_or_else(|_| Err("the file could not be read".into()))
    })
}

/// A Visio file as one drawing: its pages side by side.
pub fn parse(b: &[u8], ids: &mut IdSource) -> Result<Imported, String> {
    let pages = parse_pages(b, ids)?;
    let mut all = Imported { shapes: Vec::new(), size: Size::ZERO, warnings: Vec::new() };
    for p in pages {
        let x = if all.size.width > 0.0 { all.size.width + 10.0 } else { 0.0 };
        for mut s in p.shapes {
            s.transform_by(Affine::translate((x, 0.0)));
            all.shapes.push(s);
        }
        all.size = Size::new((x + p.size.width).min(50_000.0), all.size.height.max(p.size.height));
        all.warnings.extend(p.warnings);
    }
    all.warnings.dedup();
    Ok(all)
}

/// How many lines the text breaks into at its spaces, `wide` letters to
/// a line.
fn lines(text: &str, wide: f64) -> f64 {
    text.split('\n')
        .map(|line| {
            let (mut rows, mut at) = (1.0, 0.0);
            for word in line.split(' ') {
                let n = word.chars().count() as f64;
                if at > 0.0 && at + n > wide {
                    rows += 1.0;
                    at = 0.0;
                }
                if n > wide {
                    rows += (n / wide).ceil() - 1.0;
                }
                at += n + 1.0;
            }
            rows
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vdx(shapes: &str) -> String {
        format!(
            r##"<?xml version="1.0"?><VisioDocument xmlns="http://schemas.microsoft.com/visio/2003/core">
            <Colors><ColorEntry IX="0" RGB="#000000"/><ColorEntry IX="2" RGB="#FF0000"/></Colors>
            <StyleSheets><StyleSheet ID="0"><Fill><FillForegnd>2</FillForegnd><FillPattern>1</FillPattern></Fill>
            <Line><LineWeight>0.1</LineWeight><LineColor>#0000FF</LineColor><LinePattern>1</LinePattern></Line></StyleSheet></StyleSheets>
            <Masters><Master ID="7"><Shapes><Shape ID="5"><XForm><PinX>1</PinX><PinY>1</PinY><Width>2</Width><Height>1</Height>
            <LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm><Geom IX="0"><MoveTo IX="1"><X F="Width*0">0</X><Y>0</Y></MoveTo>
            <LineTo IX="2"><X F="Width*1">2</X><Y>0</Y></LineTo><LineTo IX="3"><X F="Width*1">2</X><Y F="Height*1">1</Y></LineTo>
            <LineTo IX="4"><X>0</X><Y>0</Y></LineTo></Geom></Shape></Shapes></Master></Masters>
            <Pages><Page ID="0"><PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>5</PageHeight></PageProps></PageSheet>
            <Shapes>{shapes}</Shapes></Page></Pages></VisioDocument>"##
        )
    }

    const PLACE: &str = "<XForm><PinX>5</PinX><PinY>2</PinY><Width>2</Width><Height>2</Height><LocPinX>1</LocPinX><LocPinY>1</LocPinY></XForm>";

    #[test]
    fn a_drawing_takes_its_look_from_the_style_and_its_shape_from_the_master() {
        let file = vdx("<Shape ID='1' Master='7' LineStyle='0' FillStyle='0'><XForm><PinX>4</PinX><PinY>2</PinY></XForm></Shape>");
        assert!(is_visio(file.as_bytes()));
        let i = parse(file.as_bytes(), &mut IdSource::default()).expect("read");
        assert!((i.size.width - 254.0).abs() < 1e-6 && (i.size.height - 127.0).abs() < 1e-6);
        assert_eq!(i.shapes.len(), 1);
        let s = &i.shapes[0];
        assert_eq!(s.fill, Fill::Solid(Color::rgb8(255, 0, 0)));
        let line = s.stroke.as_ref().expect("a line");
        assert!((line.width - 2.54).abs() < 1e-9);
        assert_eq!(line.color.to_rgb8(), [0, 0, 255]);
        let b = s.bounds();
        assert!((b.x0 - 76.2).abs() < 1e-6 && (b.x1 - 127.0).abs() < 1e-6, "{b:?}");
        assert!((b.y0 - 38.1).abs() < 1e-6 && (b.y1 - 63.5).abs() < 1e-6, "{b:?}");
    }

    #[test]
    fn round_curves_are_drawn_round() {
        // A circle as Ellipse, and half of one as an arc of that bow.
        let round = format!(
            "<Shape ID='1' LineStyle='0' FillStyle='0'>{PLACE}<Geom IX='0'><Ellipse IX='1'><X>1</X><Y>1</Y><A>2</A><B>1</B><C>1</C><D>2</D></Ellipse></Geom></Shape>\
             <Shape ID='2' LineStyle='0' FillStyle='0'>{PLACE}<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>1</Y></MoveTo><ArcTo IX='2'><X>2</X><Y>1</Y><A>-1</A></ArcTo></Geom></Shape>"
        );
        let i = parse(vdx(&round).as_bytes(), &mut IdSource::default()).expect("read");
        assert_eq!(i.shapes.len(), 2);
        let c = i.shapes[0].bounds();
        assert!((c.width() - 50.8).abs() < 0.02 && (c.height() - 50.8).abs() < 0.02, "{c:?}");
        let h = i.shapes[1].bounds();
        assert!((h.width() - 50.8).abs() < 0.02 && (h.height() - 25.4).abs() < 0.02, "{h:?}");
        // Open: not filled.
        assert_eq!(i.shapes[1].fill, Fill::None);
    }

    #[test]
    fn a_nurbs_with_even_weights_is_its_bezier() {
        let one = format!(
            "<Shape ID='1' LineStyle='0' FillStyle='0'>{PLACE}<Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo>\
             <NURBSTo IX='2'><X>2</X><Y>0</Y><A>0</A><B>1</B><C>0</C><D>1</D><E>NURBS(1,3,1,1,0,2,0,1,2,2,0,1)</E></NURBSTo></Geom></Shape>"
        );
        let i = parse(vdx(&one).as_bytes(), &mut IdSource::default()).expect("read");
        let b = i.shapes[0].bounds();
        // The curve from 0,0 by 0,2 and 2,2 to 2,0 rises to 1.5.
        assert!((b.width() - 50.8).abs() < 0.05 && (b.height() - 38.1).abs() < 0.05, "{b:?}");
    }

    #[test]
    fn a_text_and_the_groups_come_too() {
        let one = format!(
            "<Shape ID='1' Type='Group'>{PLACE}<Shapes><Shape ID='2'>{PLACE}<Text>Um texto\nem duas linhas</Text></Shape></Shapes></Shape>"
        );
        let i = parse(vdx(&one).as_bytes(), &mut IdSource::default()).expect("read");
        fn texts(s: &[Shape], out: &mut Vec<String>) {
            for s in s {
                match &s.kind {
                    ShapeKind::Text { spans, .. } => out.push(spans.iter().map(|s| s.text.as_str()).collect()),
                    ShapeKind::Group { children } => texts(children, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        texts(&i.shapes, &mut out);
        assert_eq!(out, ["Um texto\nem duas linhas"]);
    }

    #[test]
    fn other_files_are_not_taken_for_visio() {
        for b in [&b"PK\x03\x04"[..], b"<svg/>", b"", &[0xd0, 0xcf, 0x11, 0xe0, 0, 0]] {
            assert!(!is_visio(b));
            assert!(parse(b, &mut IdSource::default()).is_err());
        }
    }

    #[test]
    fn words_go_to_the_next_line_whole() {
        assert_eq!(lines("one two three", 7.0), 2.0);
        assert_eq!(lines("one\ntwo", 7.0), 2.0);
        assert_eq!(lines("abcdefghij", 5.0), 2.0);
        assert_eq!(lines("", 5.0), 1.0);
    }
}
