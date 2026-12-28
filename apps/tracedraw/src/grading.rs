//! Studio and Modules > Footwear > Grading: size grading of shoe
//! pieces (gradeamento), the way the dedicated footwear CADs do it
//! and a general vector editor does not. Grading is not a plain
//! scale: the length grows by the point system's step, the cross
//! direction grows by the width step in the middle of the piece, by
//! the small height step at its top band, and not at all at its
//! bottom band while the heel band is fixed (the heel height does
//! not grade). Each point of the piece moves in proportion to its
//! distance from the grading origin, axis by axis.
//!
//! The defaults come from the trade's own tables (SENAI, CTC,
//! GB/T 3293); `docs/behavior/grading.md` gives them, their sources
//! and the places the sources disagree. Every value is a field the
//! user can change, and a set of values can be kept as a named
//! preset in the settings.
//!
//! The graded copies are new Path objects holding the graded
//! outlines (the same page-space outlines TraceCut cuts by), on a
//! layer of their own or on one new page per size; the originals are
//! not touched. Everything goes through commands, so a grading run
//! is undoable. All lengths in millimetres.

use crate::ui::btn_icons::IconUi as _;
use crate::app::App;
use serde::{Deserialize, Serialize};
use tracedraw_core::geometry::Shape as _;
use tracedraw_core::{
    geometry::{BezPath, PathEl, Point, Rect},
    Command, Fill, Shape, ShapeId,
};

/// The French (Paris) point: one full size of length, millimetres.
/// SENAI writes 6.66; the French and German sources write 6.67
/// (two thirds of a centimetre). The behaviour doc keeps both.
pub const FRENCH_POINT_MM: f64 = 6.67;

/// The English point (barleycorn): one full size of length, a third
/// of an inch. The American (Brannock) system uses the same step.
pub const ENGLISH_POINT_MM: f64 = 8.47;

/// The Chinese last series (GB/T 3293-2017): one full size of
/// length, millimetres (sizes are foot lengths in millimetres).
pub const CHINESE_STEP_MM: f64 = 10.0;

/// Perimeter (girth) step of the French system, adult, per size.
pub const FRENCH_PERIMETER_MM: f64 = 5.0;

/// Perimeter step of the English and American systems, per size:
/// the theoretical quarter inch. English practice rounds it to
/// 6.0 mm (the behaviour doc says so).
pub const ENGLISH_PERIMETER_MM: f64 = 6.35;

/// Perimeter step of the Chinese series, per size.
pub const CHINESE_PERIMETER_MM: f64 = 7.0;

/// Sole (tread) width step of the French system, per size (CTC).
pub const FRENCH_WIDTH_MM: f64 = 3.33;

/// Width step of the English and American systems on the whole
/// upper, per size: twice the 2.12 mm the half pattern grades by.
pub const ENGLISH_WIDTH_MM: f64 = 4.24;

/// Width step of the Chinese series, per size (ISO/TR 25295).
pub const CHINESE_WIDTH_MM: f64 = 7.0;

/// Back height step per size: the SENAI point F formulas for men
/// (size + 20 mm) and women (size + 18 mm) both grow it by this.
pub const BACK_HEIGHT_STEP_MM: f64 = 1.0;

/// The share of the French adult perimeter step the juvenile
/// (children's) segment grades by: 4.0 of 5.0 mm. Baby sizes use
/// 3 to 4 mm (the behaviour doc gives the range).
pub const CHILD_PERIMETER_SHARE: f64 = 0.8;

/// Where the top band of the piece ends, as a share of the cross
/// extent measured from the top: above it the height step rules.
pub const TOP_BAND: f64 = 0.25;

/// Where the bottom band of the piece begins, the same measure:
/// below it the heel band rule rules.
pub const BOTTOM_BAND: f64 = 0.85;

/// The width of the smooth blend at each band boundary, the same
/// measure.
pub const BAND_BLEND: f64 = 0.10;

/// The gap left between graded copies laid out on one page.
pub const COPY_GAP_MM: f64 = 10.0;

/// Where a copy sits on its own size page: its box's near corner
/// this far from the page's near corner.
pub const PAGE_PLACE_MM: f64 = 10.0;

/// A size point system: what one full size of length is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointSystem {
    /// French / Paris point, the Brazilian and European system.
    French,
    /// English barleycorn.
    English,
    /// American Brannock (the same length step as the English).
    American,
    /// Chinese last series, GB/T 3293-2017.
    Chinese,
    /// A step typed by the user (Mondopoint runs go here too).
    Custom,
}

impl PointSystem {
    pub const ALL: [PointSystem; 5] = [
        PointSystem::French,
        PointSystem::English,
        PointSystem::American,
        PointSystem::Chinese,
        PointSystem::Custom,
    ];

    /// One full size of length in millimetres; `None` for Custom,
    /// whose step is the user's own field.
    pub fn length_step(self) -> Option<f64> {
        match self {
            PointSystem::French => Some(FRENCH_POINT_MM),
            PointSystem::English | PointSystem::American => Some(ENGLISH_POINT_MM),
            PointSystem::Chinese => Some(CHINESE_STEP_MM),
            PointSystem::Custom => None,
        }
    }

    /// One full size of perimeter (girth) in millimetres.
    pub fn perimeter_step(self) -> Option<f64> {
        match self {
            PointSystem::French => Some(FRENCH_PERIMETER_MM),
            PointSystem::English | PointSystem::American => Some(ENGLISH_PERIMETER_MM),
            PointSystem::Chinese => Some(CHINESE_PERIMETER_MM),
            PointSystem::Custom => None,
        }
    }

    /// One full size of width in millimetres, on the whole piece.
    pub fn width_step(self) -> Option<f64> {
        match self {
            PointSystem::French => Some(FRENCH_WIDTH_MM),
            PointSystem::English | PointSystem::American => Some(ENGLISH_WIDTH_MM),
            PointSystem::Chinese => Some(CHINESE_WIDTH_MM),
            PointSystem::Custom => None,
        }
    }

    /// The i18n key of the system's name.
    pub fn name_key(self) -> &'static str {
        match self {
            PointSystem::French => "grading.system.french",
            PointSystem::English => "grading.system.english",
            PointSystem::American => "grading.system.american",
            PointSystem::Chinese => "grading.system.chinese",
            PointSystem::Custom => "grading.system.custom",
        }
    }
}

/// Who the shoes are for: the segment's own increments apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Segment {
    Men,
    Women,
    Children,
}

impl Segment {
    pub const ALL: [Segment; 3] = [Segment::Men, Segment::Women, Segment::Children];

    /// The i18n key of the segment's name.
    pub fn name_key(self) -> &'static str {
        match self {
            Segment::Men => "grading.segment.men",
            Segment::Women => "grading.segment.women",
            Segment::Children => "grading.segment.children",
        }
    }

    /// The segment's share of the system's perimeter step: children
    /// grade their girth less than adults do.
    pub fn perimeter_share(self) -> f64 {
        match self {
            Segment::Men | Segment::Women => 1.0,
            Segment::Children => CHILD_PERIMETER_SHARE,
        }
    }
}

/// The increments one grading run works by, in millimetres per full
/// size. Kept in the presets and in the dialog's state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GradeSteps {
    /// Length: one full size along the piece's long axis.
    pub length_step: f64,
    /// Width: one full size across the piece's middle band.
    pub width_step: f64,
    /// Height: one full size across the piece's top band (the back
    /// height's step).
    pub height_step: f64,
    /// Perimeter (girth) of the last, one full size. The flat piece
    /// does not grow by this directly (the behaviour doc explains
    /// why); it is kept with the table because the width step of a
    /// house table is read from it.
    pub perimeter_step: f64,
    /// The bottom band does not grow across while this holds: the
    /// heel height does not grade.
    pub heel_fixed: bool,
}

impl GradeSteps {
    /// The table of a point system and a segment: the research
    /// defaults of `docs/behavior/grading.md`. A Custom system starts
    /// from the French length step, for the user to overtype.
    pub fn defaults(system: PointSystem, segment: Segment) -> GradeSteps {
        let length = system.length_step().unwrap_or(FRENCH_POINT_MM);
        let perimeter =
            system.perimeter_step().unwrap_or(FRENCH_PERIMETER_MM) * segment.perimeter_share();
        let width = system.width_step().unwrap_or(FRENCH_WIDTH_MM) * segment.perimeter_share();
        GradeSteps {
            length_step: length,
            width_step: width,
            height_step: BACK_HEIGHT_STEP_MM,
            perimeter_step: perimeter,
            heel_fixed: true,
        }
    }
}

/// Where the grading starts from on the piece's box, in axis shares:
/// the point that does not move. The heel corner is the near end of
/// the length axis at the bottom of the cross axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    Heel,
    Centre,
    Toe,
    TopHeel,
    TopToe,
}

impl Origin {
    pub const ALL: [Origin; 5] = [
        Origin::Heel,
        Origin::Centre,
        Origin::Toe,
        Origin::TopHeel,
        Origin::TopToe,
    ];

    /// The origin as (length share, cross share): shares run from
    /// the box's near end of each axis (the bottom of the cross
    /// axis) to its far end.
    pub fn shares(self) -> (f64, f64) {
        match self {
            Origin::Heel => (0.0, 0.0),
            Origin::Centre => (0.5, 0.5),
            Origin::Toe => (1.0, 0.0),
            Origin::TopHeel => (0.0, 1.0),
            Origin::TopToe => (1.0, 1.0),
        }
    }

    /// The i18n key of the origin's name.
    pub fn name_key(self) -> &'static str {
        match self {
            Origin::Heel => "grading.origin.heel",
            Origin::Centre => "grading.origin.centre",
            Origin::Toe => "grading.origin.toe",
            Origin::TopHeel => "grading.origin.top_heel",
            Origin::TopToe => "grading.origin.top_toe",
        }
    }
}

/// A named set of grading values, kept in the settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradingPreset {
    pub name: String,
    pub system: PointSystem,
    pub segment: Segment,
    pub steps: GradeSteps,
    pub origin: Origin,
    pub mirror_pair: bool,
    pub per_size_pages: bool,
}

/// The sizes of a run from `from` to `to` by whole sizes (or halves
/// when `half`), in rising order, the base size left out (its copy
/// is the original). Sizes are the numbers of the system in use:
/// Brazilian numbers, American numbers, or millimetres (Chinese and
/// Mondopoint).
pub fn size_run(base: f64, from: f64, to: f64, half: bool) -> Vec<f64> {
    let step = if half { 0.5 } else { 1.0 };
    let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
    let mut out = Vec::new();
    let mut s = lo;
    while s <= hi + 1e-9 {
        if (s - base).abs() > 1e-9 {
            out.push((s * 2.0).round() / 2.0);
        }
        s += step;
    }
    out
}

/// A size as it is written: whole numbers plain, halves with one
/// decimal.
pub fn fmt_size(size: f64) -> String {
    if (size - size.round()).abs() < 1e-9 {
        format!("{}", size.round() as i64)
    } else {
        format!("{size:.1}")
    }
}

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// The cross increment ruling at `t`, the share of the cross extent
/// measured from the top of the piece: the height step in the top
/// band, the width step in the middle, and zero in the bottom band
/// while the heel band is fixed (the width step there when it is
/// not), with a smooth blend of [`BAND_BLEND`] at each boundary.
pub fn cross_increment(t: f64, steps: &GradeSteps) -> f64 {
    let bottom = if steps.heel_fixed {
        0.0
    } else {
        steps.width_step
    };
    let mid = mix(
        steps.height_step,
        steps.width_step,
        smoothstep(TOP_BAND - BAND_BLEND / 2.0, TOP_BAND + BAND_BLEND / 2.0, t),
    );
    mix(
        mid,
        bottom,
        smoothstep(
            BOTTOM_BAND - BAND_BLEND / 2.0,
            BOTTOM_BAND + BAND_BLEND / 2.0,
            t,
        ),
    )
}

/// Grade one point of a piece whose box is `bbox`: `steps` is the
/// signed number of full sizes from the base size (halves count
/// half). The length axis is the box's longer axis; the point moves
/// along it in proportion to its distance from the origin's length
/// share, by the length step, and across it in proportion to its
/// distance from the origin's cross share, by the cross increment of
/// its own band (see [`cross_increment`]).
pub fn grade_point(p: Point, bbox: Rect, origin: Origin, steps: f64, inc: &GradeSteps) -> Point {
    let (ou, ov) = origin.shares();
    let (w, h) = (bbox.width(), bbox.height());
    // Axis coordinates: u along the length axis from its near end,
    // v across from the bottom of the cross axis; t is v from the top.
    let (u, v) = if w >= h {
        (
            if w > 1e-12 { (p.x - bbox.x0) / w } else { 0.0 },
            if h > 1e-12 { (p.y - bbox.y0) / h } else { 0.0 },
        )
    } else {
        (
            if h > 1e-12 { (p.y - bbox.y0) / h } else { 0.0 },
            if w > 1e-12 { (p.x - bbox.x0) / w } else { 0.0 },
        )
    };
    let t = 1.0 - v;
    let du = (u - ou) * steps * inc.length_step;
    let dv = (v - ov) * steps * cross_increment(t, inc);
    // Back to page axes.
    let (dx, dy) = if w >= h { (du, dv) } else { (dv, du) };
    Point::new(p.x + dx, p.y + dy)
}

/// A path with every point graded (control points take the map of
/// their own place, as separable grading does).
pub fn grade_path(
    path: &BezPath,
    bbox: Rect,
    origin: Origin,
    steps: f64,
    inc: &GradeSteps,
) -> BezPath {
    let mut out = BezPath::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => out.move_to(grade_point(p, bbox, origin, steps, inc)),
            PathEl::LineTo(p) => out.line_to(grade_point(p, bbox, origin, steps, inc)),
            PathEl::QuadTo(c, p) => out.quad_to(
                grade_point(c, bbox, origin, steps, inc),
                grade_point(p, bbox, origin, steps, inc),
            ),
            PathEl::CurveTo(c1, c2, p) => out.curve_to(
                grade_point(c1, bbox, origin, steps, inc),
                grade_point(c2, bbox, origin, steps, inc),
                grade_point(p, bbox, origin, steps, inc),
            ),
            PathEl::ClosePath => out.close_path(),
        }
    }
    out
}

/// A path mirrored left to right about the vertical line through
/// `centre_x`: the other foot of the pair.
pub fn mirror_path(path: &BezPath, centre_x: f64) -> BezPath {
    let flip = |p: Point| Point::new(2.0 * centre_x - p.x, p.y);
    let mut out = BezPath::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => out.move_to(flip(p)),
            PathEl::LineTo(p) => out.line_to(flip(p)),
            PathEl::QuadTo(c, p) => out.quad_to(flip(c), flip(p)),
            PathEl::CurveTo(c1, c2, p) => out.curve_to(flip(c1), flip(c2), flip(p)),
            PathEl::ClosePath => out.close_path(),
        }
    }
    out
}

/// A path moved by (dx, dy).
pub fn translate_path(path: &BezPath, dx: f64, dy: f64) -> BezPath {
    let shift = |p: Point| Point::new(p.x + dx, p.y + dy);
    let mut out = BezPath::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => out.move_to(shift(p)),
            PathEl::LineTo(p) => out.line_to(shift(p)),
            PathEl::QuadTo(c, p) => out.quad_to(shift(c), shift(p)),
            PathEl::CurveTo(c1, c2, p) => out.curve_to(shift(c1), shift(c2), shift(p)),
            PathEl::ClosePath => out.close_path(),
        }
    }
    out
}

/// The (length, width) a piece of box `bbox` has after grading by
/// `steps` sizes: the box of its four graded corners. The dialog's
/// summary, the summary page and the tests all read this one
/// function.
pub fn graded_extents(bbox: Rect, origin: Origin, steps: f64, inc: &GradeSteps) -> (f64, f64) {
    let corners = [
        Point::new(bbox.x0, bbox.y0),
        Point::new(bbox.x1, bbox.y0),
        Point::new(bbox.x1, bbox.y1),
        Point::new(bbox.x0, bbox.y1),
    ];
    let mut out: Option<Rect> = None;
    for c in corners {
        let g = grade_point(c, bbox, origin, steps, inc);
        let r = Rect::from_origin_size(g, tracedraw_core::geometry::Size::ZERO);
        out = Some(out.map_or(r, |a: Rect| a.union(r)));
    }
    let out = out.unwrap_or(bbox);
    if bbox.width() >= bbox.height() {
        (out.width(), out.height())
    } else {
        (out.height(), out.width())
    }
}

/// The dialog's state: the values being set, and the objects the
/// run grades (the selection as it was when the dialog opened).
#[derive(Debug, Clone)]
pub struct GradingState {
    pub system: PointSystem,
    pub segment: Segment,
    pub steps: GradeSteps,
    pub origin: Origin,
    pub base_size: f64,
    pub from_size: f64,
    pub to_size: f64,
    pub half_sizes: bool,
    pub mirror_pair: bool,
    pub per_size_pages: bool,
    /// The objects to grade, in selection order.
    pub targets: Vec<ShapeId>,
    /// Their joint box, the grading's frame.
    pub bbox: Rect,
    /// The preset name being typed, and the one picked in the list.
    pub preset_name: String,
    pub preset_picked: Option<usize>,
}

impl GradingState {
    /// A state for the app's current selection, with the Brazilian
    /// trade's defaults: French point, men's segment, base size 40,
    /// the run 34 to 44.
    pub fn new(app: &App) -> GradingState {
        let targets = app.selection.clone();
        let mut bbox: Option<Rect> = None;
        for paths in app.tracecut_outlines(&targets) {
            for p in &paths {
                let b = p.bounding_box();
                if b.x0.is_finite() && b.y0.is_finite() {
                    bbox = Some(bbox.map_or(b, |a: Rect| a.union(b)));
                }
            }
        }
        GradingState {
            system: PointSystem::French,
            segment: Segment::Men,
            steps: GradeSteps::defaults(PointSystem::French, Segment::Men),
            origin: Origin::Heel,
            base_size: 40.0,
            from_size: 34.0,
            to_size: 44.0,
            half_sizes: false,
            mirror_pair: false,
            per_size_pages: false,
            targets,
            bbox: bbox.unwrap_or(Rect::ZERO),
            preset_name: String::new(),
            preset_picked: None,
        }
    }

    /// The run's sizes, base left out.
    pub fn sizes(&self) -> Vec<f64> {
        size_run(
            self.base_size,
            self.from_size,
            self.to_size,
            self.half_sizes,
        )
    }

    /// Take a preset's values into the dialog.
    pub fn apply_preset(&mut self, preset: &GradingPreset) {
        self.system = preset.system;
        self.segment = preset.segment;
        self.steps = preset.steps;
        self.origin = preset.origin;
        self.mirror_pair = preset.mirror_pair;
        self.per_size_pages = preset.per_size_pages;
    }

    /// The dialog's values as a preset of the given name.
    pub fn to_preset(&self, name: &str) -> GradingPreset {
        GradingPreset {
            name: name.to_string(),
            system: self.system,
            segment: self.segment,
            steps: self.steps,
            origin: self.origin,
            mirror_pair: self.mirror_pair,
            per_size_pages: self.per_size_pages,
        }
    }
}

/// Open the grading dialog on the current selection.
pub fn open(app: &mut App) {
    app.grading = Some(Box::new(GradingState::new(app)));
}

/// One graded copy of a target: its graded outline paths, still to
/// be placed.
struct Copy {
    paths: Vec<BezPath>,
    name: String,
    fill: Fill,
    stroke: Option<tracedraw_core::Stroke>,
}

/// The graded copies of every target for one size, unplaced (in the
/// page space they were graded in).
fn copies_for_size(app: &App, st: &GradingState, size: f64) -> Vec<Copy> {
    let steps = size - st.base_size;
    let mut out = Vec::new();
    for id in &st.targets {
        let Some(shape) = app.doc().shape_on_page(*id) else {
            continue;
        };
        let outlines = tracedraw_tracecut::outlines(&shape);
        if outlines.is_empty() {
            continue;
        }
        let base_name = shape
            .name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| crate::i18n::tr("grading.piece"));
        let graded: Vec<BezPath> = outlines
            .iter()
            .map(|p| grade_path(p, st.bbox, st.origin, steps, &st.steps))
            .collect();
        out.push(Copy {
            paths: graded.clone(),
            name: format!("{} {}", base_name, fmt_size(size)),
            fill: shape.fill.clone(),
            stroke: shape.stroke.clone(),
        });
        if st.mirror_pair {
            // The other foot: the graded copy mirrored about the
            // vertical line through its own box's centre.
            let centre_x = paths_bbox(&graded).map_or(0.0, |b| b.center().x);
            let mirrored: Vec<BezPath> = graded.iter().map(|p| mirror_path(p, centre_x)).collect();
            out.push(Copy {
                paths: mirrored,
                name: format!(
                    "{} {} {}",
                    base_name,
                    fmt_size(size),
                    crate::i18n::tr("grading.mirror_suffix")
                ),
                fill: shape.fill.clone(),
                stroke: shape.stroke.clone(),
            });
        }
    }
    out
}

/// A copy's shapes from its paths, with fresh ids.
fn copy_shapes(app: &mut App, copy: &Copy, dx: f64, dy: f64) -> Vec<Shape> {
    copy.paths
        .iter()
        .map(|p| {
            let path = if dx == 0.0 && dy == 0.0 {
                p.clone()
            } else {
                translate_path(p, dx, dy)
            };
            let closed = path
                .elements()
                .iter()
                .any(|e| matches!(e, PathEl::ClosePath));
            let mut s = crate::tech_sheet::path_shape(
                app.engine.new_shape_id(),
                path,
                closed,
                copy.fill.clone(),
                copy.stroke.clone(),
            );
            s.name = Some(copy.name.clone());
            s
        })
        .collect()
}

/// The box of a set of paths.
fn paths_bbox(paths: &[BezPath]) -> Option<Rect> {
    let mut out: Option<Rect> = None;
    for p in paths {
        let b = p.bounding_box();
        if b.x0.is_finite() && b.y0.is_finite() {
            out = Some(out.map_or(b, |a: Rect| a.union(b)));
        }
    }
    out
}

/// Apply the grading: the copies of every size, laid out on the
/// current page in rows, or one page per size with a summary page.
/// Returns how many objects were made.
pub fn apply_grading(app: &mut App, st: &GradingState) -> usize {
    if st.targets.is_empty() || st.bbox.width() <= 0.0 && st.bbox.height() <= 0.0 {
        return 0;
    }
    let sizes = st.sizes();
    if sizes.is_empty() {
        return 0;
    }
    if st.per_size_pages {
        apply_grading_pages(app, st, &sizes)
    } else {
        apply_grading_grid(app, st, &sizes)
    }
}

fn apply_grading_pages(app: &mut App, st: &GradingState, sizes: &[f64]) -> usize {
    let page = app.page;
    let size = app.page_size();
    let at0 = app
        .doc()
        .pages
        .iter()
        .position(|p| p.id == page)
        .map(|i| i + 1)
        .unwrap_or(app.doc().pages.len());
    let mut cmds: Vec<Command> = Vec::new();
    let mut made = 0usize;
    for (k, &sz) in sizes.iter().enumerate() {
        let copies = copies_for_size(app, st, sz);
        let mut shapes = Vec::new();
        let mut x = PAGE_PLACE_MM;
        for copy in &copies {
            let Some(b) = paths_bbox(&copy.paths) else {
                continue;
            };
            let placed = copy_shapes(app, copy, x - b.x0, PAGE_PLACE_MM - b.y0);
            made += placed.len();
            shapes.extend(placed);
            x += b.width() + COPY_GAP_MM;
        }
        if shapes.is_empty() {
            continue;
        }
        cmds.push(Command::InsertPage {
            at: at0 + k,
            name: Some(format!(
                "{} {}",
                crate::i18n::tr("grading.size_page"),
                fmt_size(sz)
            )),
            size,
            layer: Some(crate::i18n::tr("grading.layer")),
            shapes,
        });
    }
    // The summary page, last: one line per size with its measures.
    let mut counter = 0u64;
    let mut next = || {
        counter += 1;
        ShapeId(counter)
    };
    let mut shapes = Vec::new();
    let top = size.height - crate::tech_sheet::MARGIN_MM;
    shapes.push(crate::tech_sheet::text_shape(
        next(),
        &crate::i18n::tr("grading.summary_title"),
        Point::new(crate::tech_sheet::MARGIN_MM, top - 6.0),
        crate::tech_sheet::TITLE_PT,
        true,
    ));
    let mut y = top - 14.0;
    for &sz in sizes {
        let (l, w) = graded_extents(st.bbox, st.origin, sz - st.base_size, &st.steps);
        shapes.push(crate::tech_sheet::text_shape(
            next(),
            &crate::i18n::trf(
                "grading.summary_line",
                &[
                    ("size", &fmt_size(sz)),
                    ("length", &crate::tech_sheet::fmt_mm(l)),
                    ("width", &crate::tech_sheet::fmt_mm(w)),
                ],
            ),
            Point::new(crate::tech_sheet::MARGIN_MM, y),
            crate::tech_sheet::TEXT_PT,
            false,
        ));
        y -= 6.0;
    }
    cmds.push(Command::InsertPage {
        at: at0 + sizes.len(),
        name: Some(crate::i18n::tr("grading.summary_page")),
        size,
        layer: Some(crate::i18n::tr("grading.layer")),
        shapes,
    });
    if let Err(e) = app.engine.run_batch("Grading", &cmds) {
        app.status = format!("Grading: {e}");
        return 0;
    }
    app.raster.borrow_mut().invalidate();
    made
}

fn apply_grading_grid(app: &mut App, st: &GradingState, sizes: &[f64]) -> usize {
    let page = app.page;
    let page_w = app.page_size().width;
    // The copies go on a layer of their own (the silk screen
    // pattern: the layer first, then the shapes on it).
    let layer_cmd = Command::AddLayer {
        page,
        name: crate::i18n::tr("grading.layer"),
    };
    if let Err(e) = app.engine.run_batch("Grading Layer", &[layer_cmd]) {
        app.status = format!("Grading: {e}");
        return 0;
    }
    let layer = app
        .doc()
        .page(page)
        .ok()
        .and_then(|p| p.layers.last().map(|l| l.id));
    let Some(layer) = layer else {
        return 0;
    };
    // Rows flow to the right of the original and wrap under it.
    let mut cursor_x = st.bbox.x1 + COPY_GAP_MM;
    let mut cursor_y = st.bbox.y0;
    let mut row_h = 0.0f64;
    let row_start_x = cursor_x;
    let mut cmds: Vec<Command> = Vec::new();
    let mut made = 0usize;
    for &sz in sizes {
        for copy in copies_for_size(app, st, sz) {
            let Some(b) = paths_bbox(&copy.paths) else {
                continue;
            };
            if cursor_x + b.width() > page_w && cursor_x > row_start_x {
                cursor_x = 0.0;
                cursor_y -= row_h + COPY_GAP_MM;
                row_h = 0.0;
            }
            let placed = copy_shapes(app, &copy, cursor_x - b.x0, cursor_y - b.y0);
            made += placed.len();
            for shape in placed {
                cmds.push(Command::AddShape { layer, shape });
            }
            cursor_x += b.width() + COPY_GAP_MM;
            row_h = row_h.max(b.height());
        }
    }
    if let Err(e) = app.engine.run_batch("Grading", &cmds) {
        app.status = format!("Grading: {e}");
        return 0;
    }
    app.raster.borrow_mut().invalidate();
    made
}

/// The grading dialog: the table, the run and the output, with the
/// measures the run will give, read from [`graded_extents`] before
/// anything is applied.
pub fn window(app: &mut App, ctx: &egui::Context) {
    use crate::i18n::tr;
    let Some(mut st) = app.grading.take() else {
        return;
    };
    let mut keep = true;
    let mut apply = false;
    let title = tr("grading.title");
    egui::Window::new(title)
        .id(egui::Id::new("grading_window"))
        .collapsible(false)
        .resizable(true)
        .default_width(380.0)
        .default_pos(egui::pos2(240.0, 150.0))
        .show(ctx, |ui| {
            if st.targets.is_empty() {
                ui.label(tr("grading.need_selection"));
            }
            egui::Grid::new("grading_fields")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(tr("grading.system"));
                    let mut system = st.system;
                    egui::ComboBox::from_id_salt("grading_system")
                        .selected_text(tr(system.name_key()))
                        .show_ui(ui, |ui| {
                            for s in PointSystem::ALL {
                                ui.selectable_value(&mut system, s, tr(s.name_key()));
                            }
                        });
                    if system != st.system {
                        st.system = system;
                        st.steps = GradeSteps::defaults(system, st.segment);
                    }
                    ui.end_row();
                    ui.label(tr("grading.segment"));
                    let mut segment = st.segment;
                    egui::ComboBox::from_id_salt("grading_segment")
                        .selected_text(tr(segment.name_key()))
                        .show_ui(ui, |ui| {
                            for s in Segment::ALL {
                                ui.selectable_value(&mut segment, s, tr(s.name_key()));
                            }
                        });
                    if segment != st.segment {
                        st.segment = segment;
                        st.steps = GradeSteps::defaults(st.system, segment);
                    }
                    ui.end_row();
                    let num = |ui: &mut egui::Ui, label: &str, v: &mut f64, speed: f64| {
                        ui.label(label);
                        ui.add(egui::DragValue::new(v).speed(speed).range(0.0..=1000.0));
                        ui.end_row();
                    };
                    num(ui, &tr("grading.base_size"), &mut st.base_size, 0.5);
                    num(ui, &tr("grading.from_size"), &mut st.from_size, 0.5);
                    num(ui, &tr("grading.to_size"), &mut st.to_size, 0.5);
                    num(
                        ui,
                        &tr("grading.length_step"),
                        &mut st.steps.length_step,
                        0.05,
                    );
                    num(
                        ui,
                        &tr("grading.width_step"),
                        &mut st.steps.width_step,
                        0.05,
                    );
                    num(
                        ui,
                        &tr("grading.height_step"),
                        &mut st.steps.height_step,
                        0.05,
                    );
                    num(
                        ui,
                        &tr("grading.perimeter_step"),
                        &mut st.steps.perimeter_step,
                        0.05,
                    );
                    ui.label(tr("grading.origin"));
                    egui::ComboBox::from_id_salt("grading_origin")
                        .selected_text(tr(st.origin.name_key()))
                        .show_ui(ui, |ui| {
                            for o in Origin::ALL {
                                ui.selectable_value(&mut st.origin, o, tr(o.name_key()));
                            }
                        });
                    ui.end_row();
                });
            ui.checkbox(&mut st.half_sizes, tr("grading.half_sizes"));
            ui.checkbox(&mut st.steps.heel_fixed, tr("grading.heel_fixed"));
            ui.checkbox(&mut st.mirror_pair, tr("grading.mirror_pair"));
            ui.horizontal(|ui| {
                ui.label(tr("grading.output"));
                ui.radio_value(&mut st.per_size_pages, false, tr("grading.output.grid"));
                ui.radio_value(&mut st.per_size_pages, true, tr("grading.output.pages"));
            });
            ui.separator();
            // The measures the run gives, before it is applied.
            ui.label(tr("grading.summary"));
            let sizes = st.sizes();
            egui::Grid::new("grading_summary")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    ui.label(tr("grading.col_size"));
                    ui.label(tr("grading.col_length"));
                    ui.label(tr("grading.col_width"));
                    ui.end_row();
                    for &sz in &sizes {
                        let (l, w) =
                            graded_extents(st.bbox, st.origin, sz - st.base_size, &st.steps);
                        ui.label(fmt_size(sz));
                        ui.label(crate::tech_sheet::fmt_mm(l));
                        ui.label(crate::tech_sheet::fmt_mm(w));
                        ui.end_row();
                    }
                });
            ui.separator();
            // Presets: pick one to take its values, name and save to
            // keep the dialog's, delete the picked one.
            ui.horizontal(|ui| {
                ui.label(tr("grading.preset"));
                let names: Vec<String> = app
                    .settings
                    .grading_presets
                    .iter()
                    .map(|p| p.name.clone())
                    .collect();
                let picked_label = st
                    .preset_picked
                    .and_then(|i| names.get(i).cloned())
                    .unwrap_or_else(|| tr("grading.preset_none"));
                egui::ComboBox::from_id_salt("grading_preset")
                    .selected_text(picked_label)
                    .show_ui(ui, |ui| {
                        for (i, name) in names.iter().enumerate() {
                            if ui
                                .selectable_label(st.preset_picked == Some(i), name)
                                .clicked()
                            {
                                st.preset_picked = Some(i);
                                if let Some(p) = app.settings.grading_presets.get(i) {
                                    let p = p.clone();
                                    st.apply_preset(&p);
                                }
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label(tr("grading.preset_name"));
                ui.text_edit_singleline(&mut st.preset_name);
            });
            ui.horizontal(|ui| {
                if ui.ibutton("grading.preset_save").clicked() {
                    let name = if st.preset_name.trim().is_empty() {
                        tr("grading.preset")
                    } else {
                        st.preset_name.trim().to_string()
                    };
                    let preset = st.to_preset(&name);
                    if let Some(old) = app
                        .settings
                        .grading_presets
                        .iter_mut()
                        .find(|p| p.name == name)
                    {
                        *old = preset;
                    } else {
                        app.settings.grading_presets.push(preset);
                    }
                }
                if ui.ibutton("grading.preset_delete").clicked() {
                    if let Some(i) = st.preset_picked.take() {
                        if i < app.settings.grading_presets.len() {
                            app.settings.grading_presets.remove(i);
                        }
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !st.targets.is_empty(),
                        crate::ui::btn_icons::Ib::new("grading.apply"),
                    )
                    .clicked()
                {
                    apply = true;
                    keep = false;
                }
                if ui.ibutton("grading.close").clicked() {
                    keep = false;
                }
            });
        });
    if apply {
        apply_grading(app, &st);
    }
    if keep {
        app.grading = Some(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::document::ShapeKind;

    fn french_men() -> GradeSteps {
        GradeSteps::defaults(PointSystem::French, Segment::Men)
    }

    #[test]
    fn the_point_systems_have_their_steps() {
        assert_eq!(PointSystem::French.length_step(), Some(6.67));
        assert_eq!(PointSystem::English.length_step(), Some(8.47));
        assert_eq!(PointSystem::American.length_step(), Some(8.47));
        assert_eq!(PointSystem::Chinese.length_step(), Some(10.0));
        assert_eq!(PointSystem::Custom.length_step(), None);
        // Half sizes are half the step: the English half is 4.23 mm.
        assert!((ENGLISH_POINT_MM / 2.0 - 4.23).abs() < 0.01);
        assert_eq!(CHINESE_STEP_MM / 2.0, 5.0);
    }

    #[test]
    fn the_tables_carry_the_research_defaults() {
        let fr = french_men();
        assert_eq!(fr.length_step, 6.67);
        assert_eq!(fr.perimeter_step, 5.0);
        assert_eq!(fr.width_step, 3.33);
        assert_eq!(fr.height_step, 1.0);
        assert!(fr.heel_fixed);
        // Children grade the perimeter less: 4.0 of the 5.0 mm.
        let kids = GradeSteps::defaults(PointSystem::French, Segment::Children);
        assert!((kids.perimeter_step - 4.0).abs() < 1e-9);
        // English: perimeter 6.35 theoretical, width 4.24 whole upper.
        let en = GradeSteps::defaults(PointSystem::English, Segment::Men);
        assert_eq!(en.perimeter_step, 6.35);
        assert_eq!(en.width_step, 4.24);
        // Chinese: 10, 7 and 7.
        let cn = GradeSteps::defaults(PointSystem::Chinese, Segment::Women);
        assert_eq!(cn.length_step, 10.0);
        assert_eq!(cn.perimeter_step, 7.0);
        assert_eq!(cn.width_step, 7.0);
    }

    #[test]
    fn size_runs_skip_the_base_and_take_halves() {
        assert_eq!(
            size_run(40.0, 38.0, 42.0, false),
            vec![38.0, 39.0, 41.0, 42.0]
        );
        assert_eq!(
            size_run(40.0, 39.0, 41.0, true),
            vec![39.0, 39.5, 40.5, 41.0]
        );
        assert_eq!(
            size_run(40.0, 42.0, 38.0, false),
            vec![38.0, 39.0, 41.0, 42.0]
        );
        assert_eq!(fmt_size(40.0), "40");
        assert_eq!(fmt_size(40.5), "40.5");
        assert_eq!(fmt_size(250.0), "250");
    }

    #[test]
    fn the_cross_increment_follows_the_bands() {
        let s = french_men();
        // Top band: the height step.
        assert!((cross_increment(0.0, &s) - 1.0).abs() < 1e-9);
        assert!((cross_increment(0.1, &s) - 1.0).abs() < 1e-9);
        // Middle: the width step.
        assert!((cross_increment(0.5, &s) - 3.33).abs() < 1e-9);
        // Bottom band: fixed while the heel band is fixed.
        assert!((cross_increment(1.0, &s)).abs() < 1e-9);
        let mut free = s;
        free.heel_fixed = false;
        assert!((cross_increment(1.0, &free) - 3.33).abs() < 1e-9);
        // The blend is smooth: between the bands the value lies
        // between the two steps.
        let mid = cross_increment(0.25, &s);
        assert!(mid > 1.0 && mid < 3.33, "{mid}");
    }

    #[test]
    fn a_rectangle_grades_by_the_point_system() {
        let bbox = Rect::new(0.0, 0.0, 200.0, 80.0);
        let s = french_men();
        // One size up from the heel corner: the far end of the
        // length grows the full French step.
        let toe = grade_point(Point::new(200.0, 40.0), bbox, Origin::Heel, 1.0, &s);
        assert!((toe.x - 206.67).abs() < 1e-9, "{toe:?}");
        // The middle band grows by half its share of the width step
        // at the box's middle height.
        assert!((toe.y - (40.0 + 0.5 * 3.33)).abs() < 1e-9, "{toe:?}");
        // English: the same point grows 8.47.
        let en = GradeSteps::defaults(PointSystem::English, Segment::Men);
        let toe = grade_point(Point::new(200.0, 40.0), bbox, Origin::Heel, 1.0, &en);
        assert!((toe.x - 208.47).abs() < 1e-9, "{toe:?}");
        // Chinese: 10 mm, and a half size is 5.
        let cn = GradeSteps::defaults(PointSystem::Chinese, Segment::Men);
        let toe = grade_point(Point::new(200.0, 40.0), bbox, Origin::Heel, 1.0, &cn);
        assert!((toe.x - 210.0).abs() < 1e-9, "{toe:?}");
        let toe = grade_point(Point::new(200.0, 40.0), bbox, Origin::Heel, 0.5, &cn);
        assert!((toe.x - 205.0).abs() < 1e-9, "{toe:?}");
        // Two sizes down shrink by twice the step.
        let toe = grade_point(Point::new(200.0, 40.0), bbox, Origin::Heel, -2.0, &s);
        assert!((toe.x - (200.0 - 2.0 * 6.67)).abs() < 1e-9, "{toe:?}");
    }

    #[test]
    fn the_heel_band_stays_and_the_top_grows_by_the_height_step() {
        let bbox = Rect::new(0.0, 0.0, 200.0, 80.0);
        let s = french_men();
        // From the centre: a bottom point would fall by half the
        // width step if the band graded; fixed, it does not move
        // across at all.
        let bottom = grade_point(Point::new(100.0, 0.0), bbox, Origin::Centre, 1.0, &s);
        assert!((bottom.y - 0.0).abs() < 1e-9, "{bottom:?}");
        let mut free = s;
        free.heel_fixed = false;
        let bottom = grade_point(Point::new(100.0, 0.0), bbox, Origin::Centre, 1.0, &free);
        assert!((bottom.y - (0.0 - 0.5 * 3.33)).abs() < 1e-9, "{bottom:?}");
        // A top point rises by half the height step from the centre:
        // less than a middle point would by the width step.
        let top = grade_point(Point::new(100.0, 80.0), bbox, Origin::Centre, 1.0, &s);
        assert!((top.y - (80.0 + 0.5 * 1.0)).abs() < 1e-9, "{top:?}");
    }

    #[test]
    fn graded_extents_match_the_graded_corners() {
        let bbox = Rect::new(0.0, 0.0, 200.0, 80.0);
        let s = french_men();
        let (l, w) = graded_extents(bbox, Origin::Heel, 1.0, &s);
        assert!((l - 206.67).abs() < 1e-9, "{l}");
        // The top rises by the height step, the bottom stays: the
        // width grows by the height step alone.
        assert!((w - 81.0).abs() < 1e-9, "{w}");
        let (l, w) = graded_extents(bbox, Origin::Heel, 0.0, &s);
        assert!((l - 200.0).abs() < 1e-9 && (w - 80.0).abs() < 1e-9);
    }

    #[test]
    fn mirroring_keeps_the_box_and_flips_the_points() {
        let mut p = BezPath::new();
        p.move_to((10.0, 0.0));
        p.line_to((30.0, 0.0));
        p.line_to((30.0, 20.0));
        p.close_path();
        let m = mirror_path(&p, 20.0);
        assert_eq!(m.bounding_box(), p.bounding_box());
        let first = m.elements()[0].end_point().expect("move");
        assert_eq!(first, Point::new(30.0, 0.0));
    }

    #[test]
    fn grading_a_rectangle_makes_the_run_and_leaves_the_original() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(10.0, 10.0, 210.0, 90.0),
                radius: 0.0,
                corners: None,
            })
            .expect("rect");
        app.select(vec![id]);
        let mut st = GradingState::new(&app);
        st.from_size = 39.0;
        st.to_size = 41.0;
        let made = apply_grading(&mut app, &st);
        assert_eq!(made, 2, "one copy per size, base left out");
        // The original is untouched.
        let orig = app.doc().shape_on_page(id).expect("original");
        assert_eq!(orig.bounds(), Rect::new(10.0, 10.0, 210.0, 90.0));
        // The size 41 copy is one French step longer than the piece.
        let shapes: Vec<Shape> = app
            .doc()
            .page(app.page)
            .expect("page")
            .layers
            .iter()
            .flat_map(|l| l.shapes.iter().cloned())
            .collect();
        let c41 = shapes
            .iter()
            .find(|s| s.name.as_deref() == Some("Piece 41"))
            .expect("the 41 copy");
        let b = c41.bounds();
        assert!((b.width() - 206.67).abs() < 0.01, "{b:?}");
    }

    #[test]
    fn grading_to_pages_makes_a_page_per_size_and_a_summary() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(10.0, 10.0, 210.0, 90.0),
                radius: 0.0,
                corners: None,
            })
            .expect("rect");
        app.select(vec![id]);
        let mut st = GradingState::new(&app);
        st.from_size = 40.0;
        st.to_size = 41.0;
        st.per_size_pages = true;
        let before = app.doc().pages.len();
        let made = apply_grading(&mut app, &st);
        assert_eq!(made, 1);
        assert_eq!(
            app.doc().pages.len(),
            before + 2,
            "size page and summary page"
        );
        let names: Vec<String> = app.doc().pages.iter().map(|p| p.name.clone()).collect();
        assert!(names.iter().any(|n| n.contains("41")), "{names:?}");
    }
}
