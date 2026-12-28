//! Studio and Modules > Footwear > Production Check: a check of the
//! page (or the selection) for the faults that ruin a cutting die,
//! found before the die is made: outlines that do not close,
//! duplicate pieces, curves tighter than a steel rule can bend,
//! pieces closer together than the material bridge a die needs, and
//! pieces too small to cut and weed. The window lists what it finds;
//! a row's button selects the object at fault. It never changes the
//! drawing: fixing is the user's work, on the objects it selects.
//!
//! The thresholds are the die trade's practice values, not a norm
//! (no public norm fixes them); `docs/behavior/production-check.md`
//! gives their sources. All three are fields the user can change.
//! The geometry is read from the same page-space outlines TraceCut
//! cuts by, and the measures are TraceCut's own.

use crate::ui::btn_icons::IconUi as _;
use crate::app::App;
use tracedraw_core::{
    geometry::{BezPath, CubicBez, Line, ParamCurve, ParamCurveArclen, PathEl, Point},
    ShapeId,
};

/// The smallest inside radius a drawing for a steel rule die
/// should use, millimetres: the design rule behind the bending
/// machines' 0.4 to 1.0 mm radius at 90 degrees (practice value,
/// see the behaviour doc).
pub const MIN_BLADE_RADIUS_MM: f64 = 1.0;

/// The smallest bridge of material to leave between two pieces,
/// millimetres (practice value, see the behaviour doc).
pub const MIN_GAP_MM: f64 = 2.5;

/// The smallest area a piece should have, square millimetres.
pub const MIN_PIECE_AREA_MM2: f64 = 25.0;

/// How far apart two boxes and areas may be and still read as the
/// same piece drawn twice, millimetres.
pub const DUP_BOX_TOLERANCE_MM: f64 = 0.05;

/// How far apart two areas may be, as a share of the larger, and
/// still read as duplicates.
pub const DUP_AREA_TOLERANCE: f64 = 0.005;

/// The step the outlines are sampled at for the near-lines check,
/// millimetres of arc.
pub const SAMPLE_STEP_MM: f64 = 1.0;

/// The step the outlines are sampled at for the radius check,
/// millimetres of arc: finer, because a radius is read from three
/// points close together.
pub const RADIUS_STEP_MM: f64 = 0.25;

/// The most sample points one check run works with, over all
/// objects together. When a drawing would pass it, the sample step
/// grows until it fits (the behaviour doc says so): the check stays
/// responsive on a heavy page.
pub const MAX_SAMPLES: usize = 200_000;

/// The most tight-curve findings one object reports: the first
/// places are enough to send the user to the curve.
pub const MAX_TIGHT_PER_SHAPE: usize = 10;

/// The least run of consecutive tight vertices that reads as a
/// tight curve: one vertex alone is a corner of the drawing, which
/// a die takes as a corner, not as a bend.
pub const TIGHT_RUN_MIN: usize = 3;

/// The thresholds of one check run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckSettings {
    /// Curves tighter than this are reported.
    pub min_radius: f64,
    /// Pieces closer than this are reported.
    pub min_gap: f64,
    /// Pieces with less area than this are reported.
    pub min_area: f64,
}

impl Default for CheckSettings {
    fn default() -> Self {
        CheckSettings {
            min_radius: MIN_BLADE_RADIUS_MM,
            min_gap: MIN_GAP_MM,
            min_area: MIN_PIECE_AREA_MM2,
        }
    }
}

/// What a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    OpenPath,
    Duplicate,
    TightCurve,
    NearLines,
    TinyPiece,
}

impl IssueKind {
    /// The kinds in the order the window lists them.
    pub const ALL: [IssueKind; 5] = [
        IssueKind::OpenPath,
        IssueKind::Duplicate,
        IssueKind::TightCurve,
        IssueKind::NearLines,
        IssueKind::TinyPiece,
    ];
}

/// One finding: the object at fault, a second object for the pair
/// findings, where it is (when a place can be named) and the value
/// measured (the radius, the gap or the area).
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub kind: IssueKind,
    pub shape: ShapeId,
    pub other: Option<ShapeId>,
    pub at: Option<Point>,
    pub value: f64,
}

/// One subpath sampled at about `step` millimetres of arc: its
/// points in order (the closing point is not repeated) and whether
/// it closes (by a close element, or by ending where it starts, the
/// rule TraceCut uses).
fn sampled_subpaths(path: &BezPath, step: f64) -> Vec<(Vec<Point>, bool)> {
    let mut out: Vec<(Vec<Point>, bool)> = Vec::new();
    let mut pts: Vec<Point> = Vec::new();
    let mut start = Point::ZERO;
    let mut cur = Point::ZERO;
    let mut open = false;
    fn flush(out: &mut Vec<(Vec<Point>, bool)>, pts: &mut Vec<Point>, closed: bool) {
        if pts.len() >= 2 {
            out.push((std::mem::take(pts), closed));
        } else {
            pts.clear();
        }
    }
    /// Push a curve's samples (its first point is the previous
    /// segment's last, already in the list).
    fn sample_curve(pts: &mut Vec<Point>, seg: &(impl ParamCurve + ParamCurveArclen), step: f64) {
        let len = seg.arclen(1e-3);
        if !len.is_finite() || len <= 0.0 {
            return;
        }
        let n = ((len / step).ceil() as usize).clamp(1, 4096);
        for i in 1..=n {
            pts.push(seg.eval(i as f64 / n as f64));
        }
    }
    /// The same for a quadratic segment, whose type the geometry
    /// module does not re-export: the plain quadratic formula, its
    /// length read off 64 chords.
    fn sample_quad(pts: &mut Vec<Point>, p0: Point, c: Point, p1: Point, step: f64) {
        let eval = |t: f64| {
            let (a, b, d) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
            Point::new(a * p0.x + b * c.x + d * p1.x, a * p0.y + b * c.y + d * p1.y)
        };
        let mut len = 0.0;
        let mut prev = p0;
        for i in 1..=64 {
            let p = eval(i as f64 / 64.0);
            len += (p - prev).hypot();
            prev = p;
        }
        if len <= 0.0 {
            return;
        }
        let n = ((len / step).ceil() as usize).clamp(1, 4096);
        for i in 1..=n {
            pts.push(eval(i as f64 / n as f64));
        }
    }
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if open {
                    let closed = (cur - start).hypot() < 1e-6;
                    flush(&mut out, &mut pts, closed);
                }
                pts.push(p);
                start = p;
                cur = p;
                open = true;
            }
            PathEl::LineTo(p) => {
                if open {
                    sample_curve(&mut pts, &Line::new(cur, p), step);
                    cur = p;
                }
            }
            PathEl::QuadTo(c, p) => {
                if open {
                    sample_quad(&mut pts, cur, c, p, step);
                    cur = p;
                }
            }
            PathEl::CurveTo(c1, c2, p) => {
                if open {
                    sample_curve(&mut pts, &CubicBez::new(cur, c1, c2, p), step);
                    cur = p;
                }
            }
            PathEl::ClosePath => {
                if open {
                    flush(&mut out, &mut pts, true);
                    open = false;
                }
            }
        }
    }
    if open {
        let closed = (cur - start).hypot() < 1e-6;
        // A subpath that ends where it starts: its last point is
        // its first again; drop the repeat so the wrap-around read
        // sees each vertex once.
        if closed && pts.len() > 2 {
            pts.pop();
        }
        flush(&mut out, &mut pts, closed);
    }
    out
}

/// Sample points along a path at about `step` millimetres of arc,
/// subpath by subpath; closed subpaths include their closing leg.
/// The ends of every segment are always among the points.
fn sample_path(path: &BezPath, step: f64) -> Vec<Point> {
    let mut out = Vec::new();
    for seg in path.segments() {
        let len = seg.arclen(1e-3);
        if !len.is_finite() || len <= 0.0 {
            continue;
        }
        let n = ((len / step).ceil() as usize).clamp(1, 4096);
        for i in 0..n {
            out.push(seg.eval(i as f64 / n as f64));
        }
    }
    if let Some(last) = path.elements().last().and_then(|e| e.end_point()) {
        out.push(last);
    }
    out
}

/// The radius of the circle through three points; a straight run
/// gives an infinite radius.
fn circumradius(a: Point, b: Point, c: Point) -> f64 {
    let (d, e, f) = (b - a, c - b, c - a);
    let cross = d.x * e.y - d.y * e.x;
    if cross.abs() < 1e-12 {
        return f64::INFINITY;
    }
    (d.hypot() * e.hypot() * f.hypot()) / (2.0 * cross.abs())
}

/// Run the checks over objects given as (id, page-space outlines).
/// Pure geometry: the window and the tests both call this.
pub fn check_objects(objects: &[(ShapeId, Vec<BezPath>)], settings: &CheckSettings) -> Vec<Issue> {
    let mut issues = Vec::new();
    // Measures of each object, once.
    let measures: Vec<tracedraw_tracecut::measure::Measurement> = objects
        .iter()
        .map(|(_, paths)| tracedraw_tracecut::measure::measure_object(paths))
        .collect();

    // (a) Open paths, (e) tiny pieces.
    for (i, (id, _)) in objects.iter().enumerate() {
        let m = &measures[i];
        if m.open_paths > 0 {
            issues.push(Issue {
                kind: IssueKind::OpenPath,
                shape: *id,
                other: None,
                at: None,
                value: m.open_paths as f64,
            });
        }
        if m.area > 0.0 && m.area < settings.min_area {
            issues.push(Issue {
                kind: IssueKind::TinyPiece,
                shape: *id,
                other: None,
                at: None,
                value: m.area,
            });
        }
    }

    // (b) Duplicates: same box (within tolerance) and same area.
    let mut duplicate_pairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..objects.len() {
        for j in (i + 1)..objects.len() {
            let (a, b) = (&measures[i], &measures[j]);
            if a.area <= 0.0 || b.area <= 0.0 {
                continue;
            }
            let (Some(ba), Some(bb)) = (a.bbox, b.bbox) else {
                continue;
            };
            let same_box = (ba.x0 - bb.x0).abs() <= DUP_BOX_TOLERANCE_MM
                && (ba.y0 - bb.y0).abs() <= DUP_BOX_TOLERANCE_MM
                && (ba.x1 - bb.x1).abs() <= DUP_BOX_TOLERANCE_MM
                && (ba.y1 - bb.y1).abs() <= DUP_BOX_TOLERANCE_MM;
            let same_area = (a.area - b.area).abs() <= DUP_AREA_TOLERANCE * a.area.max(b.area);
            if same_box && same_area {
                duplicate_pairs.push((i, j));
                issues.push(Issue {
                    kind: IssueKind::Duplicate,
                    shape: objects[i].0,
                    other: Some(objects[j].0),
                    at: None,
                    value: a.area,
                });
            }
        }
    }

    // The sample step grows until the run's points fit the cap.
    let total_len: f64 = measures.iter().map(|m| m.length).sum();
    let mut step = SAMPLE_STEP_MM;
    if total_len / step > MAX_SAMPLES as f64 {
        step = total_len / MAX_SAMPLES as f64;
    }
    let samples: Vec<Vec<Point>> = objects
        .iter()
        .map(|(_, paths)| {
            let mut pts = Vec::new();
            for p in paths {
                pts.extend(sample_path(p, step));
            }
            pts
        })
        .collect();

    // (c) Tight curves: the circumradius at each sampled vertex.
    // A run of at least TIGHT_RUN_MIN tight vertices in a row is a
    // tight curve; a single tight vertex is a corner of the
    // drawing, which a die takes as a corner. One finding per run,
    // at its tightest vertex.
    for (id, paths) in objects.iter() {
        let mut found = 0usize;
        'outer: for path in paths {
            for (pts, closed) in sampled_subpaths(path, RADIUS_STEP_MM) {
                if pts.len() < 3 {
                    continue;
                }
                let n = pts.len();
                let radius_at = |k: usize| -> f64 {
                    if closed {
                        circumradius(pts[(k + n - 1) % n], pts[k], pts[(k + 1) % n])
                    } else if k == 0 || k + 1 >= n {
                        f64::INFINITY
                    } else {
                        circumradius(pts[k - 1], pts[k], pts[k + 1])
                    }
                };
                let mut run: Vec<(usize, f64)> = Vec::new();
                let report = |run: &Vec<(usize, f64)>, issues: &mut Vec<Issue>| {
                    if run.len() >= TIGHT_RUN_MIN {
                        let (k, r) = run
                            .iter()
                            .min_by(|a, b| {
                                a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .copied()
                            .unwrap_or((0, 0.0));
                        issues.push(Issue {
                            kind: IssueKind::TightCurve,
                            shape: *id,
                            other: None,
                            at: Some(pts[k]),
                            value: r,
                        });
                        return true;
                    }
                    false
                };
                for k in 0..n {
                    let r = radius_at(k);
                    if r < settings.min_radius {
                        run.push((k, r));
                    } else {
                        if report(&run, &mut issues) {
                            found += 1;
                            if found >= MAX_TIGHT_PER_SHAPE {
                                break 'outer;
                            }
                        }
                        run.clear();
                    }
                }
                if report(&run, &mut issues) {
                    found += 1;
                    if found >= MAX_TIGHT_PER_SHAPE {
                        break 'outer;
                    }
                }
            }
        }
    }

    // (d) Near lines between different objects: the closest pair of
    // sample points, by way of a grid of cells the size of the gap
    // (a closer point can only sit in a neighbouring cell).
    let cell = settings.min_gap.max(1e-6);
    let key = |p: Point| ((p.x / cell).floor() as i64, (p.y / cell).floor() as i64);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<(usize, Point)>> =
        std::collections::HashMap::new();
    for (i, pts) in samples.iter().enumerate() {
        for &p in pts {
            grid.entry(key(p)).or_default().push((i, p));
        }
    }
    let mut best: std::collections::HashMap<(usize, usize), (f64, Point)> =
        std::collections::HashMap::new();
    for (i, pts) in samples.iter().enumerate() {
        for &p in pts {
            let (cx, cy) = key(p);
            for gx in (cx - 1)..=(cx + 1) {
                for gy in (cy - 1)..=(cy + 1) {
                    let Some(cell_pts) = grid.get(&(gx, gy)) else {
                        continue;
                    };
                    for &(j, q) in cell_pts {
                        if j <= i {
                            continue;
                        }
                        let d = (p - q).hypot();
                        if d < settings.min_gap {
                            let e = best.entry((i, j)).or_insert((f64::INFINITY, p));
                            if d < e.0 {
                                *e = (d, p);
                            }
                        }
                    }
                }
            }
        }
    }
    for ((i, j), (d, at)) in best {
        if duplicate_pairs.contains(&(i, j)) {
            continue;
        }
        issues.push(Issue {
            kind: IssueKind::NearLines,
            shape: objects[i].0,
            other: Some(objects[j].0),
            at: Some(at),
            value: d,
        });
    }
    // A stable order, kind by kind, so the window and the tests see
    // the same list on every run.
    let rank = |k: IssueKind| IssueKind::ALL.iter().position(|x| *x == k).unwrap_or(0);
    issues.sort_by_key(|i| (rank(i.kind), i.shape.0, i.other.map_or(0, |o| o.0)));
    issues
}

/// The objects a run covers: the selection when there is one, else
/// every object of the current page.
pub fn target_ids(app: &App) -> (Vec<ShapeId>, bool) {
    if !app.selection.is_empty() {
        return (app.selection.clone(), true);
    }
    let mut ids = Vec::new();
    if let Ok(p) = app.doc().page(app.page) {
        for layer in &p.layers {
            for shape in &layer.shapes {
                ids.push(shape.id);
            }
        }
    }
    (ids, false)
}

/// Run the check on the app as it stands.
pub fn run_check(app: &App, settings: &CheckSettings) -> (Vec<Issue>, usize, bool) {
    let (ids, by_selection) = target_ids(app);
    let outlines = app.tracecut_outlines(&ids);
    let objects: Vec<(ShapeId, Vec<BezPath>)> = ids
        .into_iter()
        .zip(outlines)
        .filter(|(_, paths)| !paths.is_empty())
        .collect();
    let n = objects.len();
    (check_objects(&objects, settings), n, by_selection)
}

/// The window's state: the thresholds in use and the last run.
#[derive(Debug, Clone)]
pub struct CheckWindow {
    pub settings: CheckSettings,
    pub issues: Vec<Issue>,
    /// How many objects the last run covered.
    pub objects: usize,
    /// The last run covered the selection (not the whole page).
    pub by_selection: bool,
}

impl CheckWindow {
    /// A window whose first run has already happened.
    pub fn new(app: &App) -> CheckWindow {
        let settings = CheckSettings::default();
        let (issues, objects, by_selection) = run_check(app, &settings);
        CheckWindow {
            settings,
            issues,
            objects,
            by_selection,
        }
    }

    fn rerun(&mut self, app: &App) {
        let (issues, objects, by_selection) = run_check(app, &self.settings);
        self.issues = issues;
        self.objects = objects;
        self.by_selection = by_selection;
    }
}

/// Open the production check window (its first run happens at once).
pub fn open(app: &mut App) {
    app.production_check = Some(Box::new(CheckWindow::new(app)));
}

/// The finding's words.
fn issue_label(issue: &Issue) -> String {
    use crate::i18n::{tr, trf};
    match issue.kind {
        IssueKind::OpenPath => tr("production_check.open_path"),
        IssueKind::Duplicate => tr("production_check.duplicate"),
        IssueKind::TightCurve => trf(
            "production_check.tight_curve",
            &[("value", &crate::tech_sheet::fmt_mm(issue.value))],
        ),
        IssueKind::NearLines => trf(
            "production_check.near_lines",
            &[("value", &crate::tech_sheet::fmt_mm(issue.value))],
        ),
        IssueKind::TinyPiece => trf(
            "production_check.tiny_piece",
            &[("value", &crate::tech_sheet::fmt_mm(issue.value))],
        ),
    }
}

/// The production check window: thresholds, a run button, and the
/// findings grouped by kind, each with a button that selects the
/// object at fault.
pub fn window(app: &mut App, ctx: &egui::Context) {
    use crate::i18n::{tr, trf};
    let Some(mut st) = app.production_check.take() else {
        return;
    };
    let mut keep = true;
    let mut rerun = false;
    let mut select: Option<Vec<ShapeId>> = None;
    egui::Window::new(tr("production_check.title"))
        .id(egui::Id::new("production_check_window"))
        .collapsible(false)
        .resizable(true)
        .default_width(420.0)
        .default_pos(egui::pos2(240.0, 150.0))
        .show(ctx, |ui| {
            egui::Grid::new("production_check_fields")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(tr("production_check.min_radius"));
                    ui.add(
                        egui::DragValue::new(&mut st.settings.min_radius)
                            .speed(0.05)
                            .range(0.0..=100.0),
                    );
                    ui.end_row();
                    ui.label(tr("production_check.min_gap"));
                    ui.add(
                        egui::DragValue::new(&mut st.settings.min_gap)
                            .speed(0.05)
                            .range(0.0..=100.0),
                    );
                    ui.end_row();
                    ui.label(tr("production_check.min_area"));
                    ui.add(
                        egui::DragValue::new(&mut st.settings.min_area)
                            .speed(0.5)
                            .range(0.0..=100000.0),
                    );
                    ui.end_row();
                });
            ui.horizontal(|ui| {
                if ui.ibutton("production_check.run").clicked() {
                    rerun = true;
                }
                if ui.ibutton("production_check.close").clicked() {
                    keep = false;
                }
            });
            let scope = if st.by_selection {
                trf(
                    "production_check.scope_selection",
                    &[("n", &st.objects.to_string())],
                )
            } else {
                trf(
                    "production_check.scope_page",
                    &[("n", &st.objects.to_string())],
                )
            };
            ui.label(scope);
            ui.label(trf(
                "production_check.count",
                &[("n", &st.issues.len().to_string())],
            ));
            ui.separator();
            if st.issues.is_empty() {
                ui.label(tr("production_check.none"));
            }
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    for kind in IssueKind::ALL {
                        for issue in st.issues.iter().filter(|i| i.kind == kind) {
                            ui.horizontal(|ui| {
                                if ui.ibutton("production_check.select").clicked() {
                                    let mut ids = vec![issue.shape];
                                    if let Some(other) = issue.other {
                                        ids.push(other);
                                    }
                                    select = Some(ids);
                                }
                                ui.label(issue_label(issue));
                            });
                        }
                    }
                });
        });
    if rerun {
        st.rerun(app);
    }
    if let Some(ids) = select {
        app.select(ids);
    }
    if keep {
        app.production_check = Some(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::document::ShapeKind;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::geometry::Shape as _;

    fn rect_path(x: f64, y: f64, w: f64, h: f64) -> BezPath {
        Rect::new(x, y, x + w, y + h).to_path(0.01)
    }

    fn settings() -> CheckSettings {
        CheckSettings::default()
    }

    #[test]
    fn an_open_path_is_found_and_a_closed_one_is_not() {
        let mut open = BezPath::new();
        open.move_to((0.0, 0.0));
        open.line_to((50.0, 0.0));
        open.line_to((50.0, 50.0));
        let objects = vec![
            (ShapeId(1), vec![open]),
            (ShapeId(2), vec![rect_path(100.0, 0.0, 50.0, 50.0)]),
        ];
        let issues = check_objects(&objects, &settings());
        let opens: Vec<&Issue> = issues
            .iter()
            .filter(|i| i.kind == IssueKind::OpenPath)
            .collect();
        assert_eq!(opens.len(), 1);
        assert_eq!(opens[0].shape, ShapeId(1));
    }

    #[test]
    fn a_tiny_piece_is_found() {
        let objects = vec![(ShapeId(1), vec![rect_path(0.0, 0.0, 4.0, 4.0)])];
        let issues = check_objects(&objects, &settings());
        let tiny: Vec<&Issue> = issues
            .iter()
            .filter(|i| i.kind == IssueKind::TinyPiece)
            .collect();
        assert_eq!(tiny.len(), 1);
        assert!((tiny[0].value - 16.0).abs() < 0.01);
    }

    #[test]
    fn a_tight_circle_is_found() {
        // A circle of radius 0.5 mm: below the 1.0 mm minimum.
        let c = tracedraw_core::geometry::Circle::new((20.0, 20.0), 0.5).to_path(1e-4);
        let objects = vec![(ShapeId(1), vec![c])];
        let issues = check_objects(&objects, &settings());
        assert!(
            issues.iter().any(|i| i.kind == IssueKind::TightCurve),
            "{issues:?}"
        );
    }

    #[test]
    fn two_pieces_too_close_are_found() {
        // Two 50 mm squares with a 1 mm gap: below the 2.5 mm bridge.
        let objects = vec![
            (ShapeId(1), vec![rect_path(0.0, 0.0, 50.0, 50.0)]),
            (ShapeId(2), vec![rect_path(51.0, 0.0, 50.0, 50.0)]),
        ];
        let issues = check_objects(&objects, &settings());
        let near: Vec<&Issue> = issues
            .iter()
            .filter(|i| i.kind == IssueKind::NearLines)
            .collect();
        assert_eq!(near.len(), 1, "{issues:?}");
        assert!((near[0].value - 1.0).abs() < 0.05, "{}", near[0].value);
        // Far apart, nothing is found.
        let objects = vec![
            (ShapeId(1), vec![rect_path(0.0, 0.0, 50.0, 50.0)]),
            (ShapeId(2), vec![rect_path(60.0, 0.0, 50.0, 50.0)]),
        ];
        let issues = check_objects(&objects, &settings());
        assert!(
            !issues.iter().any(|i| i.kind == IssueKind::NearLines),
            "{issues:?}"
        );
    }

    #[test]
    fn a_duplicate_is_found() {
        let objects = vec![
            (ShapeId(1), vec![rect_path(0.0, 0.0, 50.0, 50.0)]),
            (ShapeId(2), vec![rect_path(0.0, 0.0, 50.0, 50.0)]),
        ];
        let issues = check_objects(&objects, &settings());
        let dups: Vec<&Issue> = issues
            .iter()
            .filter(|i| i.kind == IssueKind::Duplicate)
            .collect();
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].other, Some(ShapeId(2)));
        // A duplicate pair is not also reported as near lines.
        assert!(!issues.iter().any(|i| i.kind == IssueKind::NearLines));
    }

    #[test]
    fn a_clean_page_finds_nothing() {
        let objects = vec![(ShapeId(1), vec![rect_path(0.0, 0.0, 100.0, 60.0)])];
        let issues = check_objects(&objects, &settings());
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn the_window_opens_with_a_run_behind_it() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(10.0, 10.0, 14.0, 14.0),
                radius: 0.0,
                corners: None,
            })
            .expect("rect");
        let _ = id;
        open(&mut app);
        let st = app.production_check.as_ref().expect("window state");
        assert_eq!(st.objects, 1);
        assert!(
            st.issues.iter().any(|i| i.kind == IssueKind::TinyPiece),
            "the 4x4 piece is tiny: {:?}",
            st.issues
        );
    }
}
