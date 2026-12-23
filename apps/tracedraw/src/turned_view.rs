//! View > Turn View: the drawing's window turned or mirrored on screen,
//! the drawing itself untouched (as a sheet of paper turned on a table).
//!
//! [`crate::view::View`] stays upright. While the view is turned the
//! drawing's area is painted, and takes the pointer, as an upright area
//! large enough to cover the window; [`Pass`] turns the pointer back
//! before the tools see it and turns what they painted afterwards. With
//! the view upright nothing of this runs. See docs/behavior/turned-view.md.

use crate::app::App;
use crate::i18n::trf;
use egui::layers::ShapeIdx;
use egui::{Pos2, Rect, Shape, Vec2};

/// A click of Turn View, degrees.
pub const STEP: f64 = 15.0;

/// How the view is turned.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Turned {
    /// Clockwise degrees, 0 to 360.
    degrees: f64,
    /// Left and right swapped, before it is turned.
    mirror: bool,
}

impl Turned {
    pub fn new(degrees: f64, mirror: bool) -> Self {
        let d = if degrees.is_finite() { degrees.rem_euclid(360.0) } else { 0.0 };
        // Steps of a third of a degree and the like still come home.
        let d = if d < 1e-6 || d > 360.0 - 1e-6 { 0.0 } else { d };
        Turned { degrees: d, mirror }
    }
    pub fn degrees(self) -> f64 {
        self.degrees
    }
    pub fn mirror(self) -> bool {
        self.mirror
    }
    pub fn active(self) -> bool {
        self.degrees != 0.0 || self.mirror
    }
    fn sin_cos(self) -> (f32, f32) {
        // Quarter turns exactly, so upright lines stay sharp.
        if self.degrees % 90.0 == 0.0 {
            return match (self.degrees / 90.0) as u8 {
                1 => (1.0, 0.0),
                2 => (0.0, -1.0),
                3 => (-1.0, 0.0),
                _ => (0.0, 1.0),
            };
        }
        let (s, c) = self.degrees.to_radians().sin_cos();
        (s as f32, c as f32)
    }

    /// A direction of the upright area as it shows on screen.
    pub fn show_vec(self, v: Vec2) -> Vec2 {
        let (s, c) = self.sin_cos();
        let x = if self.mirror { -v.x } else { v.x };
        egui::vec2(x * c - v.y * s, x * s + v.y * c)
    }
    /// A direction on screen, on the upright area.
    pub fn back_vec(self, v: Vec2) -> Vec2 {
        let (s, c) = self.sin_cos();
        let (x, y) = (v.x * c + v.y * s, v.y * c - v.x * s);
        egui::vec2(if self.mirror { -x } else { x }, y)
    }
    /// Where a place of the upright area shows, turned about `c`.
    pub fn show(self, p: Pos2, c: Pos2) -> Pos2 {
        if self.active() {
            c + self.show_vec(p - c)
        } else {
            p
        }
    }
    /// The place of the upright area that shows at `p`.
    pub fn back(self, p: Pos2, c: Pos2) -> Pos2 {
        if self.active() {
            c + self.back_vec(p - c)
        } else {
            p
        }
    }
    /// The upright area that covers all of `r` once turned.
    pub fn cover(self, r: Rect) -> Rect {
        if !self.active() || !r.is_positive() {
            return r;
        }
        let c = r.center();
        let corners = [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()];
        Rect::from_points(&corners.map(|p| self.back(p, c)))
    }
    fn angle(self) -> f32 {
        self.degrees.to_radians() as f32
    }

    /// What was painted upright, as it shows.
    fn turn(self, shape: &mut Shape, c: Pos2) {
        let at = |p: &mut Pos2| *p = self.show(*p, c);
        let turned = |a: f32| self.angle() + if self.mirror { -a } else { a };
        match shape {
            Shape::Noop | Shape::Callback(_) => {}
            Shape::Vec(all) => all.iter_mut().for_each(|s| self.turn(s, c)),
            Shape::Circle(s) => at(&mut s.center),
            Shape::Ellipse(s) => {
                at(&mut s.center);
                s.angle = turned(s.angle);
            }
            Shape::LineSegment { points, .. } => points.iter_mut().for_each(at),
            Shape::Path(s) => s.points.iter_mut().for_each(at),
            Shape::QuadraticBezier(s) => s.points.iter_mut().for_each(at),
            Shape::CubicBezier(s) => s.points.iter_mut().for_each(at),
            Shape::Mesh(m) => std::sync::Arc::make_mut(m)
                .vertices
                .iter_mut()
                .for_each(|v| at(&mut v.pos)),
            Shape::Rect(s) => {
                let middle = self.show(s.rect.center(), c);
                s.rect = Rect::from_center_size(middle, s.rect.size());
                s.angle = turned(s.angle);
                if self.mirror {
                    let k = &mut s.corner_radius;
                    std::mem::swap(&mut k.nw, &mut k.ne);
                    std::mem::swap(&mut k.sw, &mut k.se);
                    if let Some(b) = &mut s.brush {
                        let b = std::sync::Arc::make_mut(b);
                        std::mem::swap(&mut b.uv.min.x, &mut b.uv.max.x);
                    }
                }
            }
            // Labels keep reading left to right in a mirrored view.
            Shape::Text(s) => {
                let half = s.galley.rect.center().to_vec2();
                let rot = |a: f32| egui::emath::Rot2::from_angle(a) * half;
                let middle = self.show(s.pos + rot(s.angle), c);
                s.angle = turned(s.angle);
                s.pos = middle - rot(s.angle);
            }
        }
    }
}

/// One frame of the drawing's area with the view turned.
pub(crate) struct Pass {
    turned: Turned,
    window: Rect,
    layer: egui::LayerId,
    first: usize,
    pointer: egui::PointerState,
    events: Vec<egui::Event>,
    menus: (Option<Pos2>, Option<Pos2>),
}

impl Pass {
    /// Before the tools: the pointer where they would find it upright.
    /// `None` with the view upright. The caller hands the tools
    /// [`Turned::cover`] of `window` as the drawing's area.
    pub(crate) fn begin(app: &mut App, ui: &egui::Ui, window: Rect) -> Option<Pass> {
        let turned = app.turned;
        if !turned.active() || !window.is_positive() {
            return None;
        }
        let c = window.center();
        let back = |p: Pos2| turned.back(p, c);
        let (pointer, events) = ui.ctx().input_mut(|i| {
            let kept = (i.pointer.clone(), i.events.clone());
            i.pointer.map_positions(back);
            for e in &mut i.events {
                match e {
                    egui::Event::PointerMoved(p) => *p = back(*p),
                    egui::Event::PointerButton { pos, .. } | egui::Event::Touch { pos, .. } => {
                        *pos = back(*pos);
                    }
                    egui::Event::MouseMoved(d) => *d = turned.back_vec(*d),
                    _ => {}
                }
            }
            kept
        });
        let layer = ui.layer_id();
        let first = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx().0);
        app.canvas_rect = turned.cover(window);
        Some(Pass {
            turned,
            window,
            layer,
            first,
            pointer,
            events,
            menus: app.menu_places(),
        })
    }

    pub(crate) fn response(&self, r: &egui::Response) -> egui::Response {
        let mut r = r.clone();
        r.rect = self.turned.cover(self.window);
        r.interact_rect = r.rect;
        if let Some(p) = r.interact_pointer_pos() {
            r.interact_pointer_pos_or_nan = self.turned.back(p, self.window.center());
        }
        r
    }

    /// After them: what they painted turned, the pointer as it is.
    pub(crate) fn end(self, app: &mut App, ui: &egui::Ui) {
        let (c, turned) = (self.window.center(), self.turned);
        ui.ctx().graphics_mut(|g| {
            let list = g.entry(self.layer);
            for i in self.first..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(i), |s| {
                    turned.turn(&mut s.shape, c);
                    let k = s.clip_rect;
                    if k.is_positive() {
                        let corners =
                            [k.left_top(), k.right_top(), k.left_bottom(), k.right_bottom()];
                        s.clip_rect = Rect::from_points(&corners.map(|p| turned.show(p, c)))
                            .intersect(self.window);
                    }
                });
            }
        });
        ui.ctx().input_mut(|i| {
            i.pointer = self.pointer;
            i.events = self.events;
        });
        app.canvas_rect = self.window;
        // A menu opened by the tools stands where the click was.
        let (context, drop) = app.menu_places();
        let moved = |now: Option<Pos2>, before| now.filter(|_| now != before).map(|p| turned.show(p, c));
        app.move_menus(moved(context, self.menus.0), moved(drop, self.menus.1));
    }
}

impl App {
    /// The page place that shows at `at` on screen.
    pub fn page_at(&self, at: Pos2) -> tracedraw_core::geometry::Point {
        self.view.to_page(self.turned.back(at, self.canvas_rect.center()))
    }

    /// Where a place the view gives shows on screen.
    pub(crate) fn shown_at(&self, p: Pos2) -> Pos2 {
        self.turned.show(p, self.canvas_rect.center())
    }

    /// Turn the view to `turned`; the middle of the window stays.
    pub fn set_turned_view(&mut self, turned: Turned) {
        self.turned = turned;
        self.status = if turned.active() {
            let d = format!("{:.1}", turned.degrees());
            let d = d.strip_suffix(".0").unwrap_or(&d).to_string();
            trf(
                if turned.mirror() { "turned_view.now_mirrored" } else { "turned_view.now" },
                &[("angle", &d)],
            )
        } else {
            crate::i18n::tr("turned_view.upright")
        };
    }

    /// Turn the view `by` degrees more, clockwise.
    pub fn turn_view(&mut self, by: f64) {
        self.set_turned_view(Turned::new(self.turned.degrees + by, self.turned.mirror));
    }

    /// Swap left and right as they show now.
    pub fn mirror_view(&mut self) {
        // Mirrored first and turned after, so the turn goes the other way.
        self.set_turned_view(Turned::new(-self.turned.degrees, !self.turned.mirror));
    }

    fn menu_places(&self) -> (Option<Pos2>, Option<Pos2>) {
        (
            self.context_menu.as_ref().map(|m| m.0),
            self.drop_menu.as_ref().map(|m| m.screen),
        )
    }
    fn move_menus(&mut self, context: Option<Pos2>, drop: Option<Pos2>) {
        if let (Some(p), Some(m)) = (context, self.context_menu.as_mut()) {
            m.0 = p;
        }
        if let (Some(p), Some(m)) = (drop, self.drop_menu.as_mut()) {
            m.screen = p;
        }
    }
}

/// A button in the corner of a turned view that sets it upright again.
pub(crate) fn badge(app: &mut App, ui: &egui::Ui) {
    use crate::ui::tips::RichTip as _;
    if !app.turned.active() {
        return;
    }
    let at = app.canvas_rect.right_top() + egui::vec2(-14.0, 14.0);
    egui::Area::new(egui::Id::new("turned_view_badge"))
        .order(egui::Order::Middle)
        .fixed_pos(at)
        .pivot(egui::Align2::RIGHT_TOP)
        .show(ui.ctx(), |ui| {
            let angle = format!("{:.0}\u{b0}", app.turned.degrees());
            let text = match app.turned.mirror() {
                true => format!("{} {angle}  \u{00D7}", crate::i18n::tr("turned_view.mirrored")),
                false => format!("{angle}  \u{00D7}"),
            };
            if ui
                .add(egui::Button::new(text).wrap_mode(egui::TextWrapMode::Extend))
                .rich_tip(crate::ui::tips::pair("menu.view.turn_upright", "menu.view.turn_upright_desc"))
                .clicked()
            {
                app.set_turned_view(Turned::default());
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let c = egui::pos2(400.0, 300.0);
        for d in [0.0, 15.0, 90.0, 133.7, 180.0, 270.0, 359.0] {
            for m in [false, true] {
                let t = Turned::new(d, m);
                let p = egui::pos2(123.0, 456.0);
                assert!((t.back(t.show(p, c), c) - p).length() < 1e-2, "{d} {m}");
                let r = Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(600.0, 500.0));
                let all = t.cover(r);
                for q in [r.left_top(), r.right_bottom(), r.right_top(), r.left_bottom()] {
                    assert!(all.expand(0.01).contains(t.back(q, r.center())));
                }
            }
        }
        // Clockwise: what was above is at the right.
        let t = Turned::new(90.0, false);
        assert_eq!(t.show(c - egui::vec2(0.0, 10.0), c), c + egui::vec2(10.0, 0.0));
    }

    #[test]
    fn turns_add_up_and_mirroring_swaps_what_shows() {
        let mut app = App::headless();
        for _ in 0..24 {
            app.turn_view(STEP);
        }
        assert!(!app.turned.active());
        app.turn_view(30.0);
        let c = egui::pos2(0.0, 0.0);
        let p = egui::pos2(7.0, 3.0);
        let before = app.turned.show(p, c);
        app.mirror_view();
        let after = app.turned.show(p, c);
        assert!((after.x + before.x).abs() < 1e-4 && (after.y - before.y).abs() < 1e-4);
        app.mirror_view();
        assert!((app.turned.show(p, c) - before).length() < 1e-4);
        assert_eq!(Turned::new(f64::NAN, false), Turned::default());
    }
}
