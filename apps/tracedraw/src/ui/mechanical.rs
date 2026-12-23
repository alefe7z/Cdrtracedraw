//! Additive drafting constructions. All inputs and solutions are in page millimetres.
use crate::{app::App, i18n::tr};
use egui::{Context, Id};
use kurbo::{Arc, BezPath, Circle, Line, ParamCurve, PathSeg, Point, Shape as _, Vec2};
use std::sync::Arc as Shared;
use tracedraw_core::{Command, PageId, Shape, ShapeId, ShapeKind};
const MENU: &str = "menu.studio.mechanical";
const MODES: [&str; 7] = [
    "menu.mech.circle",
    "menu.mech.fillet",
    "menu.mech.extend",
    "menu.mech.bisect",
    "menu.mech.parallel",
    "menu.mech.outer",
    "menu.mech.inner",
];
const EPS: f64 = 1e-8;
fn normal(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}
fn unit(d: Vec2) -> Option<Vec2> {
    let n = d.hypot();
    if n > EPS && n.is_finite() {
        Some(d / n)
    } else {
        None
    }
}
fn intersection(p: Point, d: Vec2, q: Point, e: Vec2) -> Option<Point> {
    let det = d.cross(e);
    if det.abs() < 1e-9 {
        return None;
    }
    let x = p + d * ((q - p).cross(e) / det);
    (x.is_finite() && x.distance(p) < 1e7 && x.distance(q) < 1e7).then_some(x)
}
fn native_circle(s: &Shape) -> Option<Circle> {
    let ShapeKind::Ellipse { rect, arc: None } = &s.kind else {
        return None;
    };
    let c = s.transform * rect.center();
    let x = s.transform * Point::new(rect.x1, rect.center().y) - c;
    let y = s.transform * Point::new(rect.center().x, rect.y1) - c;
    let r = x.hypot();
    if r <= EPS
        || !r.is_finite()
        || (r - y.hypot()).abs() > r * 1e-9
        || x.dot(y).abs() > r * r * 1e-9
    {
        return None;
    }
    Some(Circle::new(c, r))
}
fn common(a: Circle, b: Circle, inside: bool, flip: bool) -> Option<Line> {
    let v = b.center - a.center;
    let u = unit(v)?;
    let r = if inside { -b.radius } else { b.radius };
    let k = (a.radius - r) / v.hypot();
    if k.abs() >= 1. {
        return None;
    }
    let n = u * k + normal(u) * ((1. - k * k).sqrt() * if flip { -1. } else { 1. });
    Some(Line::new(a.center + n * a.radius, b.center + n * r))
}
#[derive(Clone, Copy)]
struct Options {
    mode: usize,
    r: f64,
    len: f64,
    side_a: bool,
    side_b: bool,
    extend: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            mode: 0,
            r: 5.,
            len: 40.,
            side_a: false,
            side_b: false,
            extend: false,
        }
    }
}
enum ResultShape {
    Circle(Circle),
    Path(BezPath),
}
impl ResultShape {
    fn path(&self) -> BezPath {
        match self {
            Self::Circle(c) => c.to_path(0.001),
            Self::Path(p) => p.clone(),
        }
    }
    fn kind(self) -> ShapeKind {
        match self {
            Self::Circle(c) => ShapeKind::Ellipse {
                rect: c.bounding_box(),
                arc: None,
            },
            Self::Path(path) => ShapeKind::Path {
                path,
                closed: false,
            },
        }
    }
}
fn foot(l: Line, p: Point, d: Vec2) -> Point {
    l.p0 + d * (p - l.p0).dot(d)
}
fn within(l: Line, p: Point) -> bool {
    let v = l.p1 - l.p0;
    let t = (p - l.p0).dot(v) / v.hypot2();
    (-1e-9..=1. + 1e-9).contains(&t)
}
fn solve(a: Line, b: Line, s: Options) -> Option<ResultShape> {
    let d = unit(a.p1 - a.p0)?;
    let e = unit(b.p1 - b.p0)?;
    let na = normal(d) * if s.side_a { -1. } else { 1. };
    let nb = normal(e) * if s.side_b { -1. } else { 1. };
    let mut path = BezPath::new();
    match s.mode {
        0 | 1 => {
            let c = intersection(a.p0 + na * s.r, d, b.p0 + nb * s.r, e)?;
            let x = foot(a, c, d);
            let y = foot(b, c, e);
            if !s.extend && (!within(a, x) || !within(b, y)) {
                return None;
            }
            if s.mode == 0 {
                return Some(ResultShape::Circle(Circle::new(c, s.r)));
            }
            let u = x - c;
            let v = y - c;
            path = Arc::new(
                c,
                (s.r, s.r),
                u.y.atan2(u.x),
                u.cross(v).atan2(u.dot(v)),
                0.,
            )
            .to_path(0.0001);
        }
        2 => {
            let p = intersection(a.p0, d, b.p0, e)?;
            for l in [a, b] {
                if !within(l, p) {
                    path.move_to(if p.distance(l.p0) < p.distance(l.p1) {
                        l.p0
                    } else {
                        l.p1
                    });
                    path.line_to(p);
                }
            }
            if path.elements().is_empty() {
                return None;
            }
        }
        3 => {
            let p = intersection(a.p0, d, b.p0, e)?;
            let v = unit(d + e * if s.side_a { -1. } else { 1. })? * (s.len / 2.);
            path.move_to(p - v);
            path.line_to(p + v);
        }
        4 => {
            let delta = na * s.r;
            path.move_to(a.p0 + delta);
            path.line_to(a.p1 + delta);
        }
        _ => return None,
    }
    path.is_finite().then_some(ResultShape::Path(path))
}
#[derive(Clone)]
struct Window {
    stamp: (u64, PageId, u64, Vec<ShapeId>),
    a: Shared<Vec<Line>>,
    b: Shared<Vec<Line>>,
    i: usize,
    j: usize,
    circles: Option<(Circle, Circle)>,
    opts: Options,
}
fn stamp(app: &App) -> (u64, PageId, u64, Vec<ShapeId>) {
    (
        app.engine.instance(),
        app.page,
        app.engine.revision(),
        app.selection.clone(),
    )
}
fn lines(s: &Shape) -> Shared<Vec<Line>> {
    Shared::new(
        s.page_path()
            .segments()
            .filter_map(|seg| match seg {
                PathSeg::Line(l) if unit(l.p1 - l.p0).is_some() => Some(l),
                _ => None,
            })
            .take(10001)
            .collect(),
    )
}
fn open(app: &App, mode: usize) -> Option<Window> {
    let first = app.doc().shape_on_page(*app.selection.first()?)?;
    let second = app
        .selection
        .get(1)
        .and_then(|id| app.doc().shape_on_page(*id));
    let a = lines(&first);
    let b = second.as_ref().map(lines).unwrap_or_else(|| a.clone());
    let circles = native_circle(&first).zip(second.as_ref().and_then(native_circle));
    if mode >= 5 {
        circles?;
    } else if a.is_empty()
        || b.is_empty()
        || a.len() > 10000
        || b.len() > 10000
        || (mode != 4 && second.is_none() && a.len() < 2)
    {
        return None;
    }
    let mut opts = Options {
        mode,
        ..Default::default()
    };
    let j = if second.is_none() && b.len() > 1 {
        1
    } else {
        0
    };
    if let (Some(x), Some(y)) = (a.first(), b.get(j)) {
        for (sa, sb) in [(false, false), (false, true), (true, false), (true, true)] {
            let candidate = Options {
                side_a: sa,
                side_b: sb,
                ..opts
            };
            if solve(*x, *y, candidate).is_some() {
                opts = candidate;
                break;
            }
        }
    }
    Some(Window {
        stamp: stamp(app),
        a,
        b,
        i: 0,
        j,
        circles,
        opts,
    })
}
pub(super) fn menu(app: &mut App, ui: &mut egui::Ui) {
    for (mode, key) in MODES.iter().enumerate() {
        let enabled = app.has_document()
            && app.pixel_edit.is_none()
            && match mode {
                4 => app.selection.len() == 1,
                5 | 6 => app.selection.len() == 2,
                _ => (1..=2).contains(&app.selection.len()),
            };
        if super::menus::item(ui, key, "", enabled) {
            if let Some(w) = open(app, mode) {
                ui.ctx().data_mut(|d| d.insert_temp(Id::new(MENU), w));
            } else {
                app.status = tr(if mode >= 5 {
                    "mech.need_circles"
                } else {
                    "mech.need_lines"
                });
            }
        }
    }
}
fn insert(app: &mut App, result: ResultShape, mode: usize) -> bool {
    let Some(layer) = app.active_layer() else {
        return false;
    };
    let id = app.engine.new_shape_id();
    let mut shape = Shape::new(id, result.kind());
    shape.name = Some(tr(MODES[mode]));
    app.run(Command::AddShape { layer, shape });
    if app.doc().shape(id).is_err() {
        return false;
    }
    app.select(vec![id]);
    true
}
fn preview(ui: &mut egui::Ui, refs: &[BezPath], out: Option<&ResultShape>) {
    let path = out.map(ResultShape::path);
    let Some(bounds) = refs
        .iter()
        .chain(path.iter())
        .map(|p| p.bounding_box())
        .reduce(|a, b| a.union(b))
    else {
        return;
    };
    let scale = (304. / bounds.width()).min(180. / bounds.height());
    if !scale.is_finite() {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(332., 210.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2., egui::Color32::from_gray(248));
    let map = |p: Point| {
        let v = (p - bounds.center()) * scale;
        rect.center() + egui::vec2(v.x as f32, -v.y as f32)
    };
    for (i, p) in refs.iter().chain(path.iter()).enumerate() {
        let result = i == refs.len();
        let stroke = if result {
            egui::Stroke::new(2., egui::Color32::from_rgb(0, 111, 190))
        } else {
            egui::Stroke::new(1.6, egui::Color32::from_gray(60))
        };
        for seg in p.segments() {
            let steps = if matches!(seg, PathSeg::Line(_)) {
                1
            } else {
                12
            };
            painter.add(egui::Shape::line(
                (0..=steps)
                    .map(|k| map(seg.eval(k as f64 / steps as f64)))
                    .collect(),
                stroke,
            ));
        }
    }
}
fn choose(ui: &mut egui::Ui, label: &str, i: &mut usize, n: usize) {
    let mut value = *i + 1;
    ui.horizontal(|ui| {
        ui.label(tr(label));
        ui.add(egui::DragValue::new(&mut value).range(1..=n));
        ui.label(format!("/ {n}"));
    });
    *i = value - 1;
}
pub(crate) fn show(app: &mut App, ctx: &Context) {
    let id = Id::new(MENU);
    let Some(mut w) = ctx.data(|d| d.get_temp::<Window>(id)) else {
        return;
    };
    if !app.has_document() || stamp(app) != w.stamp {
        ctx.data_mut(|d| d.remove::<Window>(id));
        return;
    }
    let mut visible = true;
    let mut done = false;
    egui::Window::new(tr(MENU))
        .id(id.with("dialog"))
        .open(&mut visible)
        .default_height((ctx.content_rect().height() - 48.).clamp(160., 570.))
        .resizable(false)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.set_width(334.);
            let s = &mut w.opts;
            egui::ComboBox::from_id_salt("construction")
                .width(330.)
                .selected_text(tr(MODES[s.mode]))
                .show_ui(ui, |ui| {
                    for (i, k) in MODES.iter().enumerate() {
                        if (i >= 5) == (s.mode >= 5)
                            && (i != 4 || app.selection.len() == 1)
                            && (i >= 4 || app.selection.len() == 2 || w.a.len() > 1)
                        {
                            ui.selectable_value(&mut s.mode, i, tr(k));
                        }
                    }
                });
            if s.mode < 5 {
                choose(ui, "mech.a", &mut w.i, w.a.len());
                if s.mode != 4 {
                    choose(ui, "mech.b", &mut w.j, w.b.len());
                }
            }
            if matches!(s.mode, 0 | 1 | 3 | 4) {
                ui.horizontal(|ui| {
                    let (key, v) = match s.mode {
                        3 => ("mech.length", &mut s.len),
                        4 => ("mech.offset", &mut s.r),
                        _ => ("mech.radius", &mut s.r),
                    };
                    ui.label(tr(key));
                    ui.add(
                        egui::DragValue::new(v)
                            .speed(0.1)
                            .range(0.001..=100000.)
                            .suffix(" mm")
                            .max_decimals(5),
                    );
                });
            }
            if s.mode != 2 {
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut s.side_a,
                        tr(if s.mode < 2 {
                            "mech.side_a"
                        } else {
                            "mech.flip"
                        }),
                    );
                    if s.mode < 2 {
                        ui.checkbox(&mut s.side_b, tr("mech.side_b"));
                    }
                });
            }
            if s.mode < 2 {
                ui.checkbox(&mut s.extend, tr("mech.allow"));
            }
            let (refs, out) = if let Some((a, b)) = w.circles.filter(|_| s.mode >= 5) {
                (
                    vec![a.to_path(0.01), b.to_path(0.01)],
                    common(a, b, s.mode == 6, s.side_a).map(|l| ResultShape::Path(l.to_path(0.01))),
                )
            } else {
                let (Some(&a), Some(&b)) = (w.a.get(w.i), w.b.get(w.j)) else {
                    return;
                };
                let mut paths = vec![a.to_path(0.01)];
                if s.mode != 4 {
                    paths.push(b.to_path(0.01));
                }
                (paths, solve(a, b, *s))
            };
            preview(ui, &refs, out.as_ref());
            if let Some(result) = out {
                if let ResultShape::Circle(c) = &result {
                    ui.label(format!("X {:.4} mm    Y {:.4} mm", c.center.x, c.center.y));
                }
                ui.weak(tr("mech.note"));
                if ui.button(tr("mech.create")).clicked() {
                    done = insert(app, result, s.mode);
                }
            } else {
                ui.label(tr("mech.none"));
            }
        });
    ctx.data_mut(|d| {
        if visible && !done {
            d.insert_temp(id, w);
        } else {
            d.remove::<Window>(id);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    fn axes() -> (Line, Line) {
        (
            Line::new((0., 0.), (20., 0.)),
            Line::new((0., 0.), (0., 20.)),
        )
    }
    #[test]
    fn tangent_and_fillet() {
        let (a, b) = axes();
        let mut o = Options {
            side_b: true,
            ..Default::default()
        };
        let ResultShape::Circle(c) = solve(a, b, o).unwrap() else {
            panic!()
        };
        assert_eq!(c.center, Point::new(5., 5.));
        o.mode = 1;
        let arc = solve(a, b, o).unwrap().path();
        assert!(
            arc.segments()
                .next()
                .unwrap()
                .start()
                .distance(Point::new(5., 0.))
                < EPS
        );
        assert!(
            arc.segments()
                .last()
                .unwrap()
                .end()
                .distance(Point::new(0., 5.))
                < EPS
        );
        o.r = 30.;
        assert!(solve(a, b, o).is_none());
        o.extend = true;
        assert!(solve(a, b, o).is_some());
        assert!(solve(a, a, o).is_none());
    }
    #[test]
    fn extend_bisect_offset() {
        let (a, b) = axes();
        let mut o = Options {
            mode: 2,
            ..Default::default()
        };
        assert!(solve(a, b, o).is_none());
        let p = solve(Line::new((4., 0.), (8., 0.)), b, o).unwrap().path();
        assert_eq!(p.perimeter(EPS), 4.);
        o.mode = 3;
        let p = solve(a, b, o).unwrap().path();
        assert!((p.perimeter(EPS) - 40.).abs() < EPS);
        let t = p.segments().next().unwrap().start();
        assert!((t.x - t.y).abs() < EPS);
        o.mode = 4;
        assert_eq!(solve(a, b, o).unwrap().path().bounding_box().y0, 5.);
    }
    #[test]
    fn both_sides_of_unequal_circles() {
        let a = Circle::new((0., 0.), 4.);
        let b = Circle::new((20., 5.), 2.);
        for flip in [false, true] {
            for inside in [false, true] {
                let l = common(a, b, inside, flip).unwrap();
                let x = l.p0 - a.center;
                let y = l.p1 - b.center;
                let d = l.p1 - l.p0;
                assert!((x.hypot() - 4.).abs() < EPS && (y.hypot() - 2.).abs() < EPS);
                assert!(x.dot(d).abs() < EPS && y.dot(d).abs() < EPS);
                assert_eq!(x.dot(y) < 0., inside);
            }
        }
        assert!(common(a, a, false, false).is_none());
        assert!(common(a, Circle::new((5., 0.), 3.), true, false).is_none());
    }
    #[test]
    fn independent_circle_undo_redo() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: kurbo::Rect::new(10., 10., 50., 40.),
                radius: 0.,
                corners: None,
            })
            .unwrap();
        app.select(vec![id]);
        let original = app.doc().shape_on_page(id).unwrap().page_path();
        let w = open(&app, 0).unwrap();
        let result = solve(w.a[0], w.b[1], w.opts).unwrap();
        assert!(insert(&mut app, result, 0));
        let out = app.selection[0];
        assert_ne!(id, out);
        assert_eq!(
            native_circle(&app.doc().shape_on_page(out).unwrap())
                .unwrap()
                .radius,
            5.
        );
        app.undo();
        assert!(app.doc().shape(out).is_err());
        assert_eq!(app.doc().shape_on_page(id).unwrap().page_path(), original);
        app.redo();
        assert!(app.doc().shape(out).is_ok());
    }
}
