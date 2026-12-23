//! Path effects: one small dialog per effect, its preview drawn over the
//! page (`dialog_preview`), applied in one undo step. Some change the
//! selected outlines (fractal, jitter, straighten...), some add a new
//! object made from them (node numbers, rulers, circles through nodes)
//! and some move the objects (no overlaps, on a circle...).
//!
//! [`compute`] is a pure function of the settings and the outlines, in
//! page millimetres, y up; the dialog, the preview and the tests share
//! it. See docs/behavior/path-effects.md.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::shape_gen::{polygon, smooth_through, Rng};
use tracedraw_core::geometry::{
    Affine, BezPath, Circle, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Rect, Shape as _,
    Vec2,
};
use tracedraw_core::{Command, Fill, Shape, ShapeId, ShapeKind, Stroke};

/// The most nodes one effect may make.
const MAX_NODES: usize = 400_000;

/// What a value of an effect is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Millimetres, shown in the drawing's unit.
    Length,
    Percent,
    Degrees,
    Count,
    /// Points.
    Size,
    Seed,
    Check,
    /// One of these names.
    Choice(&'static [&'static str]),
}

pub struct Param {
    pub key: &'static str,
    pub kind: Kind,
    pub default: f64,
    pub lo: f64,
    pub hi: f64,
}

const fn p(key: &'static str, kind: Kind, default: f64, lo: f64, hi: f64) -> Param {
    Param {
        key,
        kind,
        default,
        lo,
        hi,
    }
}

const SEED: Param = p("path_fx.seed", Kind::Seed, 1.0, 0.0, 999_999.0);
const TEXT: Param = p("path_fx.text_size", Kind::Size, 8.0, 1.0, 500.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    Fractalize,
    Jitter,
    Straighten,
    Flatten,
    Rubber,
    AddNodes,
    Dashes,
    Sketch,
    Numbers,
    Handles,
    Measure,
    Ruler,
    Ladder,
    Extrude,
    Construct,
    NoOverlap,
    OnCircle,
    Scatter,
    Restack,
    SingleLine,
}

use Kind::*;

impl Op {
    /// The effects that change outlines or draw from them (the submenu
    /// of the Effects menu).
    pub const PATHS: [Op; 15] = [
        Op::Fractalize,
        Op::Jitter,
        Op::Straighten,
        Op::Flatten,
        Op::Rubber,
        Op::AddNodes,
        Op::Dashes,
        Op::Sketch,
        Op::Ladder,
        Op::Extrude,
        Op::Construct,
        Op::Ruler,
        Op::Numbers,
        Op::Handles,
        Op::Measure,
    ];
    /// The arrangements (Object > Align and Distribute).
    pub const ARRANGE: [Op; 4] = [Op::NoOverlap, Op::OnCircle, Op::Scatter, Op::Restack];

    pub const ALL: [Op; 20] = {
        let mut all = [Op::SingleLine; 20];
        let mut i = 0;
        while i < 15 {
            all[i] = Op::PATHS[i];
            i += 1;
        }
        while i < 19 {
            all[i] = Op::ARRANGE[i - 15];
            i += 1;
        }
        all
    };

    /// The menu item's key, also the dialog's title and the undo step.
    pub fn key(self) -> &'static str {
        match self {
            Op::Fractalize => "menu.effects.path_fractalize",
            Op::Jitter => "menu.effects.path_jitter",
            Op::Straighten => "menu.effects.path_straighten",
            Op::Flatten => "menu.effects.path_flatten",
            Op::Rubber => "menu.effects.path_rubber",
            Op::AddNodes => "menu.effects.path_add_nodes",
            Op::Dashes => "menu.effects.path_dashes",
            Op::Sketch => "menu.effects.path_sketch",
            Op::Numbers => "menu.effects.path_numbers",
            Op::Handles => "menu.effects.path_handles",
            Op::Measure => "menu.effects.path_measure",
            Op::Ruler => "menu.effects.path_ruler",
            Op::Ladder => "menu.effects.path_ladder",
            Op::Extrude => "menu.effects.path_extrude",
            Op::Construct => "menu.effects.path_construct",
            Op::NoOverlap => "menu.object.remove_overlaps",
            Op::OnCircle => "menu.object.arrange_on_circle",
            Op::Scatter => "menu.object.random_places",
            Op::Restack => "menu.object.restack",
            Op::SingleLine => "menu.text.single_line",
        }
    }

    pub fn undo_name(self) -> &'static str {
        match self {
            Op::Fractalize => "Fractalize",
            Op::Jitter => "Jitter Nodes",
            Op::Straighten => "Straighten Segments",
            Op::Flatten => "Curves to Straight Lines",
            Op::Rubber => "Rubber Stretch",
            Op::AddNodes => "Add Nodes by Length",
            Op::Dashes => "Dashes to Curves",
            Op::Sketch => "Pencil Sketch",
            Op::Numbers => "Number Nodes",
            Op::Handles => "Draw Nodes and Handles",
            Op::Measure => "Write Length and Area",
            Op::Ruler => "Ruler Marks",
            Op::Ladder => "Ladder Between Curves",
            Op::Extrude => "Join Two Curves",
            Op::Construct => "Construct from Nodes",
            Op::NoOverlap => "Remove Overlaps",
            Op::OnCircle => "Arrange on a Circle",
            Op::Scatter => "Random Places",
            Op::Restack => "Restack",
            Op::SingleLine => "Single-Line Text",
        }
    }

    pub fn params(self) -> &'static [Param] {
        match self {
            Op::Fractalize => {
                const P: &[Param] = &[
                    p("path_fx.steps", Count, 5.0, 1.0, 8.0),
                    p("path_fx.roughness", Percent, 25.0, 1.0, 100.0),
                    SEED,
                ];
                P
            }
            Op::Jitter => {
                const P: &[Param] = &[
                    p("path_fx.across", Length, 2.0, 0.0, 500.0),
                    p("path_fx.up", Length, 2.0, 0.0, 500.0),
                    p("path_fx.move_handles", Check, 0.0, 0.0, 1.0),
                    SEED,
                ];
                P
            }
            Op::Straighten => {
                const P: &[Param] = &[p("path_fx.amount", Percent, 100.0, 0.0, 100.0)];
                P
            }
            Op::Flatten => {
                const P: &[Param] = &[p("path_fx.tolerance", Length, 0.2, 0.005, 50.0)];
                P
            }
            Op::Rubber => {
                const P: &[Param] = &[
                    p("path_fx.squeeze", Percent, 25.0, -95.0, 95.0),
                    p("path_fx.bulge", Percent, 25.0, -95.0, 95.0),
                ];
                P
            }
            Op::AddNodes => {
                const P: &[Param] = &[p("path_fx.longest", Length, 10.0, 0.05, 1000.0)];
                P
            }
            Op::Dashes => &[],
            Op::Sketch => {
                const P: &[Param] = &[
                    p("path_fx.passes", Count, 4.0, 1.0, 20.0),
                    p("path_fx.stroke_length", Length, 25.0, 1.0, 1000.0),
                    p("path_fx.wander", Length, 0.8, 0.0, 50.0),
                    SEED,
                ];
                P
            }
            Op::Numbers => {
                const P: &[Param] = &[TEXT, p("path_fx.dot", Length, 1.0, 0.0, 50.0)];
                P
            }
            Op::Handles => {
                const P: &[Param] = &[p("path_fx.dot", Length, 1.0, 0.1, 50.0)];
                P
            }
            Op::Measure => {
                const P: &[Param] = &[
                    TEXT,
                    p("path_fx.write_length", Check, 1.0, 0.0, 1.0),
                    p("path_fx.write_area", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::Ruler => {
                const P: &[Param] = &[
                    p("path_fx.spacing", Length, 1.0, 0.05, 1000.0),
                    p("path_fx.long_every", Count, 10.0, 1.0, 100.0),
                    p("path_fx.long_mark", Length, 5.0, 0.1, 500.0),
                    p("path_fx.short_mark", Length, 2.5, 0.0, 500.0),
                    p("path_fx.side", Choice(&["path_fx.left", "path_fx.right", "path_fx.both"]), 0.0, 0.0, 2.0),
                    p("path_fx.write_numbers", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::Ladder => {
                const P: &[Param] = &[p("path_fx.rungs", Count, 20.0, 2.0, 5000.0)];
                P
            }
            Op::Extrude => {
                const P: &[Param] = &[p(
                    "path_fx.join_with",
                    Choice(&["path_fx.lines", "path_fx.faces"]),
                    1.0,
                    0.0,
                    1.0,
                )];
                P
            }
            Op::Construct => {
                const P: &[Param] = &[p(
                    "path_fx.figure",
                    Choice(&[
                        "path_fx.circle_3",
                        "path_fx.circle_radius",
                        "path_fx.ellipse_5",
                        "path_fx.bisector",
                        "path_fx.angle_half",
                        "path_fx.first_last",
                        "path_fx.box",
                    ]),
                    0.0,
                    0.0,
                    6.0,
                )];
                P
            }
            Op::NoOverlap => {
                const P: &[Param] = &[
                    p("path_fx.gap_h", Length, 2.0, 0.0, 1000.0),
                    p("path_fx.gap_v", Length, 2.0, 0.0, 1000.0),
                ];
                P
            }
            Op::OnCircle => {
                const P: &[Param] = &[
                    p("path_fx.radius", Length, 0.0, 0.0, 10_000.0),
                    p("path_fx.start", Degrees, 90.0, -360.0, 360.0),
                    p("path_fx.sweep", Degrees, 360.0, -360.0, 360.0),
                    p("path_fx.turn_objects", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::Scatter => &[SEED],
            Op::Restack => {
                const P: &[Param] = &[p(
                    "path_fx.on_top",
                    Choice(&[
                        "path_fx.top_right",
                        "path_fx.top_left",
                        "path_fx.top_up",
                        "path_fx.top_down",
                        "path_fx.top_middle",
                        "path_fx.top_edge",
                        "path_fx.top_small",
                    ]),
                    0.0,
                    0.0,
                    6.0,
                )];
                P
            }
            Op::SingleLine => {
                const P: &[Param] = &[
                    p("path_fx.font", Choice(crate::single_line::NAMES), 0.0, 0.0, 6.0),
                    p("path_fx.scale", Percent, 100.0, 10.0, 1000.0),
                    p("path_fx.keep_text", Check, 0.0, 0.0, 1.0),
                ];
                P
            }
        }
    }

    pub fn defaults(self) -> Vec<f64> {
        self.params().iter().map(|p| p.default).collect()
    }

    /// The least objects it needs.
    pub fn least(self) -> usize {
        match self {
            Op::NoOverlap | Op::OnCircle | Op::Scatter | Op::Restack => 2,
            _ => 1,
        }
    }
}

/// The open dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct PathFx {
    pub op: Op,
    pub values: Vec<f64>,
}

impl PathFx {
    pub fn new(op: Op) -> PathFx {
        PathFx {
            op,
            values: op.defaults(),
        }
    }
    /// Value `i`, inside its range.
    fn v(&self, i: usize) -> f64 {
        let Some(p) = self.op.params().get(i) else {
            return 0.0;
        };
        match self.values.get(i) {
            Some(v) if v.is_finite() => v.clamp(p.lo, p.hi),
            _ => p.default,
        }
    }
    fn on(&self, i: usize) -> bool {
        self.v(i) >= 0.5
    }
}

/// An outline the effect reads, in page space.
#[derive(Debug, Clone)]
pub struct Source {
    pub path: BezPath,
    /// The outline's dashes and gaps, mm.
    pub dash: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    /// The middle of the text's foot.
    pub at: Point,
    pub size_pt: f64,
}

/// What an effect makes.
#[derive(Debug, Clone, Default)]
pub struct Made {
    /// The sources' new outlines, in their order (empty: unchanged).
    pub changed: Vec<BezPath>,
    /// New curves, with whether each is closed.
    pub added: Vec<(BezPath, bool)>,
    pub labels: Vec<Label>,
}

/// One run of segments that touch, and whether it is closed.
fn runs(path: &BezPath) -> Vec<(Vec<PathSeg>, bool)> {
    let mut out: Vec<(Vec<PathSeg>, bool)> = Vec::new();
    let mut part = BezPath::new();
    let mut flush = |part: &mut BezPath| {
        let closed = matches!(part.elements().last(), Some(PathEl::ClosePath));
        let segs: Vec<PathSeg> = part
            .segments()
            .filter(|s| s.start().distance(s.end()) > 1e-9 || !matches!(s, PathSeg::Line(_)))
            .collect();
        if !segs.is_empty() {
            out.push((segs, closed));
        }
        *part = BezPath::new();
    };
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) && !part.elements().is_empty() {
            flush(&mut part);
        }
        part.push(*el);
    }
    if !part.elements().is_empty() {
        flush(&mut part);
    }
    out
}

fn from_runs(rs: &[(Vec<PathSeg>, bool)]) -> BezPath {
    let mut out = BezPath::new();
    for (segs, closed) in rs {
        for (i, s) in segs.iter().enumerate() {
            if i == 0 {
                out.move_to(s.start());
            }
            out.push(s.as_path_el());
        }
        if *closed {
            out.close_path();
        }
    }
    out
}

/// The nodes of a run: each segment's start, and the end of an open one.
fn nodes(segs: &[PathSeg], closed: bool) -> Vec<Point> {
    let mut v: Vec<Point> = segs.iter().map(|s| s.start()).collect();
    if let Some(e) = segs.last().map(|s| s.end()) {
        if !closed || v.first().is_some_and(|a| a.distance(e) > 1e-6) {
            v.push(e);
        }
    }
    v
}

/// Every node of the sources, in order.
fn all_nodes(src: &[Source]) -> Vec<Point> {
    src.iter()
        .flat_map(|s| runs(&s.path))
        .flat_map(|(s, c)| nodes(&s, c))
        .collect()
}

/// A run flattened, to walk along by length.
pub(crate) struct Walk {
    pts: Vec<Point>,
    at: Vec<f64>,
    closed: bool,
}

impl Walk {
    fn new(segs: &[PathSeg], closed: bool) -> Walk {
        let path = from_runs(&[(segs.to_vec(), closed)]);
        let mut pts: Vec<Point> = Vec::new();
        kurbo::flatten(path.elements().iter().copied(), 0.01, |el| {
            let q = match el {
                PathEl::MoveTo(q) | PathEl::LineTo(q) => q,
                _ => match pts.first() {
                    Some(q) => *q,
                    None => return,
                },
            };
            if pts.last().is_none_or(|l| l.distance(q) > 1e-9) {
                pts.push(q);
            }
        });
        let mut at = Vec::with_capacity(pts.len());
        let mut sum = 0.0;
        for (i, q) in pts.iter().enumerate() {
            if i > 0 {
                sum += pts[i - 1].distance(*q);
            }
            at.push(sum);
        }
        Walk { pts, at, closed }
    }
    fn len(&self) -> f64 {
        self.at.last().copied().unwrap_or(0.0)
    }
    /// The point `s` along and the direction there.
    fn get(&self, s: f64) -> Option<(Point, Vec2)> {
        if self.pts.len() < 2 {
            return None;
        }
        let i = self
            .at
            .partition_point(|a| *a <= s)
            .clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let l = (self.at[i] - self.at[i - 1]).max(1e-12);
        Some((a.lerp(b, ((s - self.at[i - 1]) / l).clamp(0.0, 1.0)), (b - a) / l))
    }
    /// The piece from `a` to `b` as a line through its points.
    fn piece(&self, a: f64, b: f64) -> Vec<Point> {
        let mut out = Vec::new();
        if let Some((q, _)) = self.get(a) {
            out.push(q);
        }
        for (q, s) in self.pts.iter().zip(&self.at) {
            if *s > a + 1e-9 && *s < b - 1e-9 {
                out.push(*q);
            }
        }
        if let Some((q, _)) = self.get(b) {
            out.push(q);
        }
        out
    }
}

/// A number about 0, most within 1 (the mean of three draws).
fn bell(rng: &mut Rng) -> f64 {
    (rng.unit() + rng.unit() + rng.unit()) * 2.0 - 3.0
}

fn open_line(pts: &[Point]) -> BezPath {
    let mut out = BezPath::new();
    for (i, q) in pts.iter().enumerate() {
        if i == 0 {
            out.move_to(*q);
        } else {
            out.line_to(*q);
        }
    }
    out
}

/// Each segment replaced by a broken line: its middle moved by a share
/// of its length, again and again.
fn fractalize(path: &BezPath, steps: u32, rough: f64, rng: &mut Rng) -> BezPath {
    let mut out = BezPath::new();
    for (segs, closed) in runs(path) {
        let mut pts = nodes(&segs, closed);
        if closed {
            pts.extend(pts.first().copied());
        }
        for _ in 0..steps {
            if pts.len() * 2 > MAX_NODES {
                break;
            }
            let mut next = Vec::with_capacity(pts.len() * 2);
            for w in pts.windows(2) {
                let d = w[1] - w[0];
                let k = rough * 0.5;
                next.push(w[0]);
                next.push(
                    w[0].midpoint(w[1]) + d * (bell(rng) * k * 0.5) + Vec2::new(-d.y, d.x) * (bell(rng) * k),
                );
            }
            next.extend(pts.last().copied());
            pts = next;
        }
        if closed {
            pts.pop();
            out.extend(polygon(&pts));
        } else {
            out.extend(open_line(&pts));
        }
    }
    out
}

fn jitter(path: &BezPath, amount: Vec2, free: bool, rng: &mut Rng) -> BezPath {
    let mut rs = runs(path);
    for (segs, closed) in &mut rs {
        let n = nodes(segs, *closed).len();
        let mut draw = |k: f64| Vec2::new(bell(rng) * amount.x * k, bell(rng) * amount.y * k);
        let moves: Vec<Vec2> = (0..n).map(|_| draw(1.0)).collect();
        for (i, s) in segs.iter_mut().enumerate() {
            let a = moves.get(i).copied().unwrap_or_default();
            let b = moves.get((i + 1) % n.max(1)).copied().unwrap_or_default();
            *s = match *s {
                PathSeg::Line(l) => PathSeg::Line(kurbo::Line::new(l.p0 + a, l.p1 + b)),
                other => {
                    let c = other.to_cubic();
                    let (ha, hb) = if free { (draw(0.5), draw(0.5)) } else { Default::default() };
                    PathSeg::Cubic(kurbo::CubicBez::new(c.p0 + a, c.p1 + a + ha, c.p2 + b + hb, c.p3 + b))
                }
            };
        }
    }
    from_runs(&rs)
}

fn straighten(path: &BezPath, k: f64) -> BezPath {
    let mut rs = runs(path);
    for s in rs.iter_mut().flat_map(|r| r.0.iter_mut()) {
        let c = s.to_cubic();
        *s = if k >= 1.0 {
            PathSeg::Line(kurbo::Line::new(c.p0, c.p3))
        } else {
            PathSeg::Cubic(kurbo::CubicBez::new(
                c.p0,
                c.p1.lerp(c.p0.lerp(c.p3, 1.0 / 3.0), k),
                c.p2.lerp(c.p0.lerp(c.p3, 2.0 / 3.0), k),
                c.p3,
            ))
        };
    }
    from_runs(&rs)
}

fn flatten(path: &BezPath, tolerance: f64) -> BezPath {
    let mut out = BezPath::new();
    kurbo::flatten(path.elements().iter().copied(), tolerance, |el| out.push(el));
    out
}

/// The segments cut so that none is longer than `longest`.
fn split_long(path: &BezPath, longest: f64) -> BezPath {
    let mut rs = runs(path);
    let mut left = MAX_NODES;
    for (segs, _) in &mut rs {
        *segs = segs
            .iter()
            .flat_map(|s| {
                let l = s.arclen(0.01);
                let n = ((l / longest - 1e-6).ceil().max(1.0) as usize).min(left.max(1));
                left = left.saturating_sub(n);
                let mut from = 0.0;
                (1..=n)
                    .map(|i| {
                        let to = if i == n {
                            1.0
                        } else {
                            s.inv_arclen(l * i as f64 / n as f64, 0.01)
                        };
                        let part = s.subsegment(from..to);
                        from = to;
                        part
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
    }
    from_runs(&rs)
}

/// Every point of the path moved by `f`, lines first made curves so that
/// they bend too.
fn bend(path: &BezPath, f: impl Fn(Point) -> Point) -> BezPath {
    let mut rs = runs(path);
    for s in rs.iter_mut().flat_map(|r| r.0.iter_mut()) {
        let c = s.to_cubic();
        *s = PathSeg::Cubic(kurbo::CubicBez::new(f(c.p0), f(c.p1), f(c.p2), f(c.p3)));
    }
    from_runs(&rs)
}

/// Stretched like rubber in the box `b`: pulled at the sides, `squeeze`
/// narrows the waist and `bulge` lifts the middle.
fn rubber(path: &BezPath, b: Rect, squeeze: f64, bulge: f64) -> BezPath {
    let (hw, hh) = (b.width() / 2.0, b.height() / 2.0);
    if hw < 1e-9 || hh < 1e-9 {
        return path.clone();
    }
    let c = b.center();
    let fine = split_long(path, hw.max(hh) / 4.0);
    bend(&fine, |q| {
        let (u, v) = ((q.x - c.x) / hw, (q.y - c.y) / hh);
        Point::new(
            c.x + hw * u * (1.0 - squeeze * (1.0 - v * v)),
            c.y + hh * v * (1.0 + bulge * (1.0 - u * u)),
        )
    })
}

fn dashes(path: &BezPath, dash: &[f64]) -> BezPath {
    let total: f64 = dash.iter().sum();
    if dash.is_empty() || !(total > 1e-3) || dash.iter().any(|d| !(*d >= 0.0)) {
        return path.clone();
    }
    if path.perimeter(0.1) / total * dash.len() as f64 > MAX_NODES as f64 {
        return path.clone();
    }
    let mut out = BezPath::new();
    for (segs, closed) in runs(path) {
        let one = from_runs(&[(segs, closed)]);
        out.extend(kurbo::dash(one.elements().iter().copied(), 0.0, dash));
    }
    out
}

/// Short overlapping strokes along the outline, each a little off it.
fn sketch(path: &BezPath, passes: u32, length: f64, wander: f64, rng: &mut Rng) -> BezPath {
    let mut out = BezPath::new();
    let mut n = 0;
    for (segs, closed) in runs(path) {
        let w = Walk::new(&segs, closed);
        let total = w.len();
        for _ in 0..passes {
            let mut s = -length * rng.unit() * 0.5;
            while s < total && n < MAX_NODES / 8 {
                let l = length * (0.7 + 0.6 * rng.unit());
                let (a, b) = (s.max(0.0), (s + l).min(total));
                s += l * 0.85;
                if b - a < length * 0.05 {
                    continue;
                }
                let k = ((b - a) / length * 5.0).ceil().clamp(2.0, 12.0) as usize;
                let (o1, o2) = (bell(rng) * wander, bell(rng) * wander);
                let pts: Vec<Point> = (0..=k)
                    .filter_map(|i| {
                        let t = i as f64 / k as f64;
                        let (q, d) = w.get(a + (b - a) * t)?;
                        Some(q + Vec2::new(-d.y, d.x) * (o1 + (o2 - o1) * t))
                    })
                    .collect();
                n += pts.len();
                out.extend(smooth_through(&pts, false));
            }
        }
    }
    out
}

/// The circle through three points.
pub fn circle_through(a: Point, b: Point, c: Point) -> Option<Circle> {
    let (u, v) = (b - a, c - a);
    let d = 2.0 * u.cross(v);
    if d.abs() < 1e-9 * (u.hypot2() + v.hypot2()).max(1e-9) {
        return None;
    }
    let (uu, vv) = (u.hypot2(), v.hypot2());
    let o = Vec2::new(v.y * uu - u.y * vv, u.x * vv - v.x * uu) / d;
    Some(Circle::new(a + o, o.hypot()))
}

/// The ellipse through five points: the conic
/// a x² + b x y + c y² + d x + e y = 1 about their middle.
pub fn ellipse_through(q: &[Point; 5]) -> Option<kurbo::Ellipse> {
    let m = q.iter().fold(Vec2::ZERO, |s, p| s + p.to_vec2()) / 5.0;
    let size = q.iter().map(|p| (p.to_vec2() - m).hypot()).fold(0.0, f64::max);
    if !(size > 1e-9) {
        return None;
    }
    let mut a = [[0.0; 6]; 5];
    for (row, p) in a.iter_mut().zip(q) {
        let v = (p.to_vec2() - m) / size;
        *row = [v.x * v.x, v.x * v.y, v.y * v.y, v.x, v.y, 1.0];
    }
    // Gauss with the largest pivot.
    for i in 0..5 {
        let k = (i..5).max_by(|x, y| a[*x][i].abs().total_cmp(&a[*y][i].abs()))?;
        a.swap(i, k);
        if a[i][i].abs() < 1e-9 {
            return None;
        }
        let pivot = a[i];
        for (r, row) in a.iter_mut().enumerate() {
            if r != i {
                let f = row[i] / pivot[i];
                for (x, y) in row.iter_mut().zip(pivot) {
                    *x -= f * y;
                }
            }
        }
    }
    let [ca, cb, cc, cd, ce] = std::array::from_fn(|i| a[i][5] / a[i][i]);
    let det = 4.0 * ca * cc - cb * cb;
    if det <= 1e-9 {
        return None;
    }
    let o = Vec2::new((cb * ce - 2.0 * cc * cd) / det, (cb * cd - 2.0 * ca * ce) / det);
    let level = 1.0 + ca * o.x * o.x + cb * o.x * o.y + cc * o.y * o.y;
    // Half sums and difference give the axes.
    let (sum, dif) = ((ca + cc) / 2.0, ((ca - cc) / 2.0).hypot(cb / 2.0));
    let (l1, l2) = ((sum - dif) / level, (sum + dif) / level);
    if !(l1 > 0.0 && l2 > 0.0) {
        return None;
    }
    let turn = 0.5 * cb.atan2(ca - cc) + std::f64::consts::FRAC_PI_2;
    Some(kurbo::Ellipse::new(
        (m + o * size).to_point(),
        Vec2::new(size / l1.sqrt(), size / l2.sqrt()),
        turn,
    ))
}

fn construct(n: &[Point], which: usize) -> Option<(BezPath, bool)> {
    let at = |i: usize| n.get(i).copied();
    match which {
        0 => Some((circle_through(at(0)?, at(1)?, at(2)?)?.to_path(1e-3), true)),
        1 => {
            let (c, e) = (at(0)?, *n.last()?);
            (c.distance(e) > 1e-9).then(|| (Circle::new(c, c.distance(e)).to_path(1e-3), true))
        }
        2 => Some((
            ellipse_through(&[at(0)?, at(1)?, at(2)?, at(3)?, at(4)?])?.to_path(1e-3),
            true,
        )),
        3 => {
            let (a, b) = (at(0)?, *n.last()?);
            let d = b - a;
            let (m, h) = (a.midpoint(b), Vec2::new(-d.y, d.x) / 2.0);
            (d.hypot() > 1e-9).then(|| (open_line(&[m - h, m + h]), false))
        }
        4 => {
            let (a, b, c) = (at(0)?, at(1)?, at(2)?);
            let (u, v) = (a - b, c - b);
            if u.hypot() < 1e-9 || v.hypot() < 1e-9 {
                return None;
            }
            let mut d = u.normalize() + v.normalize();
            if d.hypot() < 1e-9 {
                d = Vec2::new(-u.y, u.x);
            }
            let l = u.hypot().max(v.hypot());
            Some((open_line(&[b, b + d.normalize() * l]), false))
        }
        5 => {
            let (a, b) = (at(0)?, *n.last()?);
            (a.distance(b) > 1e-9).then(|| (open_line(&[a, b]), false))
        }
        _ => None,
    }
}

/// How lengths and areas are written: a unit's name and its size in mm.
#[derive(Debug, Clone)]
pub struct UnitName {
    pub name: String,
    pub mm: f64,
}

/// Apply an effect to the outlines.
pub fn compute(fx: &PathFx, src: &[Source], unit: &UnitName) -> Made {
    let mut out = Made::default();
    let seed = |i: usize| Rng::new(fx.v(i) as u32, 0x5046);
    let each = |f: &mut dyn FnMut(&Source) -> BezPath| src.iter().map(|s| f(s)).collect::<Vec<_>>();
    let label = |text: String, at: Point, size_pt: f64| Label { text, at, size_pt };
    match fx.op {
        Op::Fractalize => {
            let mut r = seed(2);
            out.changed = each(&mut |s| fractalize(&s.path, fx.v(0) as u32, fx.v(1) / 100.0, &mut r));
        }
        Op::Jitter => {
            let mut r = seed(3);
            let by = Vec2::new(fx.v(0), fx.v(1));
            out.changed = each(&mut |s| jitter(&s.path, by, fx.on(2), &mut r));
        }
        Op::Straighten => out.changed = each(&mut |s| straighten(&s.path, fx.v(0) / 100.0)),
        Op::Flatten => out.changed = each(&mut |s| flatten(&s.path, fx.v(0))),
        Op::Rubber => {
            if let Some(b) = src.iter().map(|s| s.path.bounding_box()).reduce(|a, b| a.union(b)) {
                out.changed = each(&mut |s| rubber(&s.path, b, fx.v(0) / 100.0, fx.v(1) / 100.0));
            }
        }
        Op::AddNodes => out.changed = each(&mut |s| split_long(&s.path, fx.v(0))),
        Op::Dashes => out.changed = each(&mut |s| dashes(&s.path, &s.dash)),
        Op::Sketch => {
            let mut r = seed(3);
            out.changed = each(&mut |s| sketch(&s.path, fx.v(0) as u32, fx.v(1), fx.v(2), &mut r));
        }
        Op::Numbers => {
            let (size, dot) = (fx.v(0), fx.v(1));
            let mut dots = BezPath::new();
            for (i, q) in all_nodes(src).into_iter().take(20_000).enumerate() {
                if dot > 0.0 {
                    dots.extend(Circle::new(q, dot / 2.0).to_path(1e-3));
                }
                out.labels.push(label(
                    (i + 1).to_string(),
                    q + Vec2::new(dot / 2.0 + size * 0.25, dot / 2.0),
                    size,
                ));
            }
            if !dots.elements().is_empty() {
                out.added.push((dots, true));
            }
        }
        Op::Handles => {
            let d = fx.v(0) / 2.0;
            let (mut marks, mut lines) = (BezPath::new(), BezPath::new());
            for (segs, closed) in src.iter().flat_map(|s| runs(&s.path)) {
                for q in nodes(&segs, closed) {
                    marks.extend(Rect::from_center_size(q, (2.0 * d, 2.0 * d)).to_path(1e-3));
                }
                for s in &segs {
                    if let PathSeg::Line(_) = s {
                        continue;
                    }
                    let c = s.to_cubic();
                    for (n, h) in [(c.p0, c.p1), (c.p3, c.p2)] {
                        if n.distance(h) > 1e-6 {
                            lines.extend(open_line(&[n, h]));
                            marks.extend(Circle::new(h, d * 0.8).to_path(1e-3));
                        }
                    }
                }
            }
            for (path, closed) in [(lines, false), (marks, true)] {
                if !path.elements().is_empty() {
                    out.added.push((path, closed));
                }
            }
        }
        Op::Measure => {
            let size = fx.v(0);
            for s in src {
                let b = s.path.bounding_box();
                let mut y = b.center().y;
                let mut put = |text: String| {
                    out.labels.push(Label {
                        text,
                        at: Point::new(b.center().x, y),
                        size_pt: size,
                    });
                    y -= size * 25.4 / 72.0 * 1.3;
                };
                if fx.on(1) {
                    let l = s.path.perimeter(0.001) / unit.mm;
                    put(format!("{l:.2} {}", unit.name));
                }
                if fx.on(2) && runs(&s.path).iter().any(|r| r.1) {
                    let a = s.path.area().abs() / (unit.mm * unit.mm);
                    put(format!("{a:.2} {}\u{b2}", unit.name));
                }
            }
        }
        Op::Ruler => {
            let (gap, every) = (fx.v(0), fx.v(1) as usize);
            let (long, short, side) = (fx.v(2), fx.v(3), fx.v(4) as usize);
            let mut marks = BezPath::new();
            for (segs, closed) in src.iter().flat_map(|s| runs(&s.path)) {
                let w = Walk::new(&segs, closed);
                let n = ((w.len() + 1e-6) / gap) as usize;
                for i in 0..=n.min(50_000) {
                    if w.closed && i > 0 && w.len() - i as f64 * gap < gap * 0.01 {
                        break;
                    }
                    let Some((q, d)) = w.get(i as f64 * gap) else { break };
                    let main = i % every.max(1) == 0;
                    let l = if main { long } else { short };
                    let left = Vec2::new(-d.y, d.x);
                    let (a, b) = match side {
                        0 => (q, q + left * l),
                        1 => (q, q - left * l),
                        _ => (q - left * (l / 2.0), q + left * (l / 2.0)),
                    };
                    if l > 0.0 {
                        marks.extend(open_line(&[a, b]));
                    }
                    if main && fx.on(5) {
                        let away = if side == 1 { -left } else { left };
                        let tip = q + away * (if side == 2 { long / 2.0 } else { long });
                        let size = (long * 0.6 * 72.0 / 25.4).clamp(2.0, 200.0);
                        let em = size * 25.4 / 72.0;
                        let v = i as f64 * gap / unit.mm;
                        let text = if (v - v.round()).abs() < 1e-6 {
                            format!("{v:.0}")
                        } else {
                            format!("{v:.1}")
                        };
                        out.labels
                            .push(label(text, tip + away * (em * 0.7) - Vec2::new(0.0, em * 0.35), size));
                    }
                }
            }
            if !marks.elements().is_empty() {
                out.added.push((marks, false));
            }
        }
        Op::Ladder => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            if let [a, b, ..] = rs.as_slice() {
                let (a, b) = (Walk::new(&a.0, a.1), Walk::new(&b.0, b.1));
                let n = fx.v(0) as usize;
                // Two curves drawn in opposite directions: not crossed.
                let ends = |w: &Walk| Some((*w.pts.first()?, *w.pts.last()?));
                let back = match (ends(&a), ends(&b)) {
                    (Some((a0, a1)), Some((b0, b1))) if !(a.closed || b.closed) => {
                        a0.distance(b0) + a1.distance(b1) > a0.distance(b1) + a1.distance(b0)
                    }
                    _ => false,
                };
                let last = if a.closed && b.closed { n } else { n - 1 };
                let mut rungs = BezPath::new();
                for i in 0..n {
                    let t = i as f64 / last as f64;
                    let u = if back { 1.0 - t } else { t };
                    if let (Some((p, _)), Some((q, _))) = (a.get(t * a.len()), b.get(u * b.len())) {
                        rungs.extend(open_line(&[p, q]));
                    }
                }
                out.added.push((rungs, false));
            }
        }
        Op::Extrude => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            if let [a, b, ..] = rs.as_slice() {
                if fx.on(0) {
                    for (s, t) in a.0.iter().zip(&b.0) {
                        let mut f = BezPath::new();
                        f.move_to(s.start());
                        f.push(s.as_path_el());
                        f.line_to(t.end());
                        f.push(t.reverse().as_path_el());
                        f.close_path();
                        out.added.push((f, true));
                    }
                } else {
                    let mut l = BezPath::new();
                    for (s, t) in nodes(&a.0, a.1).into_iter().zip(nodes(&b.0, b.1)) {
                        l.extend(open_line(&[s, t]));
                    }
                    out.added.push((l, false));
                }
            }
        }
        Op::Construct => {
            let which = fx.v(0) as usize;
            for s in src {
                if which == 6 {
                    out.added.push((s.path.bounding_box().to_path(1e-3), true));
                } else {
                    out.added
                        .extend(construct(&all_nodes(std::slice::from_ref(s)), which));
                }
            }
        }
        Op::NoOverlap | Op::OnCircle | Op::Scatter | Op::Restack | Op::SingleLine => {}
    }
    out
}

/// The boxes pushed apart until none overlaps with its gap, moving as
/// little as each pair needs: the way across or up that is shorter.
pub fn push_apart(boxes: &[Rect], gap: Vec2) -> Vec<Vec2> {
    let mut b: Vec<Rect> = boxes.to_vec();
    for round in 0..400 {
        let mut touched = false;
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                let (p, q) = (b[i], b[j]);
                let ox = p.x1.min(q.x1) - p.x0.max(q.x0) + gap.x;
                let oy = p.y1.min(q.y1) - p.y0.max(q.y0) + gap.y;
                if ox <= 1e-7 || oy <= 1e-7 {
                    continue;
                }
                touched = true;
                let d = q.center() - p.center();
                // The whole way a pair needs; a little more in later
                // rounds, so that tight crowds settle.
                let k = 0.5 + 1e-6 + round as f64 * 1e-4;
                // How far to part them across or up from their middles.
                let nx = (p.width() + q.width()) / 2.0 + gap.x - d.x.abs();
                let ny = (p.height() + q.height()) / 2.0 + gap.y - d.y.abs();
                let mv = if nx < ny || (nx == ny && j % 2 == 1) {
                    Vec2::new(nx * if d.x < 0.0 { -k } else { k }, 0.0)
                } else {
                    Vec2::new(0.0, ny * if d.y < 0.0 { -k } else { k })
                };
                b[i] = p - mv;
                b[j] = q + mv;
            }
        }
        if !touched {
            break;
        }
    }
    boxes.iter().zip(&b).map(|(a, b)| b.center() - a.center()).collect()
}

/// Close middles moved off each other, so that the spaces between even
/// out: each a part of the way from its nearest neighbours.
pub fn spread(boxes: &[Rect]) -> Vec<Vec2> {
    let n = boxes.len();
    if n < 2 {
        return vec![Vec2::ZERO; n];
    }
    let gap = |a: Rect, b: Rect| {
        let d = b.center() - a.center();
        d.hypot() - ((a.width() + a.height() + b.width() + b.height()) / 4.0)
    };
    let near: Vec<f64> = (0..n)
        .map(|i| {
            (0..n)
                .filter(|j| *j != i)
                .map(|j| gap(boxes[i], boxes[j]))
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    let mean = near.iter().sum::<f64>() / n as f64;
    (0..n)
        .map(|i| {
            let mut mv = Vec2::ZERO;
            for j in (0..n).filter(|j| *j != i) {
                let short = mean - gap(boxes[i], boxes[j]);
                if short > 0.0 {
                    let mut d = boxes[i].center() - boxes[j].center();
                    if d.hypot() < 1e-9 {
                        d = Vec2::from_angle(i as f64 * 2.4);
                    }
                    mv += d.normalize() * (short / 3.0);
                }
            }
            mv
        })
        .collect()
}

/// Where each object goes (`Op::ARRANGE` but Restack), as a
/// transformation of the page.
pub fn moves(fx: &PathFx, boxes: &[Rect]) -> Vec<Affine> {
    let Some(all) = boxes.iter().copied().reduce(|a, b| a.union(b)) else {
        return Vec::new();
    };
    let n = boxes.len();
    match fx.op {
        Op::NoOverlap => push_apart(boxes, Vec2::new(fx.v(0), fx.v(1)))
            .into_iter()
            .map(Affine::translate)
            .collect(),
        Op::OnCircle => {
            let c = all.center();
            let (start, sweep) = (fx.v(1).to_radians(), fx.v(2).to_radians());
            let whole = sweep.abs() > std::f64::consts::TAU - 1e-6;
            let last = if whole { n } else { (n - 1).max(1) } as f64;
            let r = match fx.v(0) {
                r if r > 0.0 => r,
                // The two closest middles are as far apart as the widest
                // diagonal, so no turned box reaches its neighbour.
                _ => {
                    let widest =
                        boxes.iter().map(|b| b.size().to_vec2().hypot()).fold(0.0, f64::max);
                    let step = sweep.abs() / last;
                    let open = std::f64::consts::TAU - sweep.abs();
                    let near = if whole || n < 3 { step } else { step.min(open) };
                    (widest / (2.0 * (near / 2.0).sin().max(1e-3))).min(10_000.0)
                }
            };
            boxes
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    // Clockwise, as a clock's numbers go.
                    let a = start - sweep * i as f64 / last;
                    let to = c + Vec2::from_angle(a) * r;
                    let turn = if fx.on(3) { a - std::f64::consts::FRAC_PI_2 } else { 0.0 };
                    Affine::translate(to.to_vec2())
                        * Affine::rotate(turn)
                        * Affine::translate(-b.center().to_vec2())
                })
                .collect()
        }
        Op::Scatter => {
            let mut r = Rng::new(fx.v(0) as u32, 0x5343);
            boxes
                .iter()
                .map(|b| {
                    let x = all.x0 + (all.width() - b.width()).max(0.0) * r.unit();
                    let y = all.y0 + (all.height() - b.height()).max(0.0) * r.unit();
                    Affine::translate(Point::new(x, y) - b.origin())
                })
                .collect()
        }
        _ => vec![Affine::IDENTITY; n],
    }
}

/// How the selected objects trade places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trade {
    /// Each to the next selected one's place.
    Selected,
    /// Each to the place of the one in front of it.
    Stacked,
    /// Each to the next place clockwise about their middle.
    Clockwise,
}

impl Trade {
    pub const ALL: [Trade; 3] = [Trade::Selected, Trade::Stacked, Trade::Clockwise];
    pub fn key(self) -> &'static str {
        match self {
            Trade::Selected => "menu.object.trade_selected",
            Trade::Stacked => "menu.object.trade_stacked",
            Trade::Clockwise => "menu.object.trade_clockwise",
        }
    }
}

/// An outline to work on: its object, the transformation of its curve to
/// the page and its look.
struct Leaf {
    id: ShapeId,
    to_page: Affine,
    source: Source,
    stroke: Option<Stroke>,
}

fn leaves(s: &Shape, to_page: Affine, out: &mut Vec<Leaf>) {
    let t = to_page * s.transform;
    match &s.kind {
        ShapeKind::Group { children } => children.iter().for_each(|c| leaves(c, t, out)),
        ShapeKind::Rect { .. }
        | ShapeKind::Ellipse { .. }
        | ShapeKind::Polygon { .. }
        | ShapeKind::Path { .. }
        | ShapeKind::Text { .. }
            if !s.locked && t.determinant().abs() > 1e-12 =>
        {
            let path = t * s.local_path();
            if path.elements().is_empty() || !path.is_finite() {
                return;
            }
            let dash = s
                .stroke
                .as_ref()
                .map(|k| k.dash.iter().map(|d| d * k.width).collect())
                .unwrap_or_default();
            out.push(Leaf {
                id: s.id,
                to_page: t,
                source: Source { path, dash },
                stroke: s.stroke.clone(),
            });
        }
        _ => {}
    }
}

impl App {
    fn path_fx_leaves(&self) -> Vec<Leaf> {
        let mut out = Vec::new();
        for s in self.selected_rc().iter() {
            leaves(s, Affine::IDENTITY, &mut out);
        }
        out
    }

    fn path_fx_unit(&self) -> UnitName {
        UnitName {
            name: self.units.short().to_string(),
            mm: self.units.to_mm(1.0),
        }
    }

    /// Open the effect's dialog with the settings used last; an effect
    /// without settings runs at once.
    pub fn open_path_fx(&mut self, op: Op) {
        let fx = self
            .last_path_fx
            .iter()
            .find(|f| f.op == op)
            .cloned()
            .unwrap_or_else(|| PathFx::new(op));
        if op.params().is_empty() {
            self.apply_path_fx(&fx);
        } else {
            self.dialog = crate::ui::dialogs::Dialog::PathFx(fx);
        }
    }

    /// What the page shows while the dialog is open.
    pub(crate) fn path_fx_preview(&self, fx: &PathFx) -> Vec<BezPath> {
        if fx.op == Op::SingleLine {
            return self
                .selected_rc()
                .iter()
                .filter_map(|s| {
                    let made = crate::single_line::outline(s, fx.v(0) as usize, fx.v(1) / 100.0)?;
                    Some(s.transform * made)
                })
                .collect();
        }
        if Op::ARRANGE.contains(&fx.op) {
            let boxes = self.selected_bounds();
            return moves(fx, &boxes)
                .into_iter()
                .zip(boxes.iter())
                .map(|(t, b)| t * b.to_path(1e-3))
                .collect();
        }
        let src: Vec<Source> = self.path_fx_leaves().into_iter().map(|l| l.source).collect();
        let made = compute(fx, &src, &self.path_fx_unit());
        let mut out = made.changed;
        out.extend(made.added.into_iter().map(|a| a.0));
        out
    }

    /// Run the effect on the selection, one undo step. False when there
    /// was nothing to do (the status line says so).
    pub fn apply_path_fx(&mut self, fx: &PathFx) -> bool {
        self.last_path_fx.retain(|f| f.op != fx.op);
        self.last_path_fx.push(fx.clone());
        let done = match fx.op {
            Op::Restack => self.restack(fx.v(0) as usize),
            Op::NoOverlap | Op::OnCircle | Op::Scatter => {
                let to = moves(fx, &self.selected_bounds());
                self.move_each(&to, fx.op.undo_name())
            }
            Op::SingleLine => self.text_to_single_line(fx),
            _ => self.apply_outline_fx(fx),
        };
        if !done {
            self.status = trf("path_fx.nothing", &[("name", &tr(fx.op.key()))]);
        }
        done
    }

    fn apply_outline_fx(&mut self, fx: &PathFx) -> bool {
        let leaves = self.path_fx_leaves();
        let src: Vec<Source> = leaves.iter().map(|l| l.source.clone()).collect();
        if src.is_empty() || (fx.op == Op::Dashes && src.iter().all(|s| s.dash.is_empty())) {
            return false;
        }
        let made = compute(fx, &src, &self.path_fx_unit());
        let mut cmds = Vec::new();
        for (l, path) in leaves.iter().zip(made.changed) {
            let dashed = fx.op == Op::Dashes;
            if path.elements().is_empty() || (dashed && l.source.dash.is_empty()) {
                continue;
            }
            let closed = runs(&path).iter().all(|r| r.1);
            cmds.push(Command::SetShapeKind {
                shape: l.id,
                kind: ShapeKind::Path {
                    path: l.to_page.inverse() * path,
                    closed,
                },
            });
            if let (true, Some(stroke)) = (dashed, &l.stroke) {
                cmds.push(Command::SetStroke {
                    shapes: vec![l.id],
                    stroke: Some(Stroke {
                        dash: Vec::new(),
                        ..stroke.clone()
                    }),
                });
            }
        }
        let added = self.path_fx_group(fx, made.added, made.labels);
        let new = added.as_ref().map(|g| g.id);
        if let (Some(shape), Some(layer)) = (added, self.active_layer()) {
            cmds.push(Command::AddShape { layer, shape });
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(fx.op.undo_name(), &cmds) {
            self.status = e.to_string();
            return true;
        }
        if let Some(id) = new {
            self.select(vec![id]);
        }
        true
    }

    /// New curves and labels as one object (a group when several).
    fn path_fx_group(
        &mut self,
        fx: &PathFx,
        added: Vec<(BezPath, bool)>,
        labels: Vec<Label>,
    ) -> Option<Shape> {
        use tracedraw_core::{Color, TextAlign, TextSpan};
        let line = self
            .default_stroke()
            .unwrap_or_else(|| Stroke::hairline(Color::BLACK));
        let solid = matches!(fx.op, Op::Numbers | Op::Handles);
        let mut kids = Vec::new();
        for (path, closed) in added {
            let mut s = Shape::new(self.engine.new_shape_id(), ShapeKind::Path { path, closed });
            let dots = solid && closed;
            s.fill = if dots { Fill::Solid(line.color) } else { Fill::None };
            s.stroke = (!dots).then(|| line.clone());
            kids.push(s);
        }
        let font = self.settings_font();
        for l in labels {
            let mut s = Shape::new(
                self.engine.new_shape_id(),
                ShapeKind::Text {
                    spans: vec![TextSpan::new(&l.text, font.clone(), l.size_pt)],
                    origin: l.at,
                    frame: None,
                    align: TextAlign::Center,
                    para: Default::default(),
                    on_path: None,
                },
            );
            s.fill = Fill::Solid(line.color);
            s.stroke = None;
            kids.push(s);
        }
        if kids.len() < 2 {
            return kids.pop();
        }
        let mut g = Shape::new(self.engine.new_shape_id(), ShapeKind::Group { children: kids });
        g.fill = Fill::None;
        g.stroke = None;
        g.name = Some(tr(fx.op.key()).trim_end_matches('.').to_string());
        Some(g)
    }

    /// The font new texts take.
    fn settings_font(&self) -> String {
        self.text_font.clone()
    }

    /// Each selected object moved by its own transformation, one step.
    fn move_each(&mut self, to: &[Affine], label: &'static str) -> bool {
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        if ids.len() < 2 || to.len() != ids.len() {
            return false;
        }
        let same = |t: &Affine| {
            t.as_coeffs()
                .iter()
                .zip(Affine::IDENTITY.as_coeffs())
                .all(|(a, b)| (a - b).abs() < 1e-9)
        };
        let cmds: Vec<Command> = ids
            .iter()
            .zip(to)
            .filter(|(_, t)| !same(t))
            .map(|(id, t)| Command::TransformShapes {
                shapes: vec![*id],
                transform: *t,
            })
            .collect();
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(label, &cmds) {
            self.status = e.to_string();
        }
        self.select(ids);
        true
    }

    /// The selected objects trade places.
    pub fn trade_places(&mut self, how: Trade) -> bool {
        let boxes = self.selected_bounds();
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        let Some(all) = boxes.iter().copied().reduce(|a, b| a.union(b)) else {
            return false;
        };
        if ids.len() < 2 || boxes.len() != ids.len() {
            return false;
        }
        let mut order: Vec<usize> = (0..ids.len()).collect();
        match how {
            Trade::Selected => {
                let at = |i: &usize| self.selection.iter().position(|s| *s == ids[*i]);
                order.sort_by_key(at);
            }
            Trade::Stacked => {
                let z = self.stacking(&ids);
                order.sort_by_key(|i| z[*i]);
            }
            Trade::Clockwise => order.sort_by(|i, j| {
                let a = |k: usize| (boxes[k].center() - all.center()).atan2();
                a(*j).total_cmp(&a(*i))
            }),
        }
        let mut to = vec![Affine::IDENTITY; ids.len()];
        for (k, &i) in order.iter().enumerate() {
            let j = order[(k + 1) % order.len()];
            to[i] = Affine::translate(boxes[j].center() - boxes[i].center());
        }
        self.move_each(&to, "Trade Places")
    }

    /// Crowded objects moved off each other a little; again for more.
    pub fn spread_out(&mut self) -> bool {
        let to: Vec<Affine> = spread(&self.selected_bounds())
            .into_iter()
            .map(Affine::translate)
            .collect();
        self.move_each(&to, "Spread Out")
    }

    /// Each object's place in the stack, the back first.
    fn stacking(&self, ids: &[ShapeId]) -> Vec<(usize, usize)> {
        let layers: Vec<_> = self
            .doc()
            .pages
            .iter()
            .flat_map(|p| p.layers.iter().map(|l| l.id))
            .collect();
        ids.iter()
            .map(|id| match self.doc().locate(*id) {
                Ok((l, i)) => (layers.iter().position(|x| *x == l).unwrap_or(usize::MAX), i),
                Err(_) => (usize::MAX, usize::MAX),
            })
            .collect()
    }

    /// The selected objects stacked by where they lie or their size.
    fn restack(&mut self, which: usize) -> bool {
        let boxes = self.selected_bounds();
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        let Some(all) = boxes.iter().copied().reduce(|a, b| a.union(b)) else {
            return false;
        };
        if ids.len() < 2 || boxes.len() != ids.len() {
            return false;
        }
        let rank = |b: &Rect| {
            let c = b.center();
            match which {
                0 => c.x,
                1 => -c.x,
                2 => c.y,
                3 => -c.y,
                4 => -(c - all.center()).hypot(),
                5 => (c - all.center()).hypot(),
                _ => -b.area(),
            }
        };
        let mut order: Vec<usize> = (0..ids.len()).collect();
        order.sort_by(|i, j| rank(&boxes[*i]).total_cmp(&rank(&boxes[*j])));
        // Each right in front of the one before it.
        let cmds: Vec<Command> = order
            .windows(2)
            .map(|w| Command::OrderRelative {
                shapes: vec![ids[w[1]]],
                reference: ids[w[0]],
                in_front: true,
            })
            .collect();
        if let Err(e) = self.engine.run_batch("Restack", &cmds) {
            self.status = e.to_string();
        }
        true
    }

    /// The selected texts written with a single-line font.
    fn text_to_single_line(&mut self, fx: &PathFx) -> bool {
        use tracedraw_core::Color;
        let mut cmds = Vec::new();
        let mut made = Vec::new();
        let keep = fx.on(2);
        for s in self.selected_shapes() {
            let Some(path) = crate::single_line::outline(&s, fx.v(0) as usize, fx.v(1) / 100.0)
            else {
                continue;
            };
            let color = match &s.fill {
                Fill::Solid(c) => *c,
                _ => s.stroke.as_ref().map_or(Color::BLACK, |k| k.color),
            };
            let stroke = Some(Stroke {
                color,
                ..self
                    .default_stroke()
                    .unwrap_or_else(|| Stroke::hairline(Color::BLACK))
            });
            let kind = ShapeKind::Path { path, closed: false };
            if keep {
                let Ok((layer, _)) = self.doc().locate(s.id) else {
                    continue;
                };
                let mut n = Shape::new(self.engine.new_shape_id(), kind);
                n.transform = s.transform;
                n.fill = Fill::None;
                n.stroke = stroke;
                made.push(n.id);
                cmds.push(Command::AddShape { layer, shape: n });
            } else {
                cmds.push(Command::SetShapeKind { shape: s.id, kind });
                cmds.push(Command::SetFill {
                    shapes: vec![s.id],
                    fill: Fill::None,
                });
                cmds.push(Command::SetStroke {
                    shapes: vec![s.id],
                    stroke,
                });
            }
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(fx.op.undo_name(), &cmds) {
            self.status = e.to_string();
        } else if keep {
            self.select(made);
        }
        true
    }
}

// ----- quick colours ------------------------------------------------------

/// Colour changes that run at once, each a command of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickColor {
    Random,
    Negative,
    Gray,
    BlackWhite,
    Lighter,
    Darker,
    Livelier,
    Duller,
    HueUp,
    HueDown,
    RotateChannels,
    NoRed,
    NoGreen,
    NoBlue,
}

impl QuickColor {
    pub const ALL: [QuickColor; 14] = [
        QuickColor::Random,
        QuickColor::Negative,
        QuickColor::Gray,
        QuickColor::BlackWhite,
        QuickColor::Lighter,
        QuickColor::Darker,
        QuickColor::Livelier,
        QuickColor::Duller,
        QuickColor::HueUp,
        QuickColor::HueDown,
        QuickColor::RotateChannels,
        QuickColor::NoRed,
        QuickColor::NoGreen,
        QuickColor::NoBlue,
    ];
    pub fn key(self) -> &'static str {
        match self {
            QuickColor::Random => "menu.effects.color_random",
            QuickColor::Negative => "menu.effects.color_negative",
            QuickColor::Gray => "menu.effects.color_gray",
            QuickColor::BlackWhite => "menu.effects.color_black_white",
            QuickColor::Lighter => "menu.effects.color_lighter",
            QuickColor::Darker => "menu.effects.color_darker",
            QuickColor::Livelier => "menu.effects.color_livelier",
            QuickColor::Duller => "menu.effects.color_duller",
            QuickColor::HueUp => "menu.effects.color_hue_up",
            QuickColor::HueDown => "menu.effects.color_hue_down",
            QuickColor::RotateChannels => "menu.effects.color_rotate_rgb",
            QuickColor::NoRed => "menu.effects.color_no_red",
            QuickColor::NoGreen => "menu.effects.color_no_green",
            QuickColor::NoBlue => "menu.effects.color_no_blue",
        }
    }

    /// The colour changed, sRGB 0 to 1.
    pub fn apply(self, [r, g, b]: [f64; 3], rng: &mut Rng) -> [f64; 3] {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let hsl = |dh: f64, ds: f64, dl: f64| {
            let [h, s, l] = to_hsl([r, g, b]);
            // Greys stay grey: they have no hue to strengthen.
            let ds = if s < 1e-6 { 0.0 } else { ds };
            from_hsl([
                (h + dh).rem_euclid(1.0),
                (s + ds).clamp(0.0, 1.0),
                (l + dl).clamp(0.0, 1.0),
            ])
        };
        match self {
            QuickColor::Random => from_hsl([
                rng.unit(),
                0.45 + 0.5 * rng.unit(),
                0.35 + 0.35 * rng.unit(),
            ]),
            QuickColor::Negative => [1.0 - r, 1.0 - g, 1.0 - b],
            QuickColor::Gray => [luma; 3],
            QuickColor::BlackWhite => [if luma >= 0.5 { 1.0 } else { 0.0 }; 3],
            QuickColor::Lighter => hsl(0.0, 0.0, 0.05),
            QuickColor::Darker => hsl(0.0, 0.0, -0.05),
            QuickColor::Livelier => hsl(0.0, 0.05, 0.0),
            QuickColor::Duller => hsl(0.0, -0.05, 0.0),
            QuickColor::HueUp => hsl(0.05, 0.0, 0.0),
            QuickColor::HueDown => hsl(-0.05, 0.0, 0.0),
            QuickColor::RotateChannels => [b, r, g],
            QuickColor::NoRed => [0.0, g, b],
            QuickColor::NoGreen => [r, 0.0, b],
            QuickColor::NoBlue => [r, g, 0.0],
        }
    }
}

pub(crate) fn to_hsl([r, g, b]: [f64; 3]) -> [f64; 3] {
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d < 1e-9 {
        return [0.0, 0.0, l];
    }
    let h = if hi == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if hi == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-9), l]
}

pub(crate) fn from_hsl([h, s, l]: [f64; 3]) -> [f64; 3] {
    let a = s * l.min(1.0 - l);
    let f = |n: f64| {
        let k = (n + h * 12.0).rem_euclid(12.0);
        (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

impl App {
    /// Every colour of the selection changed at once, each kept in the
    /// colour model it had; spot inks and registration stay.
    pub fn quick_color(&mut self, how: QuickColor, seed: u32) -> bool {
        use tracedraw_core::Color;
        let shapes: Vec<ShapeId> = self.selection.iter().copied().collect();
        let mut rng = Rng::new(seed, 0x5143);
        let pairs: Vec<(Color, Color)> = crate::ui::recolor::colors_of(self.doc(), &shapes)
            .into_iter()
            .filter(|c| !matches!(c, Color::Spot { .. } | Color::Registration))
            .filter_map(|c| {
                let rgb = c.to_rgb_f32().map(f64::from);
                let [r, g, b] = how.apply(rgb, &mut rng).map(|v| v as f32);
                let new = Color::Rgb { r, g, b };
                let new = match c {
                    Color::Rgb { .. } => new,
                    Color::Gray { .. } if (r - g).abs() + (g - b).abs() < 1e-4 => Color::Gray { v: r },
                    Color::Gray { .. } => new,
                    _ => new.convert_to(c.model_name()),
                };
                (new != c).then_some((c, new))
            })
            .collect();
        if pairs.is_empty() {
            self.status = trf("path_fx.nothing", &[("name", &tr(how.key()))]);
            return false;
        }
        let cmd = Command::ReplaceColors {
            pairs,
            shapes,
            parts: Default::default(),
        };
        if let Err(e) = self.engine.run_batch("Quick Color", &[cmd]) {
            self.status = e.to_string();
            return false;
        }
        true
    }

    /// The characters of the selected texts changed one for one by `f`,
    /// each keeping its look. One undo step.
    pub fn map_text(&mut self, label: &'static str, f: &mut dyn FnMut(char) -> String) -> bool {
        let mut cmds = Vec::new();
        for s in self.text_shapes() {
            let mut kind = s.kind.clone();
            let ShapeKind::Text { spans, .. } = &mut kind else {
                continue;
            };
            for sp in spans.iter_mut() {
                sp.text = sp.text.chars().map(&mut *f).collect();
            }
            if kind != s.kind {
                cmds.push(Command::SetShapeKind { shape: s.id, kind });
            }
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(label, &cmds) {
            self.status = e.to_string();
        }
        true
    }

    /// Text > Convert to Braille (uncontracted, six dots).
    pub fn text_to_braille(&mut self) {
        let mut figures = false;
        self.map_text("Convert to Braille", &mut |c| braille(c, &mut figures));
    }

    /// Text > Change Case at random.
    pub fn random_case(&mut self, seed: u32) {
        let mut rng = Rng::new(seed, 0x4341);
        self.map_text("Random Case", &mut |c| {
            if rng.unit() < 0.5 {
                c.to_uppercase().collect()
            } else {
                c.to_lowercase().collect()
            }
        });
    }
}

/// A seed that differs each time a command runs.
pub fn fresh_seed() -> u32 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() >> 10) as u32)
        .unwrap_or(1)
}

/// A braille cell from its raised dots, 1 to 6.
fn cell(dots: &str) -> char {
    let bits = dots
        .bytes()
        .filter(|b| (b'1'..=b'6').contains(b))
        .fold(0u32, |a, b| a | 1 << (b - b'1'));
    char::from_u32(0x2800 + bits).unwrap_or(' ')
}

/// A character in the Portuguese and international braille table;
/// `figures`: the last cell was a figure, so no number sign is needed.
pub fn braille(c: char, figures: &mut bool) -> String {
    const LETTERS: [&str; 26] = [
        "1", "12", "14", "145", "15", "124", "1245", "125", "24", "245", "13", "123", "134", "1345",
        "135", "1234", "12345", "1235", "234", "2345", "136", "1236", "2456", "1346", "13456", "1356",
    ];
    if let Some(d) = c.to_digit(10) {
        let k = cell(LETTERS[(d as usize + 9) % 10]);
        let sign = if *figures { String::new() } else { cell("3456").to_string() };
        *figures = true;
        return format!("{sign}{k}");
    }
    let was = std::mem::take(figures);
    let low = c.to_lowercase().next().unwrap_or(c);
    let dots = match low {
        'a'..='z' => LETTERS[(low as u8 - b'a') as usize],
        'á' => "12356",
        'à' => "1246",
        'â' => "16",
        'ã' => "345",
        'é' => "123456",
        'ê' => "126",
        'í' => "34",
        'ó' => "346",
        'ô' => "1456",
        'õ' => "246",
        'ú' => "23456",
        'ü' => "1256",
        'ç' => "12346",
        ',' => {
            *figures = was;
            "2"
        }
        '.' => "3",
        ';' => "23",
        ':' => "25",
        '?' => "26",
        '!' => "235",
        '-' => "36",
        '\'' => "3",
        '"' | '\u{201c}' | '\u{201d}' => "236",
        '(' => "126",
        ')' => "345",
        ' ' => return cell("").to_string(),
        _ => return c.to_string(),
    };
    if c.is_uppercase() {
        format!("{}{}", cell("46"), cell(dots))
    } else {
        cell(dots).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::Color;

    fn unit() -> UnitName {
        UnitName {
            name: "mm".into(),
            mm: 1.0,
        }
    }
    fn src(path: BezPath) -> Source {
        Source {
            path,
            dash: Vec::new(),
        }
    }
    fn square() -> BezPath {
        Rect::new(0.0, 0.0, 40.0, 40.0).to_path(1e-3)
    }
    fn round() -> BezPath {
        Circle::new((20.0, 20.0), 20.0).to_path(1e-3)
    }
    fn fx(op: Op, v: &[f64]) -> PathFx {
        let mut f = PathFx::new(op);
        for (a, b) in f.values.iter_mut().zip(v) {
            *a = *b;
        }
        f
    }
    fn count(p: &BezPath) -> usize {
        runs(p).iter().map(|r| r.0.len()).sum()
    }
    fn rect(app: &mut App, r: Rect) -> ShapeId {
        app.new_shape(ShapeKind::Rect {
            rect: r,
            radius: 0.0,
            corners: None,
        })
        .expect("rect")
    }

    /// Every effect, at its defaults and with nonsense, on ordinary and
    /// empty outlines: no panic, no number that is not one.
    #[test]
    fn every_effect_takes_any_value() {
        let mut open = BezPath::new();
        open.move_to((0.0, 0.0));
        open.curve_to((10.0, 30.0), (30.0, -10.0), (50.0, 20.0));
        let sets = [vec![], vec![src(BezPath::new())], vec![src(square()), src(round()), src(open)]];
        for op in Op::PATHS.into_iter().chain(Op::ARRANGE) {
            let n = op.params().len();
            for v in [op.defaults(), vec![f64::NAN; n], vec![1e30; n], vec![-1e30; n]] {
                let f = PathFx { op, values: v };
                for s in &sets {
                    let m = compute(&f, s, &unit());
                    let all = m.changed.iter().chain(m.added.iter().map(|a| &a.0));
                    assert!(all.clone().all(|p| p.is_finite()), "{op:?}");
                    let boxes: Vec<Rect> = s.iter().map(|s| s.path.bounding_box()).collect();
                    assert_eq!(moves(&f, &boxes).len(), boxes.len());
                }
            }
        }
    }

    #[test]
    fn fractal_doubles_the_segments_and_stays_closed() {
        let m = compute(&fx(Op::Fractalize, &[3.0, 30.0, 5.0]), &[src(square())], &unit());
        assert_eq!(count(&m.changed[0]), 4 * 8);
        assert!(runs(&m.changed[0])[0].1);
        let again = compute(&fx(Op::Fractalize, &[3.0, 30.0, 5.0]), &[src(square())], &unit());
        assert_eq!(m.changed[0], again.changed[0], "same seed, same result");
    }

    #[test]
    fn straight_flat_and_split() {
        let f = |op, v: &[f64], p| compute(&fx(op, v), &[src(p)], &unit()).changed.remove(0);
        let s = f(Op::Straighten, &[100.0], round());
        assert!(s.segments().all(|s| matches!(s, PathSeg::Line(_))));
        assert_eq!(count(&s), count(&round()));
        let flat = f(Op::Flatten, &[0.1], round());
        assert!(flat.segments().all(|s| matches!(s, PathSeg::Line(_))));
        assert!((flat.area().abs() - round().area().abs()).abs() < 20.0);
        // 40 mm sides in pieces of at most 15: three each; same outline.
        let more = f(Op::AddNodes, &[15.0], square());
        assert_eq!(count(&more), 12);
        assert!((more.area().abs() - 1600.0).abs() < 1e-6);
    }

    #[test]
    fn dashes_become_curves_and_the_outline_solid() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 40.0, 40.0));
        app.select(vec![a]);
        assert!(!app.apply_path_fx(&PathFx::new(Op::Dashes)), "no dashes");
        let mut stroke = Stroke::new(Color::BLACK, 1.0);
        stroke.dash = vec![5.0, 5.0];
        app.run(Command::SetStroke {
            shapes: vec![a],
            stroke: Some(stroke),
        });
        assert!(app.apply_path_fx(&PathFx::new(Op::Dashes)));
        let s = app.doc().find_shape(a).expect("shape").clone();
        assert!(s.stroke.expect("outline").dash.is_empty());
        let len = s.kind.clone();
        let ShapeKind::Path { path, .. } = len else { panic!("path") };
        assert!((path.perimeter(1e-3) - 80.0).abs() < 1e-3);
        app.undo();
        assert!(matches!(app.doc().find_shape(a).expect("a").kind, ShapeKind::Rect { .. }));
    }

    #[test]
    fn circles_and_ellipses_go_through_the_nodes() {
        let c = circle_through((5.0, 0.0).into(), (0.0, 5.0).into(), (-5.0, 0.0).into()).expect("circle");
        assert!(c.center.distance(Point::ZERO) < 1e-9 && (c.radius - 5.0).abs() < 1e-9);
        assert!(circle_through((0.0, 0.0).into(), (1.0, 0.0).into(), (2.0, 0.0).into()).is_none());
        let want = kurbo::Ellipse::new((30.0, 10.0), (20.0, 8.0), 0.5);
        let at = |k: f64| {
            Affine::translate((30.0, 10.0)) * Affine::rotate(0.5) * Point::new(20.0 * k.cos(), 8.0 * k.sin())
        };
        let e = ellipse_through(&[at(0.1), at(1.0), at(2.5), at(3.9), at(5.0)]).expect("ellipse");
        assert!(e.center().distance(want.center()) < 1e-6);
        assert!((e.radii() - want.radii()).hypot() < 1e-6, "{:?}", e.radii());
        let (a, b) = (e.bounding_box(), want.bounding_box());
        assert!((a.x1 - b.x1).abs() < 1e-6 && (a.y1 - b.y1).abs() < 1e-6, "{a:?} {b:?}");
    }

    #[test]
    fn measures_and_ruler_marks() {
        let m = compute(&PathFx::new(Op::Measure), &[src(square())], &unit());
        let t: Vec<&str> = m.labels.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(t, ["160.00 mm", "1600.00 mm\u{b2}"]);
        let mut l = BezPath::new();
        l.move_to((0.0, 0.0));
        l.line_to((50.0, 0.0));
        let r = compute(&PathFx::new(Op::Ruler), &[src(l)], &unit());
        assert_eq!(count(&r.added[0].0), 51);
        let t: Vec<&str> = r.labels.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(t, ["0", "10", "20", "30", "40", "50"]);
        let n = compute(&PathFx::new(Op::Numbers), &[src(square())], &unit());
        assert_eq!(n.labels.len(), 4);
    }

    #[test]
    fn two_curves_joined_by_rungs_and_faces() {
        let line = |y: f64, back: bool| {
            let mut p = BezPath::new();
            let (a, b) = if back { (40.0, 0.0) } else { (0.0, 40.0) };
            p.move_to((a, y));
            p.line_to((20.0, y));
            p.line_to((b, y));
            src(p)
        };
        let m = compute(&fx(Op::Ladder, &[5.0]), &[line(0.0, false), line(10.0, true)], &unit());
        // Upright rungs although the curves run opposite ways.
        assert!(m.added[0].0.segments().all(|s| (s.start().x - s.end().x).abs() < 1e-6));
        let e = compute(&fx(Op::Extrude, &[1.0]), &[line(0.0, false), line(10.0, false)], &unit());
        assert_eq!(e.added.len(), 2);
        assert!((e.added[0].0.area().abs() - 200.0).abs() < 1e-6);
    }

    #[test]
    fn overlapping_boxes_part_with_the_gap() {
        let b: Vec<Rect> = (0..12)
            .map(|i| Rect::new(f64::from(i) * 3.0, f64::from(i % 4) * 2.0, f64::from(i) * 3.0 + 10.0, 8.0 + f64::from(i % 4) * 2.0))
            .collect();
        let m = push_apart(&b, Vec2::new(1.0, 2.0));
        let to: Vec<Rect> = b.iter().zip(&m).map(|(b, m)| *b + *m).collect();
        for i in 0..to.len() {
            for j in i + 1..to.len() {
                let ox = to[i].x1.min(to[j].x1) - to[i].x0.max(to[j].x0);
                let oy = to[i].y1.min(to[j].y1) - to[i].y0.max(to[j].y0);
                assert!(ox < -0.99 || oy < -1.99, "{i} {j}: {ox} {oy}");
            }
        }
    }

    #[test]
    fn objects_trade_places_in_one_step() {
        let mut app = App::headless();
        let ids: Vec<ShapeId> = (0..3)
            .map(|i| rect(&mut app, Rect::new(f64::from(i) * 30.0, 0.0, f64::from(i) * 30.0 + 10.0, 10.0)))
            .collect();
        app.select(ids.clone());
        assert!(app.trade_places(Trade::Selected));
        let x = |app: &App, i: usize| app.doc().find_shape(ids[i]).expect("shape").bounds().x0;
        assert_eq!([x(&app, 0), x(&app, 1), x(&app, 2)], [30.0, 60.0, 0.0]);
        app.undo();
        assert_eq!([x(&app, 0), x(&app, 1), x(&app, 2)], [0.0, 30.0, 60.0]);
    }

    #[test]
    fn restack_puts_the_leftmost_on_top() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        let b = rect(&mut app, Rect::new(30.0, 0.0, 40.0, 10.0));
        let c = rect(&mut app, Rect::new(15.0, 0.0, 25.0, 10.0));
        app.select(vec![a, b, c]);
        assert!(app.apply_path_fx(&fx(Op::Restack, &[1.0])));
        let z = app.stacking(&[a, b, c]);
        assert!(z[0] > z[2] && z[2] > z[1], "{z:?}");
    }

    #[test]
    fn a_circle_of_its_own_radius_leaves_no_two_touching() {
        let boxes: Vec<Rect> =
            (0..7).map(|i| Rect::new(0.0, 0.0, 20.0 + f64::from(i), 14.0)).collect();
        for sweep in [360.0, 300.0, 90.0] {
            let mut fx = PathFx::new(Op::OnCircle);
            fx.values[2] = sweep;
            let at: Vec<Point> = moves(&fx, &boxes)
                .iter()
                .zip(&boxes)
                .map(|(m, b)| *m * b.center())
                .collect();
            for (i, a) in at.iter().enumerate() {
                for (j, b) in at.iter().enumerate().skip(i + 1) {
                    let need = (boxes[i].size().to_vec2().hypot()
                        + boxes[j].size().to_vec2().hypot())
                        / 2.0;
                    assert!(a.distance(*b) >= need - 1e-6, "{sweep}: {i} and {j}");
                }
            }
        }
    }

    #[test]
    fn on_a_circle_every_middle_is_the_radius_away() {
        let b: Vec<Rect> = (0..6).map(|i| Rect::new(f64::from(i) * 20.0, 0.0, f64::from(i) * 20.0 + 10.0, 10.0)).collect();
        let f = fx(Op::OnCircle, &[50.0]);
        let c = Point::new(55.0, 5.0);
        for (t, b) in moves(&f, &b).iter().zip(&b) {
            assert!(((*t * b.center()).distance(c) - 50.0).abs() < 1e-9);
        }
        // The first at the top.
        assert!((moves(&f, &b)[0] * b[0].center()).distance(Point::new(55.0, 55.0)) < 1e-9);
    }

    #[test]
    fn quick_colours_change_every_colour_once() {
        let mut r = Rng::new(1, 1);
        let mut go = |q: QuickColor, c| q.apply(c, &mut r);
        assert_eq!(go(QuickColor::Negative, [1.0, 0.0, 0.25]), [0.0, 1.0, 0.75]);
        assert_eq!(go(QuickColor::RotateChannels, [0.1, 0.2, 0.3]), [0.3, 0.1, 0.2]);
        assert_eq!(go(QuickColor::BlackWhite, [0.9, 0.9, 0.9]), [1.0; 3]);
        // Hue there and back again.
        let c = [0.8, 0.3, 0.2];
        let up = go(QuickColor::HueUp, c);
        let back = go(QuickColor::HueDown, up);
        assert!(back.iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-9), "{back:?}");
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        app.select(vec![a]);
        app.apply_fill(Fill::Solid(Color::rgb8(255, 0, 0)));
        assert!(app.quick_color(QuickColor::Negative, 1));
        let f = app.doc().find_shape(a).expect("a").fill.clone();
        assert_eq!(f, Fill::Solid(Color::rgb8(0, 255, 255)));
    }

    #[test]
    fn braille_has_number_and_capital_signs() {
        let mut fig = false;
        let s: String = "Ação 12".chars().map(|c| braille(c, &mut fig)).collect();
        assert_eq!(s, "⠨⠁⠯⠜⠕⠀⠼⠁⠃");
    }
}
