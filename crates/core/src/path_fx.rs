//! Path effects: what each makes of the selected outlines. Some change
//! the outlines (fractal, jitter, straighten...), some add new curves made
//! from them (node numbers, rulers, circles through nodes) and some move
//! the objects (no overlaps, on a circle...).
//!
//! [`compute`] is a pure function of the settings and the outlines, y up;
//! the app's dialog and preview and the live effect
//! ([`crate::live::Effect::LivePath`], [`live_outline`]) share it. See
//! docs/behavior/path-effects.md.

use crate::geometry::{
    Affine, BezPath, Circle, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Rect, Shape as _,
    Vec2,
};
use serde::{Deserialize, Serialize};

/// The single-line fonts' names, in the order of the app's fonts.
pub const SINGLE_LINE_FONTS: &[&str] = &[
    "path_fx.font_readability",
    "path_fx.font_tech",
    "path_fx.font_nixish",
    "path_fx.font_osmotron",
    "path_fx.font_allure",
    "path_fx.font_sans",
    "path_fx.font_script",
];

/// A small, fast generator (SplitMix64): the same seed always deals the
/// same numbers on every platform.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u32, salt: u64) -> Rng {
        Rng((seed as u64) << 32 ^ salt ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0 to 1.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as u32
        }
    }
}

/// A smooth curve through `pts` (Catmull-Rom as cubic Beziers); `closed`
/// joins the last point to the first smoothly.
pub fn smooth_through(pts: &[Point], closed: bool) -> BezPath {
    let mut path = BezPath::new();
    let n = pts.len();
    if n == 0 {
        return path;
    }
    path.move_to(pts[0]);
    if n == 1 {
        return path;
    }
    if n == 2 {
        path.line_to(pts[1]);
        if closed {
            path.close_path();
        }
        return path;
    }
    let get = |i: isize| -> Point {
        if closed {
            pts[i.rem_euclid(n as isize) as usize]
        } else {
            pts[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let segs = if closed { n } else { n - 1 };
    for i in 0..segs as isize {
        let (p0, p1, p2, p3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        let c1 = p1 + (p2 - p0) / 6.0;
        let c2 = p2 - (p3 - p1) / 6.0;
        path.curve_to(c1, c2, p2);
    }
    if closed {
        path.close_path();
    }
    path
}

pub fn polygon(pts: &[Point]) -> BezPath {
    let mut path = BezPath::new();
    if let Some((first, rest)) = pts.split_first() {
        path.move_to(*first);
        for p in rest {
            path.line_to(*p);
        }
        path.close_path();
    }
    path
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
    Simplify,
    SmoothNodes,
    Between,
    Knot,
    Extend,
    Spiro,
    Stitches,
    OwnFractal,
    FillBetween,
    Attach,
    TwoNodes,
    GuideFractal,
    NodeDashes,
    CornerJoins,
}

use Kind::*;

impl Op {
    /// The effects that change outlines or draw from them (the submenu
    /// of the Effects menu).
    pub const PATHS: [Op; 29] = [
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
        Op::Simplify,
        Op::SmoothNodes,
        Op::Between,
        Op::Knot,
        Op::Extend,
        Op::Spiro,
        Op::Stitches,
        Op::OwnFractal,
        Op::FillBetween,
        Op::Attach,
        Op::TwoNodes,
        Op::GuideFractal,
        Op::NodeDashes,
        Op::CornerJoins,
    ];
    /// The arrangements (Object > Align and Distribute).
    pub const ARRANGE: [Op; 4] = [Op::NoOverlap, Op::OnCircle, Op::Scatter, Op::Restack];

    pub const ALL: [Op; 34] = {
        let mut all = [Op::SingleLine; 34];
        let mut i = 0;
        while i < 29 {
            all[i] = Op::PATHS[i];
            i += 1;
        }
        while i < 33 {
            all[i] = Op::ARRANGE[i - 29];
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
            Op::Simplify => "menu.effects.path_simplify",
            Op::SmoothNodes => "menu.effects.path_smooth_nodes",
            Op::Between => "menu.effects.path_between",
            Op::Knot => "menu.effects.path_knot",
            Op::Extend => "menu.effects.path_extend",
            Op::Spiro => "menu.effects.path_spiro",
            Op::Stitches => "menu.effects.path_stitches",
            Op::OwnFractal => "menu.effects.path_own_fractal",
            Op::FillBetween => "menu.effects.path_fill_between",
            Op::Attach => "menu.effects.path_attach",
            Op::TwoNodes => "menu.effects.path_two_nodes",
            Op::GuideFractal => "menu.effects.path_guide_fractal",
            Op::NodeDashes => "menu.effects.path_node_dashes",
            Op::CornerJoins => "menu.effects.path_corner_joins",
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
            Op::Simplify => "Simplify Outline",
            Op::SmoothNodes => "Smooth Through Nodes",
            Op::Between => "Curves Between Two",
            Op::Knot => "Knot",
            Op::Extend => "Lengthen Ends",
            Op::Spiro => "Spiro Curve",
            Op::Stitches => "Embroidery Stitches",
            Op::OwnFractal => "Fractal of the Curve",
            Op::FillBetween => "Fill Between Curves",
            Op::Attach => "Attach Curve Ends",
            Op::TwoNodes => "Place by Two Nodes",
            Op::GuideFractal => "Fractal by Guide Lines",
            Op::NodeDashes => "Dashes Between Nodes",
            Op::CornerJoins => "Outline with Drawn Corners",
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
            Op::Simplify => {
                const P: &[Param] = &[p("path_fx.tolerance", Length, 0.5, 0.005, 50.0)];
                P
            }
            Op::SmoothNodes => {
                const P: &[Param] = &[p("path_fx.roundness", Percent, 100.0, 0.0, 300.0)];
                P
            }
            Op::Between => {
                const P: &[Param] = &[p("path_fx.curves", Count, 5.0, 1.0, 200.0)];
                P
            }
            Op::Knot => {
                const P: &[Param] = &[
                    p("path_fx.gap", Length, 3.0, 0.05, 200.0),
                    p("path_fx.swap_crossings", Check, 0.0, 0.0, 1.0),
                ];
                P
            }
            Op::Extend => {
                const P: &[Param] = &[
                    p("path_fx.at_start", Length, 5.0, 0.0, 1000.0),
                    p("path_fx.at_end", Length, 5.0, 0.0, 1000.0),
                ];
                P
            }
            Op::Spiro => {
                const P: &[Param] = &[p("path_fx.keep_corners", Check, 0.0, 0.0, 1.0)];
                P
            }
            Op::Stitches => {
                const P: &[Param] = &[
                    p("path_fx.stitch", Length, 3.0, 0.2, 100.0),
                    p("path_fx.row_gap", Length, 0.4, 0.05, 50.0),
                    p("path_fx.stitch_angle", Degrees, 45.0, -360.0, 360.0),
                    p("path_fx.stitch_shift", Percent, 33.0, 0.0, 100.0),
                    p("path_fx.join_rows", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::OwnFractal => {
                const P: &[Param] = &[
                    p("path_fx.steps", Count, 3.0, 1.0, 8.0),
                    p("path_fx.flip_copies", Check, 0.0, 0.0, 1.0),
                    p("path_fx.keep_steps", Check, 0.0, 0.0, 1.0),
                ];
                P
            }
            Op::FillBetween => {
                const P: &[Param] = &[p(
                    "path_fx.join_order",
                    Choice(&["path_fx.nearest_ends", "path_fx.as_stacked"]),
                    0.0,
                    0.0,
                    1.0,
                )];
                P
            }
            Op::Attach => {
                const P: &[Param] = &[
                    p("path_fx.attach_start", Check, 1.0, 0.0, 1.0),
                    p("path_fx.start_at", Percent, 50.0, 0.0, 100.0),
                    p("path_fx.attach_end", Check, 1.0, 0.0, 1.0),
                    p("path_fx.end_at", Percent, 50.0, 0.0, 100.0),
                    p("path_fx.roundness", Percent, 50.0, 0.0, 300.0),
                ];
                P
            }
            Op::TwoNodes => {
                const P: &[Param] = &[
                    p("path_fx.node_a", Count, 1.0, 1.0, 100_000.0),
                    p("path_fx.node_b", Count, 0.0, 0.0, 100_000.0),
                    p("path_fx.nodes_apart", Length, 50.0, 0.01, 100_000.0),
                    p("path_fx.nodes_angle", Degrees, 0.0, -360.0, 360.0),
                    p("path_fx.keep_shape", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::GuideFractal => {
                const P: &[Param] = &[
                    p("path_fx.steps", Count, 3.0, 1.0, 12.0),
                    p("path_fx.keep_steps", Check, 0.0, 0.0, 1.0),
                ];
                P
            }
            Op::NodeDashes => {
                const P: &[Param] = &[
                    p("path_fx.dashes_each", Count, 5.0, 1.0, 1000.0),
                    p("path_fx.gap_share", Percent, 50.0, 1.0, 99.0),
                    p("path_fx.whole_corners", Check, 1.0, 0.0, 1.0),
                ];
                P
            }
            Op::CornerJoins => {
                const P: &[Param] = &[
                    p("path_fx.outline_width", Length, 5.0, 0.01, 1000.0),
                    p("path_fx.corner_form", Choice(&["path_fx.corner_arcs", "path_fx.corner_point"]), 0.0, 0.0, 1.0),
                    p("path_fx.corner_limit", Count, 10.0, 1.0, 1000.0),
                ];
                P
            }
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
                    p("path_fx.font", Choice(SINGLE_LINE_FONTS), 0.0, 0.0, 6.0),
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathFx {
    pub op: Op,
    #[serde(default)]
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
    pub fn v(&self, i: usize) -> f64 {
        let Some(p) = self.op.params().get(i) else {
            return 0.0;
        };
        match self.values.get(i) {
            Some(v) if v.is_finite() => v.clamp(p.lo, p.hi),
            _ => p.default,
        }
    }
    pub fn on(&self, i: usize) -> bool {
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
pub fn runs(path: &BezPath) -> Vec<(Vec<PathSeg>, bool)> {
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
pub struct Walk {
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

/// Each run redrawn with fewer nodes, at most `tolerance` off; corners
/// stay corners.
fn simplify(path: &BezPath, tolerance: f64) -> BezPath {
    let mut out = BezPath::new();
    for (segs, closed) in runs(path) {
        let mut one = from_runs(&[(segs.clone(), closed)]);
        if closed {
            // The closing line as a segment of its own, or the fit drops it.
            let (a, b) = (segs[0].start(), segs[segs.len() - 1].end());
            one = from_runs(&[(segs, false)]);
            if a.distance(b) > 1e-9 {
                one.line_to(a);
            }
        }
        let opts = kurbo::simplify::SimplifyOptions::default();
        let fit = kurbo::simplify::simplify_bezpath(one.iter(), tolerance, &opts);
        let good = !fit.elements().is_empty()
            && fit.is_finite()
            && fit.elements().len() <= one.elements().len();
        out.extend(if good { fit } else { one });
        if closed {
            out.close_path();
        }
    }
    out
}

/// A smooth curve through the nodes of each run; `k` 1 the usual
/// roundness, 0 straight lines.
fn smooth_nodes(path: &BezPath, k: f64) -> BezPath {
    let mut out = BezPath::new();
    for (segs, closed) in runs(path) {
        for el in smooth_through(&nodes(&segs, closed), closed).elements() {
            let last = out.elements().last().and_then(|e| e.end_point());
            out.push(match (*el, last) {
                (PathEl::CurveTo(a, b, q), Some(p)) => {
                    // The handles as long as `k` says, about thirds of a line.
                    PathEl::CurveTo(p + (a - p) * k, q + (b - q) * k, q)
                }
                (e, _) => e,
            });
        }
    }
    out
}

/// `n` curves from `a` to `b`, evenly between them.
fn between(a: &(Vec<PathSeg>, bool), b: &(Vec<PathSeg>, bool), n: usize) -> BezPath {
    const POINTS: usize = 64;
    let (wa, wb) = (Walk::new(&a.0, a.1), Walk::new(&b.0, b.1));
    let closed = a.1 && b.1;
    let count = if closed { POINTS } else { POINTS + 1 };
    let at = |w: &Walk, i: usize| w.get(w.len() * i as f64 / POINTS as f64).map(|r| r.0);
    let get = |w: &Walk| (0..count).filter_map(|i| at(w, i)).collect::<Vec<Point>>();
    let (pa, mut pb) = (get(&wa), get(&wb));
    let mut out = BezPath::new();
    if pa.len() != count || pb.len() != count {
        return out;
    }
    // The second curve taken the way round, and from the place, that lies
    // nearest to the first, so the curves between do not cross.
    let far = |q: &[Point], s: usize| -> f64 {
        (0..count)
            .map(|i| (pa[i] - q[(i + s) % count]).hypot2())
            .sum()
    };
    let mut back = pb.clone();
    back.reverse();
    let starts = if closed { count } else { 1 };
    let mut best = (f64::INFINITY, false, 0);
    for (turned, q) in [(false, &pb), (true, &back)] {
        for s in 0..starts {
            let d = far(q, s);
            if d < best.0 {
                best = (d, turned, s);
            }
        }
    }
    if best.1 {
        pb = back;
    }
    pb.rotate_left(best.2);
    for k in 1..=n {
        let t = k as f64 / (n + 1) as f64;
        let mid: Vec<Point> = pa.iter().zip(&pb).map(|(p, q)| p.lerp(*q, t)).collect();
        out.extend(smooth_through(&mid, closed));
    }
    out
}

/// Where the outline crosses itself one of the two strands is cut, over
/// and under in turn along it, `gap` wide.
fn knot(path: &BezPath, gap: f64, swap: bool) -> BezPath {
    let rs = runs(path);
    let flat: Vec<Walk> = rs.iter().map(|(s, c)| Walk::new(s, *c)).collect();
    // Every piece of line: its run, where it starts along it, its ends.
    let mut bits: Vec<(usize, f64, Point, Point)> = Vec::new();
    for (r, w) in flat.iter().enumerate() {
        for i in 1..w.pts.len() {
            bits.push((r, w.at[i - 1], w.pts[i - 1], w.pts[i]));
        }
    }
    if bits.len() > 60_000 {
        return path.clone();
    }
    // Swept from left to right, so that far pieces are never compared.
    bits.sort_by(|a, b| a.2.x.min(a.3.x).total_cmp(&b.2.x.min(b.3.x)));
    let mut crossings: Vec<[(usize, f64); 2]> = Vec::new();
    'all: for i in 0..bits.len() {
        let (ra, sa, a0, a1) = bits[i];
        let right = a0.x.max(a1.x);
        for &(rb, sb, b0, b1) in &bits[i + 1..] {
            if b0.x.min(b1.x) > right {
                break;
            }
            let (u, v) = (a1 - a0, b1 - b0);
            let d = u.cross(v);
            if d.abs() < 1e-12 {
                continue;
            }
            let (t, w) = ((b0 - a0).cross(v) / d, (b0 - a0).cross(u) / d);
            if !(0.0..1.0).contains(&t) || !(0.0..1.0).contains(&w) {
                continue;
            }
            let (pa, pb) = (sa + t * u.hypot(), sb + w * v.hypot());
            // Neighbours meet at their node: that is no crossing.
            let l = flat[ra].len();
            let apart = (pa - pb).abs();
            if ra == rb && (apart < 1e-6 || (flat[ra].closed && l - apart < 1e-6)) {
                continue;
            }
            crossings.push([(ra, pa), (rb, pb)]);
            if crossings.len() >= 5000 {
                break 'all;
            }
        }
    }
    if crossings.is_empty() {
        return path.clone();
    }
    // Along the outline, one passage over, the next under.
    let mut order: Vec<(usize, f64, usize, usize)> = crossings
        .iter()
        .enumerate()
        .flat_map(|(i, c)| [(c[0].0, c[0].1, i, 0), (c[1].0, c[1].1, i, 1)])
        .collect();
    order.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut under: Vec<Option<usize>> = vec![None; crossings.len()];
    for (k, &(_, _, i, side)) in order.iter().enumerate() {
        if under[i].is_none() {
            under[i] = Some(if (k % 2 == 1) != swap { side } else { 1 - side });
        }
    }
    let mut out = BezPath::new();
    for (r, w) in flat.iter().enumerate() {
        let mut cuts: Vec<(f64, f64)> = Vec::new();
        for (c, u) in crossings.iter().zip(&under) {
            let (run, at) = c[u.unwrap_or(0)];
            if run != r {
                continue;
            }
            let (a, b) = (at - gap / 2.0, at + gap / 2.0);
            cuts.push((a.max(0.0), b.min(w.len())));
            if w.closed && a < 0.0 {
                cuts.push((w.len() + a, w.len()));
            }
            if w.closed && b > w.len() {
                cuts.push((0.0, b - w.len()));
            }
        }
        if cuts.is_empty() {
            out.extend(from_runs(&rs[r..=r]));
            continue;
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut keep: Vec<(f64, f64)> = Vec::new();
        let mut from = 0.0;
        for (a, b) in cuts {
            if a > from + 1e-9 {
                keep.push((from, a));
            }
            from = f64::max(from, b);
        }
        if from < w.len() - 1e-9 {
            keep.push((from, w.len()));
        }
        // A closed run's first and last pieces are one, across its start.
        let joined = w.closed
            && keep.len() > 1
            && keep[0].0 < 1e-9
            && keep[keep.len() - 1].1 > w.len() - 1e-9;
        let tail = if joined { keep.pop() } else { None };
        for (i, (a, b)) in keep.into_iter().enumerate() {
            match tail {
                Some((s, e)) if i == 0 => {
                    let mut first = cut_run(&rs[r].0, s, e);
                    for el in cut_run(&rs[r].0, a, b).elements().iter().skip(1) {
                        first.push(*el);
                    }
                    out.extend(first);
                }
                _ => out.extend(cut_run(&rs[r].0, a, b)),
            }
        }
    }
    out
}

/// The part of a run from `a` to `b` along it, its curves kept curves.
fn cut_run(segs: &[PathSeg], a: f64, b: f64) -> BezPath {
    const ACC: f64 = 1e-3;
    let mut out = BezPath::new();
    let mut from = 0.0;
    let close = segs
        .first()
        .zip(segs.last())
        .filter(|(f, l)| f.start().distance(l.end()) > 1e-9)
        .map(|(f, l)| PathSeg::Line(kurbo::Line::new(l.end(), f.start())));
    for s in segs.iter().copied().chain(close) {
        let l = s.arclen(ACC);
        let (x, y) = ((a - from).max(0.0), (b - from).min(l));
        if y > x + 1e-9 && l > 0.0 {
            let t = |d: f64| if d >= l { 1.0 } else { s.inv_arclen(d, ACC) };
            let part = s.subsegment(t(x)..t(y));
            if out.elements().is_empty() {
                out.move_to(part.start());
            }
            out.push(part.as_path_el());
        }
        from += l;
    }
    out
}

/// Open runs made longer straight on from their ends.
fn extend_ends(path: &BezPath, start: f64, end: f64) -> BezPath {
    let mut rs = runs(path);
    for (segs, closed) in rs.iter_mut().filter(|r| !r.1) {
        debug_assert!(!*closed);
        let way = |s: &PathSeg, last: bool| {
            let c = s.to_cubic();
            let (p, others) = if last { (c.p3, [c.p2, c.p1, c.p0]) } else { (c.p0, [c.p1, c.p2, c.p3]) };
            let from = others.into_iter().find(|q| q.distance(p) > 1e-9)?;
            Some((p, (p - from).normalize()))
        };
        if let Some((p, d)) = segs.first().and_then(|s| way(s, false)).filter(|_| start > 0.0) {
            segs.insert(0, PathSeg::Line(kurbo::Line::new(p + d * start, p)));
        }
        if let Some((p, d)) = segs.last().and_then(|s| way(s, true)).filter(|_| end > 0.0) {
            segs.push(PathSeg::Line(kurbo::Line::new(p, p + d * end)));
        }
    }
    from_runs(&rs)
}

/// Each run as a spiro curve through its nodes; with `corners`, one
/// begins anew at every node where the outline bends sharply.
fn spiro(path: &BezPath, corners: bool) -> BezPath {
    let mut out = BezPath::new();
    for (segs, closed) in runs(path) {
        let pts = nodes(&segs, closed);
        let n = pts.len();
        if n > 20_000 {
            out.extend(from_runs(&[(segs, closed)]));
            continue;
        }
        let sharp = |i: usize| {
            let (l, r) = (segs[(i + segs.len() - 1) % segs.len()], segs[i % segs.len()]);
            let (a, b) = (l.to_cubic(), r.to_cubic());
            let pick = |v: [Vec2; 3]| v.into_iter().find(|v| v.hypot() > 1e-9).unwrap_or_default();
            let u = pick([a.p3 - a.p2, a.p3 - a.p1, a.p3 - a.p0]);
            let v = pick([b.p1 - b.p0, b.p2 - b.p0, b.p3 - b.p0]);
            u.cross(v).atan2(u.dot(v)).abs() > 0.35
        };
        let breaks: Vec<usize> = match corners {
            true if closed => (0..n).filter(|i| sharp(*i)).collect(),
            true => (1..n - 1).filter(|i| sharp(*i)).collect(),
            false => Vec::new(),
        };
        if breaks.is_empty() {
            out.extend(crate::spiro::through(&pts, closed));
            continue;
        }
        let mut stops = breaks.clone();
        if closed {
            stops.push(breaks[0] + n);
        } else {
            stops.insert(0, 0);
            stops.push(n - 1);
        }
        for (k, w) in stops.windows(2).enumerate() {
            let part: Vec<Point> = (w[0]..=w[1]).map(|i| pts[i % n]).collect();
            let p = crate::spiro::through(&part, false);
            for el in p.elements().iter().skip(usize::from(k > 0)) {
                out.push(*el);
            }
        }
        if closed {
            out.close_path();
        }
    }
    out
}

struct Stitch {
    long: f64,
    gap: f64,
    angle: f64,
    /// How far each row's stitches start from the row before's, a share
    /// of a stitch.
    shift: f64,
    /// Rows sewn on in one thread, there and back.
    join: bool,
}

/// The outline filled with rows of stitches, a node at every needle
/// hole.
fn stitches(path: &BezPath, s: &Stitch) -> BezPath {
    let turn = Affine::rotate(-s.angle);
    let back = Affine::rotate(s.angle);
    let mut sides: Vec<(Point, Point)> = Vec::new();
    let (mut first, mut last) = (Point::ZERO, Point::ZERO);
    kurbo::flatten((turn * path.clone()).elements().iter().copied(), 0.01, |el| match el {
        PathEl::MoveTo(q) => {
            if last != first {
                sides.push((last, first));
            }
            (first, last) = (q, q);
        }
        PathEl::LineTo(q) => {
            sides.push((last, q));
            last = q;
        }
        _ => {
            sides.push((last, first));
            last = first;
        }
    });
    if last != first {
        sides.push((last, first));
    }
    let b = (turn * path.clone()).bounding_box();
    let rows = b.height() / s.gap;
    if !(rows >= 1.0) || rows * (b.width() / s.long + 2.0) > MAX_NODES as f64 {
        return path.clone();
    }
    let rows = rows as usize;
    // The sides by the row they begin at, so that each row looks only at
    // those it can meet.
    let y_of = |r: usize| b.y0 + (r as f64 + 0.5) * s.gap;
    let mut on: Vec<Vec<f64>> = vec![Vec::new(); rows];
    for (p, q) in sides {
        let (lo, hi) = if p.y < q.y { (p, q) } else { (q, p) };
        let from = ((lo.y - b.y0) / s.gap - 0.5).ceil().max(0.0) as usize;
        for (r, xs) in on.iter_mut().enumerate().skip(from) {
            let y = y_of(r);
            if y >= hi.y {
                break;
            }
            if y >= lo.y {
                xs.push(lo.x + (hi.x - lo.x) * (y - lo.y) / (hi.y - lo.y));
            }
        }
    }
    // Each thread: its holes, its last row's stretch and way.
    let mut done: Vec<Vec<Point>> = Vec::new();
    let mut open: Vec<(Vec<Point>, f64, f64, bool)> = Vec::new();
    for (r, xs) in on.iter_mut().enumerate() {
        xs.sort_by(f64::total_cmp);
        let y = y_of(r);
        let spans: Vec<(f64, f64)> = xs
            .chunks_exact(2)
            .map(|c| (c[0], c[1]))
            .filter(|c| c.1 - c.0 > 1e-6)
            .collect();
        let mut next = Vec::with_capacity(spans.len());
        for &(x0, x1) in &spans {
            let phase = (r as f64 * s.shift).fract() * s.long;
            let mut holes = vec![Point::new(x0, y)];
            let mut k = ((x0 - b.x0 - phase) / s.long).floor() + 1.0;
            loop {
                let x = b.x0 + phase + k * s.long;
                if x >= x1 - s.long * 0.1 {
                    break;
                }
                if x > x0 + s.long * 0.1 {
                    holes.push(Point::new(x, y));
                }
                k += 1.0;
            }
            holes.push(Point::new(x1, y));
            // One stretch under one stretch: the same thread goes on.
            let meets = |a: f64, b: f64| a < x1 && b > x0;
            let mut over = open.iter().enumerate().filter(|(_, o)| meets(o.1, o.2));
            let one = over.next().map(|(i, _)| i).filter(|_| over.next().is_none());
            let one = one.filter(|i| {
                let (a, b) = (open[*i].1, open[*i].2);
                s.join && spans.iter().filter(|c| a < c.1 && b > c.0).count() == 1
            });
            match one {
                Some(i) => {
                    let mut thread = std::mem::take(&mut open[i].0);
                    let rightward = !open[i].3;
                    if !rightward {
                        holes.reverse();
                    }
                    thread.extend(holes);
                    next.push((thread, x0, x1, rightward));
                }
                None => next.push((holes, x0, x1, true)),
            }
        }
        done.extend(open.into_iter().map(|o| o.0).filter(|t| !t.is_empty()));
        open = next;
    }
    done.extend(open.into_iter().map(|o| o.0));
    let mut out = BezPath::new();
    for t in done {
        out.extend(open_line(&t));
    }
    if out.elements().is_empty() {
        return path.clone();
    }
    back * out
}

/// The curves `rs` joined end to end into one closed outline, each turned
/// so its nearer end follows the one before; `nearest` also takes the
/// nearest curve next instead of the next one.
fn fill_between(rs: &[(Vec<PathSeg>, bool)], nearest: bool) -> BezPath {
    let mut rest: Vec<Vec<PathSeg>> = rs.iter().map(|r| r.0.clone()).collect();
    if rest.len() < 2 {
        return BezPath::new();
    }
    let ends = |s: &[PathSeg]| s.first().zip(s.last()).map(|(a, b)| (a.start(), b.end()));
    let far = |q: Point, s: &[PathSeg]| ends(s).map_or(f64::MAX, |(a, b)| q.distance(a).min(q.distance(b)));
    let mut out = BezPath::new();
    let mut at: Option<Point> = None;
    while !rest.is_empty() {
        let i = match at {
            Some(q) if nearest => (0..rest.len())
                .min_by(|a, b| far(q, &rest[*a]).total_cmp(&far(q, &rest[*b])))
                .unwrap_or(0),
            _ => 0,
        };
        let mut s = rest.remove(i);
        let Some((a, b)) = ends(&s) else { continue };
        // The first curve ends where the next one is nearer.
        let turn = match at {
            Some(q) => q.distance(b) < q.distance(a),
            None => rest.first().is_some_and(|_| {
                let d = |q: Point| rest.iter().map(|r| far(q, r)).fold(f64::MAX, f64::min);
                d(a) < d(b)
            }),
        };
        if turn {
            s = s.iter().rev().map(|g| g.reverse()).collect();
        }
        for g in &s {
            match at {
                None => out.move_to(g.start()),
                Some(q) if q.distance(g.start()) > 1e-9 => out.line_to(g.start()),
                _ => {}
            }
            out.push(g.as_path_el());
            at = Some(g.end());
        }
    }
    out.close_path();
    out
}

/// A curve from `on`, a point of another curve, to the end `end` of an
/// open one that leaves it going `away`; `round` 0 is straight.
fn lead_in(on: Point, end: Point, away: Vec2, round: f64) -> PathSeg {
    let d = on.distance(end);
    if round <= 0.0 || d < 1e-9 {
        return PathSeg::Line(kurbo::Line::new(on, end));
    }
    let reach = end - away * (d * round * 0.66);
    PathSeg::Cubic(kurbo::CubicBez::new(on, on.lerp(reach, 0.66), reach, end))
}

/// The direction a segment sets off in (`back`: comes in from its end,
/// looking back).
fn heading(s: &PathSeg, back: bool) -> Vec2 {
    let c = s.to_cubic();
    let q = if back { [c.p3, c.p2, c.p1, c.p0] } else { [c.p0, c.p1, c.p2, c.p3] };
    q[1..]
        .iter()
        .map(|w| *w - q[0])
        .find(|v| v.hypot() > 1e-9)
        .map_or(Vec2::ZERO, |v| v.normalize())
}

/// Dashes laid on each segment by itself, so they meet its nodes: `n` of
/// them, the gaps `gap` of each dash and gap together. `whole` puts half
/// a dash at each node, so corners show whole.
fn node_dashes(path: &BezPath, n: usize, gap: f64, whole: bool) -> BezPath {
    let mut out = BezPath::new();
    let mut made = 0;
    for (segs, closed) in runs(path) {
        let mut segs = segs;
        if let (true, Some(f), Some(l)) = (closed, segs.first().copied(), segs.last().copied()) {
            if l.end().distance(f.start()) > 1e-9 {
                segs.push(PathSeg::Line(kurbo::Line::new(l.end(), f.start())));
            }
        }
        for s in segs {
            made += n + 1;
            if made > MAX_NODES / 4 {
                return out;
            }
            let l = s.arclen(1e-3);
            if whole {
                let step = l / n as f64;
                let half = step * (1.0 - gap) / 2.0;
                for i in 0..=n {
                    let m = step * i as f64;
                    out.extend(cut_run(&[s], (m - half).max(0.0), (m + half).min(l)));
                }
            } else {
                let r = gap / (1.0 - gap);
                let dash = l / (n as f64 + (n as f64 - 1.0) * r);
                for i in 0..n {
                    let m = dash * (1.0 + r) * i as f64;
                    out.extend(cut_run(&[s], m, (m + dash).min(l)));
                }
            }
        }
    }
    out
}

/// The side of an outline next to a corner, carried on past it: a
/// straight line or the circle the curve bends along there.
#[derive(Clone, Copy)]
enum Carried {
    Line(Point, Vec2),
    Round(Point, f64),
}

/// How a segment bends at its start (`end`: at its end): 1 / radius,
/// above 0 to the left.
fn bend_at(s: &PathSeg, end: bool) -> f64 {
    let c = s.to_cubic();
    let (d1, d2) = if end {
        (3.0 * (c.p3 - c.p2), 6.0 * (c.p3.to_vec2() - 2.0 * c.p2.to_vec2() + c.p1.to_vec2()))
    } else {
        (3.0 * (c.p1 - c.p0), 6.0 * (c.p2.to_vec2() - 2.0 * c.p1.to_vec2() + c.p0.to_vec2()))
    };
    let l = d1.hypot();
    if l < 1e-9 {
        0.0
    } else {
        d1.cross(d2) / l.powi(3)
    }
}

fn meets(a: Carried, b: Carried) -> Vec<Point> {
    let line_round = |p: Point, d: Vec2, c: Point, r: f64| {
        let m = p + d * (c - p).dot(d);
        let h = r * r - (m - c).hypot2();
        if h < 0.0 {
            Vec::new()
        } else {
            vec![m + d * h.sqrt(), m - d * h.sqrt()]
        }
    };
    match (a, b) {
        (Carried::Line(p, d), Carried::Line(q, e)) => {
            let k = d.cross(e);
            if k.abs() < 1e-9 {
                Vec::new()
            } else {
                vec![p + d * ((q - p).cross(e) / k)]
            }
        }
        (Carried::Line(p, d), Carried::Round(c, r)) | (Carried::Round(c, r), Carried::Line(p, d)) => {
            line_round(p, d, c, r)
        }
        (Carried::Round(c, r), Carried::Round(k, s)) => {
            let v = k - c;
            let l = v.hypot();
            if l < 1e-9 {
                return Vec::new();
            }
            let a = (r * r - s * s + l * l) / (2.0 * l);
            line_round(c + v / l * a, Vec2::new(-v.y, v.x) / l, c, r)
        }
    }
}

/// The outline `width` wide of `path` as a closed shape, its corners
/// drawn by carrying both sides on until they meet: along the curves'
/// own bend (`arcs`) or straight. A corner reaching more than `limit`
/// widths out is cut flat.
fn corner_joins(path: &BezPath, width: f64, arcs: bool, limit: f64) -> BezPath {
    let style = kurbo::Stroke::new(width)
        .with_join(kurbo::Join::Bevel)
        .with_caps(kurbo::Cap::Butt);
    let body = kurbo::stroke(path.elements().iter().copied(), &style, &Default::default(), 1e-3);
    let mut parts = vec![(body, crate::shaping::FillRule::NonZero)];
    let h = width / 2.0;
    for (mut segs, closed) in runs(path) {
        if let (true, Some(f), Some(l)) = (closed, segs.first().copied(), segs.last().copied()) {
            if l.end().distance(f.start()) > 1e-9 {
                segs.push(PathSeg::Line(kurbo::Line::new(l.end(), f.start())));
            }
        }
        let n = segs.len();
        for i in 0..if closed { n } else { n.saturating_sub(1) } {
            let (u, v) = (segs[i], segs[(i + 1) % n]);
            let at = u.end();
            let (t1, t2) = (-heading(&u, true), heading(&v, false));
            let turn = t1.cross(t2);
            if turn.abs() < 1e-6 {
                continue;
            }
            // Outside of the corner: the right of a turn to the left.
            let side = if turn > 0.0 { -1.0 } else { 1.0 };
            let left = |t: Vec2| Vec2::new(-t.y, t.x);
            let (a, b) = (at + left(t1) * (side * h), at + left(t2) * (side * h));
            let carried = |t: Vec2, k: f64, q: Point| {
                if !arcs || k.abs() < 1e-6 {
                    return Carried::Line(q, t);
                }
                let c = at + left(t) / k;
                Carried::Round(c, c.distance(q))
            };
            let (ca, cb) = (carried(t1, bend_at(&u, true), a), carried(t2, bend_at(&v, false), b));
            let good = |x: &Point| {
                (*x - a).dot(t1) > -1e-9 && (b - *x).dot(t2) > -1e-9 && x.distance(at) <= limit * width
            };
            let Some(x) = meets(ca, cb)
                .into_iter()
                .filter(good)
                .min_by(|p, q| p.distance(at).total_cmp(&q.distance(at)))
            else {
                continue;
            };
            let mut patch = BezPath::new();
            patch.move_to(at);
            patch.line_to(a);
            let mut along = |from: Point, to: Point, c: Carried| match c {
                Carried::Round(m, r) if r > 1e-6 => {
                    let start = (from - m).atan2();
                    let mut sweep = (to - m).atan2() - start;
                    if sweep > std::f64::consts::PI {
                        sweep -= std::f64::consts::TAU;
                    } else if sweep < -std::f64::consts::PI {
                        sweep += std::f64::consts::TAU;
                    }
                    let arc = kurbo::Arc::new(m, (r, r), start, sweep, 0.0);
                    arc.to_cubic_beziers(1e-3, |p, q, e| patch.curve_to(p, q, e));
                    patch.line_to(to);
                }
                _ => patch.line_to(to),
            };
            along(a, x, ca);
            along(x, b, cb);
            patch.close_path();
            parts.push((patch, crate::shaping::FillRule::NonZero));
        }
    }
    crate::shaping::weld_all(&parts)
}

/// The curve `segs` laid on each guide line in place of the line from its
/// own first node to its last, `steps` times over.
fn guide_fractal(segs: &[PathSeg], closed: bool, guides: &[(Point, Point)], steps: u32, keep: bool) -> BezPath {
    let own = from_runs(&[(segs.to_vec(), closed)]);
    let Some((mut a, mut z)) = segs.first().zip(segs.last()).map(|(f, l)| (f.start(), l.end())) else {
        return own;
    };
    // A closed curve is measured along its foot.
    if closed || a.distance(z) < 1e-9 {
        let b = own.bounding_box();
        (a, z) = (Point::new(b.x0, b.y0), Point::new(b.x1, b.y0));
    }
    let across = z - a;
    if across.hypot() < 1e-9 || guides.is_empty() {
        return own;
    }
    let maps: Vec<Affine> = guides
        .iter()
        .map(|(p, q)| {
            let d = *q - *p;
            Affine::translate(p.to_vec2())
                * Affine::rotate(d.atan2() - across.atan2())
                * Affine::scale(d.hypot() / across.hypot())
                * Affine::translate(-a.to_vec2())
        })
        .collect();
    let mut now = vec![Affine::IDENTITY];
    let mut out = BezPath::new();
    let mut total = 0;
    for step in 0..=steps {
        total += now.len() * segs.len();
        if total > MAX_NODES / 2 {
            break;
        }
        if step == steps || keep {
            now.iter().for_each(|m| out.extend(*m * own.clone()));
        }
        if step < steps {
            if now.len() * maps.len() * segs.len() > MAX_NODES / 2 {
                if !keep {
                    now.iter().for_each(|m| out.extend(*m * own.clone()));
                }
                break;
            }
            now = now.iter().flat_map(|m| maps.iter().map(move |g| *g * *m)).collect();
        }
    }
    out
}

/// Every side of `base` in turn replaced by the whole `pattern`, laid
/// from the side's start to its end, `steps` times over. `flip` mirrors
/// every other copy; `keep` leaves each step's drawing.
fn own_fractal(pattern: &[PathSeg], base: &(Vec<PathSeg>, bool), steps: u32, flip: bool, keep: bool) -> BezPath {
    let whole = || from_runs(std::slice::from_ref(base));
    let (Some(a), Some(z)) = (pattern.first().map(|s| s.start()), pattern.last().map(|s| s.end())) else {
        return whole();
    };
    let across = z - a;
    if across.hypot() < 1e-9 {
        return whole();
    }
    // Takes the pattern's ends onto a side's.
    let onto = |p: Point, q: Point, mirrored: bool| -> Affine {
        let d = q - p;
        let k = d.hypot() / across.hypot();
        let m = if mirrored { Affine::scale_non_uniform(1.0, -1.0) } else { Affine::IDENTITY };
        Affine::translate(p.to_vec2())
            * Affine::rotate(d.atan2())
            * Affine::scale(k)
            * m
            * Affine::rotate(-across.atan2())
            * Affine::translate(-a.to_vec2())
    };
    let mut sides: Vec<(Point, Point, bool)> = nodes(&base.0, base.1)
        .windows(2)
        .map(|w| (w[0], w[1], false))
        .collect();
    if let (true, Some(f), Some(l)) = (base.1, base.0.first(), base.0.last()) {
        let end = if l.end().distance(f.start()) > 1e-6 { l.end() } else { l.start() };
        sides.push((end, f.start(), false));
    }
    let own = base.0.as_slice() == pattern;
    let mut out = if keep { whole() } else { BezPath::new() };
    // The pattern drawn once is the curve itself: its first step.
    for step in u32::from(own)..steps {
        if sides.len() * pattern.len() > MAX_NODES / 4 {
            if !keep {
                break;
            }
            return out;
        }
        let last = step + 1 == steps;
        if last || keep {
            let mut one: Vec<PathSeg> = Vec::with_capacity(sides.len() * pattern.len());
            for (p, q, m) in &sides {
                let t = onto(*p, *q, *m);
                one.extend(pattern.iter().map(|s| t * *s));
            }
            out.extend(from_runs(&[(one, base.1)]));
        }
        if !last {
            sides = sides
                .iter()
                .flat_map(|(p, q, m)| {
                    let t = onto(*p, *q, *m);
                    pattern
                        .iter()
                        .enumerate()
                        .map(move |(i, s)| (t * s.start(), t * s.end(), *m != (flip && i % 2 == 1)))
                })
                .collect();
        }
    }
    if out.elements().is_empty() {
        whole()
    } else {
        out
    }
}

impl Op {
    /// Whether the effect can stay live on an object: those that make
    /// curves alone, no texts.
    pub fn can_live(self) -> bool {
        Op::PATHS.contains(&self) && !matches!(self, Op::Numbers | Op::Measure | Op::CornerJoins)
    }
}

impl PathFx {
    /// Every length `f` times as long (an object made bigger).
    pub fn scale(&mut self, f: f64) {
        for (p, v) in self.op.params().iter().zip(self.values.iter_mut()) {
            if p.kind == Kind::Length {
                *v = (*v * f).clamp(p.lo, p.hi);
            }
        }
    }
}

/// What a live path effect draws in place of `path`: the outline changed,
/// or the outline with the curves the effect adds. `b` is the box of the
/// whole object, `dash` the outline's dashes and gaps.
pub fn live_outline(fx: &PathFx, path: &BezPath, b: Rect, dash: &[f64]) -> BezPath {
    if !fx.op.can_live() || path.elements().is_empty() || !path.is_finite() {
        return path.clone();
    }
    if fx.op == Op::Rubber {
        return rubber(path, b, fx.v(0) / 100.0, fx.v(1) / 100.0);
    }
    let src = Source {
        path: path.clone(),
        dash: dash.to_vec(),
    };
    let unit = UnitName {
        name: String::new(),
        mm: 1.0,
    };
    let made = compute(fx, &[src], &unit);
    let mut out = match made.changed.into_iter().next() {
        Some(p) if !p.elements().is_empty() => p,
        _ => path.clone(),
    };
    for (p, _) in made.added {
        out.extend(p);
    }
    if out.is_finite() {
        out
    } else {
        path.clone()
    }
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
        Op::Simplify => out.changed = each(&mut |s| simplify(&s.path, fx.v(0))),
        Op::SmoothNodes => out.changed = each(&mut |s| smooth_nodes(&s.path, fx.v(0) / 100.0)),
        Op::Knot => out.changed = each(&mut |s| knot(&s.path, fx.v(0), fx.on(1))),
        Op::Extend => out.changed = each(&mut |s| extend_ends(&s.path, fx.v(0), fx.v(1))),
        Op::Spiro => out.changed = each(&mut |s| spiro(&s.path, fx.on(0))),
        Op::Stitches => {
            let s = Stitch {
                long: fx.v(0),
                gap: fx.v(1),
                angle: fx.v(2).to_radians(),
                shift: fx.v(3) / 100.0,
                join: fx.on(4),
            };
            out.changed = each(&mut |src| stitches(&src.path, &s));
        }
        Op::OwnFractal => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            // The first open curve is the pattern; a drawing of that one
            // curve alone grows from itself.
            if let Some(k) = rs.iter().position(|r| !r.1) {
                let pattern = rs[k].0.clone();
                let alone = rs.len() == 1;
                let mut at = 0;
                out.changed = each(&mut |s| {
                    let mut p = BezPath::new();
                    for r in runs(&s.path) {
                        if at == k && !alone {
                            p.extend(from_runs(&[r]));
                        } else {
                            p.extend(own_fractal(&pattern, &r, fx.v(0) as u32, fx.on(1), fx.on(2)));
                        }
                        at += 1;
                    }
                    p
                });
            }
        }
        Op::FillBetween => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            let made = fill_between(&rs, !fx.on(0));
            if !made.elements().is_empty() {
                out.added.push((made, true));
            }
        }
        Op::Attach => {
            // The first open curve is drawn on to the next curve and to
            // the last one.
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            let k = rs.iter().position(|r| !r.1);
            let others: Vec<usize> = (0..rs.len()).filter(|i| Some(*i) != k).collect();
            if let (Some(k), Some(first), Some(last)) = (k, others.first(), others.last()) {
                let spot = |i: usize, share: f64| {
                    let w = Walk::new(&rs[i].0, rs[i].1);
                    w.get(w.len() * share / 100.0).map(|p| p.0)
                };
                let round = fx.v(4) / 100.0;
                let mut segs = rs[k].0.clone();
                if let (true, Some(on), Some(s)) = (fx.on(0), spot(*first, fx.v(1)), segs.first().copied()) {
                    segs.insert(0, lead_in(on, s.start(), heading(&s, false), round));
                }
                if let (true, Some(on), Some(s)) = (fx.on(2), spot(*last, fx.v(3)), segs.last().copied()) {
                    segs.push(lead_in(on, s.end(), heading(&s, true), round).reverse());
                }
                let mut at = 0;
                out.changed = each(&mut |s| {
                    let mut p = BezPath::new();
                    for r in runs(&s.path) {
                        p.extend(from_runs(&[if at == k { (segs.clone(), false) } else { r }]));
                        at += 1;
                    }
                    p
                });
            }
        }
        Op::TwoNodes => {
            let n = all_nodes(src);
            let pick = |v: f64| match v as usize {
                0 => n.last(),
                i => n.get(i - 1).or(n.last()),
            };
            if let (Some(a), Some(b)) = (pick(fx.v(0)).copied(), pick(fx.v(1)).copied()) {
                let d = b - a;
                if d.hypot() > 1e-9 {
                    let k = fx.v(2) / d.hypot();
                    let size = if fx.on(4) { Affine::scale(k) } else { Affine::scale_non_uniform(k, 1.0) };
                    let t = Affine::translate(a.to_vec2())
                        * Affine::rotate(fx.v(3).to_radians())
                        * size
                        * Affine::rotate(-d.atan2())
                        * Affine::translate(-a.to_vec2());
                    out.changed = each(&mut |s| t * s.path.clone());
                }
            }
        }
        Op::GuideFractal => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            if let Some(((segs, closed), guides)) = rs.split_first() {
                let lines: Vec<(Point, Point)> = guides
                    .iter()
                    .filter_map(|(g, _)| Some((g.first()?.start(), g.last()?.end())))
                    .filter(|(p, q)| p.distance(*q) > 1e-9)
                    .collect();
                if !lines.is_empty() {
                    out.added
                        .push((guide_fractal(segs, *closed, &lines, fx.v(0) as u32, fx.on(1)), *closed));
                }
            }
        }
        Op::NodeDashes => {
            out.changed = each(&mut |s| node_dashes(&s.path, fx.v(0) as usize, fx.v(1) / 100.0, fx.on(2)));
        }
        Op::CornerJoins => {
            for s in src {
                let made = corner_joins(&s.path, fx.v(0), !fx.on(1), fx.v(2));
                if !made.elements().is_empty() {
                    out.added.push((made, true));
                }
            }
        }
        Op::Between => {
            let rs: Vec<_> = src.iter().flat_map(|s| runs(&s.path)).collect();
            if let [a, b, ..] = rs.as_slice() {
                let made = between(a, b, fx.v(0) as usize);
                if !made.elements().is_empty() {
                    out.added.push((made, a.1 && b.1));
                }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{evaluate, Effect};
    use crate::{Shape, ShapeId, ShapeKind};

    fn fx(op: Op, v: &[f64]) -> PathFx {
        let mut f = PathFx::new(op);
        for (a, b) in f.values.iter_mut().zip(v) {
            *a = *b;
        }
        f
    }
    fn line(p: &[(f64, f64)]) -> BezPath {
        open_line(&p.iter().map(|q| Point::new(q.0, q.1)).collect::<Vec<_>>())
    }
    fn live(f: &PathFx, p: &BezPath) -> BezPath {
        live_outline(f, p, p.bounding_box(), &[])
    }
    fn long(p: &BezPath) -> f64 {
        p.segments().map(|s| s.arclen(1e-4)).sum()
    }

    #[test]
    fn a_knot_cuts_one_strand_a_crossing() {
        // Crosses itself once.
        let loop_ = line(&[(0.0, 0.0), (20.0, 20.0), (20.0, 0.0), (0.0, 20.0)]);
        let cut = live(&fx(Op::Knot, &[2.0, 0.0]), &loop_);
        assert_eq!(runs(&cut).len(), 2);
        assert!((long(&loop_) - long(&cut) - 2.0).abs() < 1e-3);
        let other = live(&fx(Op::Knot, &[2.0, 1.0]), &loop_);
        assert_eq!(runs(&other).len(), 2);
        assert_ne!(cut, other);
        // A plain box crosses nothing: it stays as it is.
        let b = Rect::new(0.0, 0.0, 5.0, 5.0).to_path(1e-3);
        assert_eq!(live(&fx(Op::Knot, &[2.0, 0.0]), &b), b);
        // A five-pointed star drawn in one go: five crossings, woven.
        let mut star = BezPath::new();
        for i in 0..5 {
            let p = Point::ORIGIN + Vec2::from_angle(i as f64 * 2.0 * std::f64::consts::TAU / 5.0) * 30.0;
            if i == 0 {
                star.move_to(p);
            } else {
                star.line_to(p);
            }
        }
        star.close_path();
        let cut = live(&fx(Op::Knot, &[1.0, 0.0]), &star);
        assert_eq!(runs(&cut).len(), 5);
        assert!((long(&star) - long(&cut) - 5.0).abs() < 1e-3);
    }

    #[test]
    fn curves_between_two_lie_between_them() {
        let mut two = line(&[(0.0, 0.0), (10.0, 0.0)]);
        // The other way round: they still do not cross.
        two.extend(line(&[(10.0, 8.0), (0.0, 8.0)]));
        let all = live(&fx(Op::Between, &[3.0]), &two);
        let rs = runs(&all);
        assert_eq!(rs.len(), 5);
        for (k, r) in rs[2..].iter().enumerate() {
            let y = 2.0 * (k + 1) as f64;
            assert!(r.0.iter().all(|s| (s.start().y - y).abs() < 1e-6), "{k}");
            assert!((r.0[0].start().x).abs() < 1e-6);
        }
    }

    #[test]
    fn simplify_smooth_and_longer_ends() {
        let round = Circle::new((0.0, 0.0), 10.0).to_path(1e-3);
        let many = split_long(&round, 0.5);
        let few = live(&fx(Op::Simplify, &[0.05]), &many);
        assert!(few.elements().len() * 3 < many.elements().len(), "{}", few.elements().len());
        assert!((few.area().abs() - round.area().abs()).abs() < 2.0);
        assert!(runs(&few)[0].1);
        let corner = line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]);
        let s = live(&fx(Op::SmoothNodes, &[100.0]), &corner);
        assert!(s.segments().all(|s| matches!(s, PathSeg::Cubic(_))));
        assert_eq!(nodes(&runs(&s)[0].0, false), nodes(&runs(&corner)[0].0, false));
        let straight = live(&fx(Op::SmoothNodes, &[0.0]), &corner);
        assert!((long(&straight) - 20.0).abs() < 1e-6);
        let more = live(&fx(Op::Extend, &[5.0, 2.0]), &corner);
        assert_eq!(more.bounding_box(), Rect::new(-5.0, 0.0, 10.0, 12.0));
        let b = Rect::new(0.0, 0.0, 5.0, 5.0).to_path(1e-3);
        assert_eq!(long(&live(&fx(Op::Extend, &[5.0, 2.0]), &b)), 20.0);
    }

    /// Any value from a file, on any outline: no panic, only numbers.
    #[test]
    fn stitches_fill_the_shape_with_rows() {
        let b = Rect::new(0.0, 0.0, 20.0, 10.0).to_path(1e-3);
        let sewn = live(&fx(Op::Stitches, &[4.0, 1.0, 0.0, 50.0, 1.0]), &b);
        // One thread there and back, ten rows.
        let rs = runs(&sewn);
        assert_eq!(rs.len(), 1);
        assert!((long(&sewn) - (10.0 * 20.0 + 9.0)).abs() < 1e-6);
        assert!(rs[0].0.iter().all(|s| s.arclen(1e-6) < 4.0 * 1.2));
        let rows = live(&fx(Op::Stitches, &[4.0, 1.0, 30.0, 50.0, 0.0]), &b);
        assert!(runs(&rows).len() > 10);
        assert!(b.bounding_box().inflate(1e-6, 1e-6).contains_rect(rows.bounding_box()));
        // A hole stays open.
        let mut ring = Circle::new((0.0, 0.0), 10.0).to_path(1e-3);
        ring.extend(Circle::new((0.0, 0.0), 5.0).to_path(1e-3));
        let sewn = live(&fx(Op::Stitches, &[3.0, 0.5, 20.0, 33.0, 1.0]), &ring);
        for s in sewn.segments() {
            assert!(s.eval(0.5).to_vec2().hypot() > 4.7, "{s:?}");
        }
    }

    #[test]
    fn a_curve_makes_a_fractal_of_itself() {
        // Koch's curve from its own first step.
        let h = 3f64.sqrt() / 2.0;
        let koch = line(&[(0.0, 0.0), (1.0, 0.0), (1.5, h), (2.0, 0.0), (3.0, 0.0)]);
        for (n, sides) in [(1.0, 4), (2.0, 16), (3.0, 64)] {
            let f = live(&fx(Op::OwnFractal, &[n, 0.0, 0.0]), &koch);
            assert_eq!(f.segments().count(), sides);
            assert!((long(&f) - 3.0 * (4f64 / 3.0).powf(n)).abs() < 1e-6);
        }
        // On a triangle drawn beside it: the snowflake.
        let mut both = koch.clone();
        both.extend(polygon(&[Point::new(5.0, 0.0), Point::new(6.5, 3.0 * h), Point::new(8.0, 0.0)]));
        let f = live(&fx(Op::OwnFractal, &[2.0, 0.0, 0.0]), &both);
        let rs = runs(&f);
        assert_eq!(rs.iter().map(|r| r.0.len()).collect::<Vec<_>>(), vec![4, 48]);
        assert!(rs[1].1);
    }

    #[test]
    fn live_effects_take_any_value() {
        let mut open = BezPath::new();
        open.move_to((0.0, 0.0));
        open.curve_to((10.0, 30.0), (30.0, -10.0), (50.0, 20.0));
        let dot = line(&[(3.0, 3.0), (3.0, 3.0)]);
        let paths = [BezPath::new(), open, dot, Circle::new((0.0, 0.0), 9.0).to_path(1e-3)];
        for op in Op::ALL {
            let n = op.params().len();
            for v in [op.defaults(), vec![], vec![f64::NAN; n], vec![1e30; n], vec![-1e30; n]] {
                for p in &paths {
                    assert!(live(&PathFx { op, values: v.clone() }, p).is_finite(), "{op:?}");
                }
            }
        }
    }

    #[test]
    fn it_stays_live_saves_and_grows_with_the_object() {
        let path = line(&[(0.0, 0.0), (10.0, 0.0)]);
        let mut s = Shape::new(ShapeId(1), ShapeKind::Path { path: path.clone(), closed: false });
        s.effects.push(Effect::LivePath(fx(Op::Extend, &[5.0, 0.0])));
        s.effects.push(Effect::LivePath(fx(Op::AddNodes, &[1.0])));
        let drawn = evaluate(&s).main.local_path();
        assert_eq!(drawn.bounding_box().x0, -5.0);
        assert!(drawn.elements().len() > 15);
        assert_eq!(s.local_path(), path);
        let text = serde_json::to_string(&s).unwrap();
        assert!(text.contains("\"livepath\"") && text.contains("add_nodes"), "{text}");
        let back: Shape = serde_json::from_str(&text).unwrap();
        assert_eq!(back.effects, s.effects);
        s.scale_effects(2.0);
        assert_eq!(s.effects[0], Effect::LivePath(fx(Op::Extend, &[10.0, 0.0])));
    }

    #[test]
    fn live_dashes_follow_the_outline() {
        let mut s = Shape::new(
            ShapeId(1),
            ShapeKind::Path { path: line(&[(0.0, 0.0), (30.0, 0.0)]), closed: false },
        );
        s.stroke = Some(crate::Stroke {
            width: 1.0,
            dash: vec![4.0, 2.0],
            ..crate::Stroke::hairline(crate::Color::BLACK)
        });
        s.effects.push(Effect::LivePath(PathFx::new(Op::Dashes)));
        let drawn = evaluate(&s).main;
        assert!(drawn.stroke.as_ref().unwrap().dash.is_empty());
        assert!(runs(&drawn.local_path()).len() >= 4);
        assert_eq!(s.stroke.as_ref().unwrap().dash, [4.0, 2.0]);
    }

    fn made(op: Op, paths: &[&str], set: &[(usize, f64)]) -> Made {
        let mut fx = PathFx::new(op);
        set.iter().for_each(|(i, v)| fx.values[*i] = *v);
        let src: Vec<Source> = paths
            .iter()
            .map(|d| Source { path: BezPath::from_svg(d).expect("svg"), dash: vec![] })
            .collect();
        compute(&fx, &src, &UnitName { name: String::new(), mm: 1.0 })
    }

    #[test]
    fn curves_fill_the_space_between_them() {
        let m = made(Op::FillBetween, &["M0,0 L10,0", "M0,10 L10,10"], &[]);
        assert!((m.added[0].0.area().abs() - 100.0).abs() < 1e-6);
        // Three sides given in any order still go round once.
        let m = made(Op::FillBetween, &["M0,0 L10,0", "M0,10 L0,1", "M10,1 L10,10"], &[]);
        assert!((m.added[0].0.area().abs() - 100.0).abs() < 1e-6);
        assert!(made(Op::FillBetween, &["M0,0 L10,0"], &[]).added.is_empty());
    }

    #[test]
    fn a_curve_grows_on_to_the_others() {
        let m = made(Op::Attach, &["M3,5 L7,5", "M0,0 L0,10", "M10,0 L10,10"], &[]);
        let r = &runs(&m.changed[0])[0].0;
        assert_eq!((r[0].start(), r[r.len() - 1].end()), (Point::new(0.0, 5.0), Point::new(10.0, 5.0)));
        assert_eq!(m.changed[1], BezPath::from_svg("M0,0 L0,10").expect("svg"));
    }

    #[test]
    fn two_nodes_place_the_drawing() {
        let m = made(Op::TwoNodes, &["M0,0 L10,0 L10,5"], &[(1, 2.0), (2, 20.0), (3, 90.0)]);
        let n = all_nodes(&[Source { path: m.changed[0].clone(), dash: vec![] }]);
        assert!(n[1].distance(Point::new(0.0, 20.0)) < 1e-9 && n[2].distance(Point::new(-10.0, 20.0)) < 1e-9);
        let m = made(Op::TwoNodes, &["M0,0 L10,0 L10,5"], &[(1, 2.0), (2, 20.0), (4, 0.0)]);
        let n = all_nodes(&[Source { path: m.changed[0].clone(), dash: vec![] }]);
        assert!(n[2].distance(Point::new(20.0, 5.0)) < 1e-9, "only longer: {n:?}");
    }

    #[test]
    fn a_curve_repeats_on_guide_lines() {
        let m = made(Op::GuideFractal, &["M0,0 L9,0", "M0,0 L3,0", "M6,0 L9,0"], &[(0, 2.0)]);
        let mut x: Vec<(f64, f64)> = runs(&m.added[0].0).iter().map(|r| (r.0[0].start().x, r.0[0].end().x)).collect();
        x.sort_by(|a, b| a.0.total_cmp(&b.0));
        let want = [(0.0, 1.0), (2.0, 3.0), (6.0, 7.0), (8.0, 9.0)];
        assert!(x.len() == 4 && x.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9), "{x:?}");
    }

    #[test]
    fn dashes_meet_every_node() {
        let len = |m: &Made| runs(&m.changed[0]).iter().map(|r| r.0.iter().map(|s| s.arclen(1e-6)).sum::<f64>()).sum::<f64>();
        let square = "M0,0 L10,0 L10,10 L0,10 Z";
        for whole in [0.0, 1.0] {
            let m = made(Op::NodeDashes, &[square], &[(0, 4.0), (2, whole)]);
            for c in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
                let c = Point::from(c);
                assert!(runs(&m.changed[0]).iter().any(|r| r.0[0].start().distance(c) < 1e-6));
            }
            if whole > 0.5 {
                assert!((len(&m) - 20.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn corners_are_drawn_out_until_the_sides_meet() {
        let b = |d: &str, set: &[(usize, f64)]| made(Op::CornerJoins, &[d], set).added[0].0.bounding_box();
        // A right angle: the outer point is half a width out both ways.
        let r = b("M0,0 L20,0 L20,20", &[(0, 4.0), (1, 1.0)]);
        assert!((r.x1 - 22.0).abs() < 0.01 && (r.y0 + 2.0).abs() < 0.01, "{r:?}");
        // A sharp corner past the limit is cut flat.
        let sharp = "M0,0 L20,1 L0,2";
        assert!(b(sharp, &[(0, 4.0), (1, 1.0), (2, 100.0)]).x1 > b(sharp, &[(0, 4.0), (1, 1.0), (2, 1.0)]).x1 + 5.0);
        // Two arcs of circles: their sides go on round and meet nearer
        // than straight ones would.
        let arcs = "M0,0 C0,11 9,20 20,20 C9,20 0,29 0,40";
        let (bent, straight) = (b(arcs, &[(0, 4.0), (2, 50.0)]), b(arcs, &[(0, 4.0), (1, 1.0), (2, 50.0)]));
        assert!(bent.is_finite() && straight.is_finite());
        let lens = "M0,0 C8,0 16,4 20,10 C16,16 8,20 0,20";
        let (bent, straight) = (b(lens, &[(0, 4.0), (2, 50.0)]), b(lens, &[(0, 4.0), (1, 1.0), (2, 50.0)]));
        assert!(bent.x1 > 21.0 && bent.x1 < straight.x1, "{bent:?} {straight:?}");
    }
}
