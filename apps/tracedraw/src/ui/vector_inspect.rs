//! Measure a point by arc length on the selected outline, in page millimetres.
use crate::{app::App, i18n::tr};
use egui::{Context, Id};
use kurbo::{
    BezPath, Circle, ParamCurve, ParamCurveArclen, ParamCurveCurvature, ParamCurveDeriv, PathSeg,
    Point, Shape as _, Vec2,
};
use std::sync::Arc;
use tracedraw_core::{Command, PageId, Shape, ShapeId, ShapeKind};
const KEY: &str = "menu.studio.inspect";
const EPS: f64 = 0.00001;
struct Route {
    segments: Vec<(PathSeg, f64)>,
    length: f64,
    outline: BezPath,
}
struct Reading {
    at: Point,
    dir: Vec2,
    radius: f64,
    index: usize,
    length: f64,
}
impl Route {
    fn new(path: BezPath) -> Option<Self> {
        if !path.is_finite() || path.elements().len() > 10000 {
            return None;
        }
        let mut length = 0.;
        let mut segments = vec![];
        for seg in path.segments() {
            let l = seg.arclen(EPS);
            if !l.is_finite() {
                return None;
            }
            if l > 1e-9 {
                length += l;
                segments.push((seg, length));
            }
        }
        if length <= 0. || !length.is_finite() {
            return None;
        }
        Some(Self {
            segments,
            length,
            outline: path,
        })
    }
    fn dashed(&self, dash: f64, gap: f64) -> Option<BezPath> {
        if dash < 0.01 || gap < 0.01 || self.length / (dash + gap) > 10000. {
            return None;
        }
        let p: BezPath = kurbo::dash(self.outline.elements().iter().copied(), 0., &[dash, gap])
            .take(50001)
            .collect();
        (!p.elements().is_empty() && p.elements().len() <= 50000).then_some(p)
    }
    // Subdivide by measured distance while retaining the original Bezier geometry.
    fn subdivide(&self, parts: usize) -> Option<BezPath> {
        if !(2..=100).contains(&parts) || self.outline.elements().len() * parts > 50000 {
            return None;
        }
        let mut out = BezPath::new();
        for sub in self.outline.subpaths() {
            if let Some(kurbo::PathEl::MoveTo(p)) = sub.first() {
                out.move_to(*p);
            } else {
                return None;
            }
            for seg in kurbo::segments(sub.iter().copied()) {
                let len = seg.arclen(EPS);
                if len <= 1e-9 {
                    out.push(seg.as_path_el());
                    continue;
                }
                let mut start = 0.;
                for i in 1..=parts {
                    let end = if i == parts {
                        1.
                    } else {
                        seg.inv_arclen(len * i as f64 / parts as f64, EPS)
                    };
                    out.push(seg.subsegment(start..end).as_path_el());
                    start = end;
                }
            }
            if matches!(sub.last(), Some(kurbo::PathEl::ClosePath)) {
                out.close_path();
            }
        }
        Some(out)
    }
    fn read(&self, d: f64) -> Option<Reading> {
        let index = self
            .segments
            .partition_point(|(_, end)| *end < d)
            .min(self.segments.len() - 1);
        let (seg, end) = self.segments[index];
        let start = if index == 0 {
            0.
        } else {
            self.segments[index - 1].1
        };
        let t = seg.inv_arclen((d - start).clamp(0., end - start), EPS);
        let c = seg.to_cubic();
        // A line raised to cubic by kurbo has zero endpoint derivatives.
        let v = match seg {
            PathSeg::Line(line) => line.p1 - line.p0,
            _ => c.deriv().eval(t).to_vec2(),
        };
        if v.hypot() < 1e-10 {
            return None;
        }
        // kurbo uses second derivative cross first derivative.
        let radius = if matches!(seg, PathSeg::Line(_)) {
            f64::INFINITY
        } else {
            -1. / c.curvature(t)
        };
        Some(Reading {
            at: seg.eval(t),
            dir: v / v.hypot(),
            radius,
            index,
            length: end - start,
        })
    }
}
impl Reading {
    fn construction(&self, kind: usize, len: f64) -> Option<BezPath> {
        let normal = Vec2::new(-self.dir.y, self.dir.x);
        if kind == 2 {
            if !(0.00001..=100000.).contains(&self.radius.abs()) {
                return None;
            }
            return Some(
                Circle::new(self.at + normal * self.radius, self.radius.abs()).to_path(0.001),
            );
        }
        let delta = if kind == 0 { self.dir } else { normal } * (len * 0.5);
        let mut p = BezPath::new();
        p.move_to(self.at - delta);
        p.line_to(self.at + delta);
        Some(p)
    }
}
#[derive(Clone)]
struct Window {
    route: Arc<Route>,
    stamp: (u64, PageId, u64, Vec<ShapeId>),
    distance: f64,
    len: f64,
    dash: f64,
    gap: f64,
    parts: usize,
}
fn stamp(app: &App) -> (u64, PageId, u64, Vec<ShapeId>) {
    (
        app.engine.instance(),
        app.page,
        app.engine.revision(),
        app.selection.clone(),
    )
}
pub(super) fn menu(app: &mut App, ui: &mut egui::Ui) {
    if super::menus::item(
        ui,
        KEY,
        "",
        app.has_document() && app.selection.len() == 1 && app.pixel_edit.is_none(),
    ) {
        let Some(route) = app
            .doc()
            .shape_on_page(app.selection[0])
            .and_then(|s| Route::new(s.page_path()))
        else {
            app.status = tr("inspect.invalid");
            return;
        };
        let w = Window {
            distance: route.length / 2.,
            len: 20.,
            dash: 3.,
            gap: 2.,
            parts: 2,
            route: Arc::new(route),
            stamp: stamp(app),
        };
        ui.ctx().data_mut(|d| d.insert_temp(Id::new(KEY), w));
    }
}
fn add(app: &mut App, path: BezPath, key: &str, closed: bool) -> bool {
    let Some(layer) = app.active_layer() else {
        return false;
    };
    let id = app.engine.new_shape_id();
    let mut shape = Shape::new(id, ShapeKind::Path { path, closed });
    shape.name = Some(tr(key));
    app.run(Command::AddShape { layer, shape });
    if app.doc().shape(id).is_err() {
        return false;
    }
    app.select(vec![id]);
    true
}
pub(crate) fn show(app: &mut App, ctx: &Context) {
    let id = Id::new(KEY);
    let Some(mut w) = ctx.data(|d| d.get_temp::<Window>(id)) else {
        return;
    };
    if !app.has_document() || stamp(app) != w.stamp {
        ctx.data_mut(|d| d.remove::<Window>(id));
        return;
    }
    let mut open = true;
    let mut done = false;
    egui::Window::new(tr(KEY))
        .id(id.with("dialog"))
        .open(&mut open)
        .default_height((ctx.content_rect().height() - 48.).clamp(160., 640.))
        .resizable(false)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.set_width(322.);
            let route = &w.route;
            ui.label(format!("{}   {:.4} mm", tr("inspect.total"), route.length));
            ui.add(
                egui::Slider::new(&mut w.distance, 0.0..=route.length)
                    .suffix(" mm")
                    .max_decimals(5),
            );
            let mut percent = w.distance * 100. / route.length;
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::DragValue::new(&mut percent)
                            .range(0.0..=100.)
                            .speed(0.1)
                            .suffix("%"),
                    )
                    .changed()
                {
                    w.distance = route.length * percent / 100.;
                }
                for p in [0, 25, 50, 75, 100] {
                    if ui.button(format!("{p}%")).clicked() {
                        w.distance = route.length * p as f64 / 100.;
                    }
                }
            });
            let Some(r) = route.read(w.distance) else {
                ui.label(tr("inspect.invalid"));
                return;
            };
            let b = route.outline.bounding_box();
            let k = (290. / b.width()).min(140. / b.height()) as f32;
            let (frame, _) = ui.allocate_exact_size(egui::vec2(320., 165.), egui::Sense::hover());
            let map = |p: Point| {
                frame.center()
                    + egui::vec2((p.x - b.center().x) as f32, (b.center().y - p.y) as f32) * k
            };
            let painter = ui.painter_at(frame);
            painter.rect_filled(frame, 0., egui::Color32::WHITE);
            for (seg, _) in &route.segments {
                let steps = if matches!(seg, PathSeg::Line(_)) {
                    1
                } else {
                    16
                };
                painter.add(egui::Shape::line(
                    (0..=steps)
                        .map(|i| map(seg.eval(i as f64 / steps as f64)))
                        .collect(),
                    egui::Stroke::new(1.4, egui::Color32::DARK_GRAY),
                ));
            }
            let pt = map(r.at);
            let dv = egui::vec2(r.dir.x as f32, -r.dir.y as f32) * 30.;
            painter.line_segment(
                [pt - dv, pt + dv],
                egui::Stroke::new(2., egui::Color32::BLUE),
            );
            painter.circle_filled(pt, 4., egui::Color32::RED);
            ui.label(format!(
                "{} {}/{} · {:.4} mm",
                tr("inspect.segment"),
                r.index + 1,
                route.segments.len(),
                r.length
            ));
            ui.label(format!("X   {:.4} mm     Y   {:.4} mm", r.at.x, r.at.y));
            let radius = if r.radius.is_finite() {
                format!("{:.4} mm", r.radius.abs())
            } else {
                "∞".into()
            };
            ui.label(format!(
                "{}  {:.3}°    R   {radius}",
                tr("screen.angle"),
                r.dir.y.atan2(r.dir.x).to_degrees()
            ));
            ui.horizontal(|ui| {
                ui.label(tr("inspect.size"));
                ui.add(
                    egui::DragValue::new(&mut w.len)
                        .range(0.001..=100000.)
                        .suffix(" mm"),
                );
            });
            ui.horizontal_wrapped(|ui| {
                for (kind, key) in ["inspect.tangent", "inspect.normal", "inspect.circle"]
                    .iter()
                    .enumerate()
                {
                    let path = r.construction(kind, w.len);
                    if ui
                        .add_enabled(path.is_some(), egui::Button::new(tr(key)))
                        .clicked()
                    {
                        if let Some(path) = path {
                            done = add(app, path, key, kind == 2);
                        }
                    }
                }
            });
            ui.separator();
            ui.label(tr("inspect.copies"));
            let closed = route
                .outline
                .subpaths()
                .all(|s| matches!(s.last(), Some(kurbo::PathEl::ClosePath)));
            ui.horizontal(|ui| {
                ui.label(tr("inspect.parts"));
                ui.add(egui::DragValue::new(&mut w.parts).range(2..=100));
                if ui.button(tr("inspect.divide")).clicked() {
                    if let Some(p) = route.subdivide(w.parts) {
                        done = add(app, p, "inspect.divide", closed)
                    } else {
                        app.status = tr("inspect.limit")
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("inspect.dash"));
                ui.add(
                    egui::DragValue::new(&mut w.dash)
                        .range(0.01..=10000.)
                        .speed(0.1)
                        .suffix(" mm"),
                );
                ui.label(tr("inspect.gap"));
                ui.add(
                    egui::DragValue::new(&mut w.gap)
                        .range(0.01..=10000.)
                        .speed(0.1)
                        .suffix(" mm"),
                );
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("inspect.dashes")).clicked() {
                    if let Some(p) = route.dashed(w.dash, w.gap) {
                        done = add(app, p, "inspect.dashes", false)
                    } else {
                        app.status = tr("inspect.limit")
                    }
                }
                if ui.button(tr("inspect.reverse")).clicked() {
                    done = add(
                        app,
                        route.outline.reverse_subpaths(),
                        "inspect.reverse",
                        closed,
                    )
                }
            });
        });
    ctx.data_mut(|d| {
        if open && !done {
            d.insert_temp(id, w);
        } else {
            d.remove::<Window>(id);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints_and_path_copies() {
        let mut path = BezPath::new();
        path.move_to((0., 0.));
        path.line_to((10., 0.));
        path.line_to((10., 10.));
        let route = Route::new(path).unwrap();
        for d in [0., 10., 20.] {
            let r = route.read(d).unwrap();
            assert!(r.radius.is_infinite());
            assert!(r.construction(2, 10.).is_none());
        }
        assert_eq!(route.read(10.).unwrap().dir, Vec2::new(1., 0.));
        assert_eq!(route.subdivide(3).unwrap().segments().count(), 6);
        let dashed = route.dashed(3., 2.).unwrap();
        assert!((dashed.perimeter(EPS) - 12.).abs() < EPS);
        let circle = Route::new(Circle::new((0., 0.), 15.).to_path(0.001)).unwrap();
        let split = circle.subdivide(5).unwrap();
        assert!((split.area() - circle.outline.area()).abs() < EPS);
        assert!(matches!(
            split.elements().last(),
            Some(kurbo::PathEl::ClosePath)
        ));
    }
    #[test]
    fn segments_do_not_bridge_gaps() {
        let mut path = BezPath::new();
        path.move_to((0., 0.));
        path.line_to((10., 0.));
        path.move_to((20., 20.));
        path.line_to((20., 40.));
        let route = Route::new(path).unwrap();
        assert_eq!(route.length, 30.);
        let r = route.read(20.).unwrap();
        assert!(r.at.distance(Point::new(20., 30.)) < EPS);
        assert!(r.construction(2, 1.).is_none());
        assert!((r.construction(1, 12.).unwrap().bounding_box().width() - 12.).abs() < EPS);
    }
    #[test]
    fn curvature_circle_and_undo() {
        let route = Route::new(Circle::new((10., 15.), 10.).to_path(0.00001)).unwrap();
        let r = route.read(route.length * 0.35).unwrap();
        let p = r.construction(2, 10.).unwrap();
        assert!(p.bounding_box().center().distance(Point::new(10., 15.)) < 0.1);
        let mut app = App::headless();
        assert!(add(&mut app, p, "inspect.circle", true));
        let id = app.selection[0];
        app.undo();
        assert!(app.doc().shape(id).is_err());
    }
}
