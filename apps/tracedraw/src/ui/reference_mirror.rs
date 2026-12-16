//! Reference geometry is a snapshot in page millimetres, never part of the selection.
use super::field::NumField;
use crate::{
    app::{App, DockerTab},
    i18n::tr,
    tools::Tool,
};
use egui::{Color32, Key, Modifiers, Ui};
use tracedraw_core::{
    document::GuideLine,
    geometry::{Affine, PathEl, Point, Vec2},
    live::symmetry_mirrors,
    PageId, ShapeId,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Pattern {
    #[default]
    Mirror,
    Quad,
    Radial,
    Linear,
    Matrix,
    Transfer,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Mode {
    #[default]
    Copy,
    Move,
    Link,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Pick {
    #[default]
    Idle,
    Object,
    Line,
    Guide,
    First,
    Second(Point),
}
#[derive(Clone, Copy, Debug)]
struct Axis {
    center: Point,
    angle: f64,
    source: Option<ShapeId>,
}
impl Axis {
    fn between(a: Point, b: Point) -> Option<Self> {
        let v = b - a;
        (v.hypot() > 1e-12).then(|| Self {
            center: a + v * 0.5,
            angle: v.y.atan2(v.x).to_degrees().rem_euclid(180.),
            source: None,
        })
    }
    fn shifted(self, d: f64) -> Point {
        let (s, c) = self.angle.to_radians().sin_cos();
        self.center + Vec2::new(-s * d, c * d)
    }
}
#[derive(Clone, Debug)]
pub struct Mirror {
    pub enabled: bool,
    owner: Option<(u64, PageId)>,
    axis: Axis,
    hover: Option<Axis>,
    pick: Pick,
    tab: usize,
    mode: Mode,
    pattern: Pattern,
    pinned: bool,
    preview: bool,
    continuous: bool,
    offset: f64,
    count: u8,
    rows: u8,
    dx: f64,
    dy: f64,
    edge: usize,
    auto: bool,
    origin: Option<(ShapeId, Point)>,
    flip: bool,
    alternate: bool,
    radial_step: f64,
    extra_turn: f64,
    scale: f64,
    last: Option<(u64, Vec<ShapeId>, Vec<Affine>)>,
    pending: Option<ShapeId>,
}
impl Default for Mirror {
    fn default() -> Self {
        Self {
            enabled: false,
            owner: None,
            axis: Axis {
                center: Point::ZERO,
                angle: 0.,
                source: None,
            },
            hover: None,
            pick: Pick::Idle,
            tab: 0,
            mode: Mode::Copy,
            pattern: Pattern::Mirror,
            pinned: true,
            preview: true,
            continuous: false,
            offset: 0.,
            count: 4,
            rows: 2,
            dx: 10.,
            dy: 10.,
            edge: 0,
            auto: true,
            origin: None,
            flip: false,
            alternate: false,
            radial_step: 0.,
            extra_turn: 0.,
            scale: 100.,
            last: None,
            pending: None,
        }
    }
}
fn owner(app: &App) -> (u64, PageId) {
    (app.engine.instance(), app.page)
}
impl Mirror {
    pub fn close(&mut self) {
        self.enabled = false;
        self.pending = None;
        self.pick = Pick::Idle;
        self.hover = None;
        self.continuous = false;
    }
    pub fn ready(&self, app: &App) -> bool {
        self.owner == Some(owner(app)) && self.pick == Pick::Idle
    }
    fn set(&mut self, axis: Axis, key: (u64, PageId)) {
        self.owner = Some(key);
        self.pending = None;
        self.axis = axis;
        self.hover = None;
        self.pick = Pick::Idle;
    }
    fn recipe(&self) -> (u8, bool) {
        match self.pattern {
            Pattern::Radial => (self.count, true),
            Pattern::Quad => (2, false),
            _ => (1, false),
        }
    }
    fn transforms(&self, axis: Axis) -> Vec<Affine> {
        let center = axis.shifted(self.offset);
        if self.pattern == Pattern::Transfer {
            let Some((_, from)) = self.origin else {
                return vec![];
            };
            if !self.flip && center == from {
                return Vec::new();
            }
            let mut t = Affine::translate(center - from);
            if self.flip {
                t = symmetry_mirrors(center, axis.angle, 1, false)[0] * t;
            }
            return vec![t];
        }
        if self.pattern == Pattern::Radial && self.mode != Mode::Link && self.radial_step != 0. {
            return (1..self.count)
                .filter_map(|k| {
                    let a = (self.radial_step * k as f64) % 360.;
                    (a != 0.).then(|| {
                        Affine::translate(center.to_vec2())
                            * Affine::rotate(a.to_radians())
                            * Affine::translate(-center.to_vec2())
                    })
                })
                .collect();
        }
        if matches!(self.pattern, Pattern::Linear | Pattern::Matrix) {
            let rows = if self.pattern == Pattern::Matrix {
                self.rows
            } else {
                1
            };
            let mut out = Vec::new();
            for j in 0..rows {
                for i in 0..self.count {
                    let d = Vec2::new(
                        i as f64 * self.dx,
                        if self.pattern == Pattern::Linear {
                            i as f64 * self.dy
                        } else {
                            j as f64 * self.dy
                        },
                    );
                    if self.pattern == Pattern::Linear {
                        if d != Vec2::ZERO {
                            let mut t = Affine::translate(d);
                            if self.alternate && i % 2 == 1 {
                                t = t * symmetry_mirrors(center, axis.angle, 1, false)[0];
                            }
                            out.push(t);
                        }
                        continue;
                    }
                    if d != Vec2::ZERO && !(i > 0 && self.dx == 0. || j > 0 && self.dy == 0.) {
                        out.push(Affine::translate(d));
                    }
                }
            }
            return out;
        }
        let (n, rotate) = self.recipe();
        let mut list = symmetry_mirrors(center, axis.angle, n, rotate);
        if self.mode != Mode::Link
            && self.pattern == Pattern::Mirror
            && (self.scale != 100. || self.extra_turn != 0.)
        {
            let after = Affine::translate(center.to_vec2())
                * Affine::rotate(self.extra_turn.to_radians())
                * Affine::scale(self.scale / 100.)
                * Affine::translate(-center.to_vec2());
            list[0] = after * list[0];
        }
        list
    }
    fn candidate(&self, app: &App, p: Point) -> Option<Axis> {
        match self.pick {
            Pick::Idle => None,
            Pick::First => None,
            Pick::Second(a) => Axis::between(a, app.snap_point(p)),
            Pick::Guide => {
                let g = app.page_guides().get(app.guide_at(p)?)?.line;
                let (center, angle) = match g {
                    GuideLine::Horizontal { y } => (Point::new(p.x, y), 0.),
                    GuideLine::Vertical { x } => (Point::new(x, p.y), 90.),
                    GuideLine::Angled { x, y, angle } => (Point::new(x, y), angle),
                };
                Some(Axis {
                    center,
                    angle,
                    source: None,
                })
            }
            Pick::Line | Pick::Object => {
                let id = app.hit_test_where(p, |id| app.selection.contains(&id))?;
                if app.selection.contains(&id) {
                    return None;
                }
                let shape = app.doc().find_shape(id)?;
                if self.pick == Pick::Line {
                    let path = shape.page_path();
                    let [PathEl::MoveTo(a), PathEl::LineTo(b)] = path.elements() else {
                        return None;
                    };
                    let mut axis = Axis::between(*a, *b)?;
                    axis.source = Some(id);
                    return Some(axis);
                }
                let b = shape.bounds();
                let mut center = b.center();
                let d = p - center;
                let angle = match self.edge {
                    1 => {
                        center.x = b.x0;
                        90.
                    }
                    2 => {
                        center.x = b.x1;
                        90.
                    }
                    3 => {
                        center.y = b.y1;
                        0.
                    }
                    4 => {
                        center.y = b.y0;
                        0.
                    }
                    _ if self.auto => {
                        let v = app.selection_bounds().map_or(d, |s| s.center() - center);
                        if v.x.abs() * b.height() > v.y.abs() * b.width() {
                            90.
                        } else {
                            0.
                        }
                    }
                    _ => self.axis.angle,
                };
                Some(Axis {
                    center,
                    angle,
                    source: Some(id),
                })
            }
        }
    }
}
pub fn active(app: &App) -> bool {
    app.reference_mirror.enabled
        && app.drawing_shown()
        && app.pixel_edit.is_none()
        && app.docker_shown(DockerTab::Transformations)
}
pub fn open(app: &mut App) {
    if app.reference_mirror.owner.is_some() && app.reference_mirror.owner != Some(owner(app)) {
        app.reference_mirror = Mirror::default();
    }
    app.open_docker(DockerTab::Transformations);
    app.set_tool(Tool::Pick);
    let ready = app.reference_mirror.ready(app);
    let state = &mut app.reference_mirror;
    state.enabled = true;
    if !ready {
        state.pick = if app.selection.is_empty() {
            Pick::Idle
        } else {
            Pick::Object
        };
        state.hover = None;
    }
}
pub fn apply(app: &mut App) {
    let state = app.reference_mirror.clone();
    if !state.ready(app)
        || app.selection.is_empty()
        || state
            .axis
            .source
            .is_some_and(|id| app.selection.contains(&id))
        || app.engine.in_preview()
        || app.symmetry_edit.is_some()
        || (state.pattern == Pattern::Transfer
            && state
                .origin
                .is_some_and(|(id, _)| app.selection.contains(&id)))
    {
        return;
    }
    let ts = state.transforms(state.axis);
    if ts.is_empty() {
        return;
    }
    let original = app.selection.clone();
    if state.mode == Mode::Copy
        && (app.active_layer().is_none()
            || state.last.as_ref().is_some_and(|(rev, ids, pattern)| {
                *rev == app.engine.revision() && *ids == original && *pattern == ts
            }))
    {
        if app.active_layer().is_some() {
            app.status = tr("font_manager.duplicates");
        }
        return;
    }
    match state.mode {
        Mode::Copy => {
            let mark = app.engine.begin_group();
            for &t in &ts {
                app.select(original.clone());
                app.copy_selection_by(t);
            }
            app.engine.end_group(mark, "mirror.reference");
            app.reference_mirror.last = Some((app.engine.revision(), original.clone(), ts));
            app.select(original);
        }
        Mode::Move => app.transform_selection(ts[0]),
        Mode::Link => {
            if app.selected_symmetry().is_some() || app.symmetry_edit.is_some() {
                return;
            }
            let (n, rotate) = state.recipe();
            app.symmetry_at(
                state.axis.shifted(state.offset),
                state.axis.angle,
                n,
                rotate,
            );
            app.reference_mirror.tab = 3;
            app.reference_mirror.continuous = false;
        }
    }
    if !state.pinned {
        app.reference_mirror.owner = None;
    }
}
pub fn keys(app: &mut App, ctx: &egui::Context) {
    if !active(app) {
        return;
    }
    if app.reference_mirror.owner.is_some() && app.reference_mirror.owner != Some(owner(app)) {
        app.reference_mirror = Mirror::default();
        return;
    }
    if app.tool != Tool::Pick
        || app.symmetry_edit.is_some()
        || ctx.egui_wants_keyboard_input()
        || egui::Popup::is_any_open(ctx)
        || !matches!(app.dialog, super::dialogs::Dialog::None)
    {
        return;
    }
    let pressed = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
    if app.reference_mirror.pick != Pick::Idle && pressed(Key::Tab) {
        let m = &mut app.reference_mirror;
        m.pick = match m.pick {
            Pick::Object => Pick::Line,
            Pick::Line => Pick::Guide,
            Pick::Guide => Pick::First,
            _ => Pick::Object,
        };
        m.hover = None;
    }
    if pressed(Key::Escape) {
        let m = &mut app.reference_mirror;
        if m.pick != Pick::Idle || m.continuous {
            m.pick = Pick::Idle;
            m.hover = None;
            m.continuous = false;
        } else {
            m.close()
        }
    } else if app.reference_mirror.ready(app) && pressed(Key::Enter) {
        apply(app)
    }
}
pub fn input(app: &mut App, r: &egui::Response) -> bool {
    if !active(app)
        || app.tool != Tool::Pick
        || app.symmetry_edit.is_some()
        || !matches!(app.dialog, super::dialogs::Dialog::None)
    {
        return false;
    }
    let picking = app.reference_mirror.pick != Pick::Idle;
    if !picking && !app.reference_mirror.continuous {
        return false;
    }
    if !r.hovered() {
        app.reference_mirror.hover = None;
        app.reference_mirror.pending = None;
        return false;
    }
    let Some(pos) = r.ctx.pointer_hover_pos() else {
        return false;
    };
    r.ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
    let p = app.view.to_page(pos);
    let clicked = r.ctx.input(|i| i.pointer.primary_clicked());
    if picking {
        let mut candidate = app.reference_mirror.candidate(app, p);
        if let Some(axis) = candidate.as_mut() {
            if r.ctx.input(|i| i.modifiers.shift) {
                axis.angle = (axis.angle / 45.).round() * 45.;
            }
        }
        app.reference_mirror.hover = candidate;
        if clicked {
            if app.reference_mirror.pick == Pick::First {
                app.reference_mirror.pick = Pick::Second(app.snap_point(p));
            } else if let Some(axis) = candidate {
                let key = owner(app);
                app.reference_mirror.set(axis, key);
            }
        }
    } else if app.reference_mirror.ready(app) {
        app.reference_mirror.pending = app
            .pick_at(p)
            .filter(|id| Some(*id) != app.reference_mirror.axis.source);
        if clicked {
            if let Some(id) = app.reference_mirror.pending {
                app.select(vec![id]);
                apply(app);
            }
        }
    }
    true
}
pub fn paint(app: &App, p: &egui::Painter) {
    if !active(app)
        || app.tool != Tool::Pick
        || app.symmetry_edit.is_some()
        || !matches!(app.dialog, super::dialogs::Dialog::None)
    {
        return;
    }
    let m = &app.reference_mirror;
    let Some(axis) = m.hover.or_else(|| m.ready(app).then_some(m.axis)) else {
        return;
    };
    let center = axis.shifted(m.offset);
    let pt = app.view.to_screen(center);
    let blue = Color32::from_rgb(30, 140, 255);
    let dir = egui::Vec2::angled(-axis.angle.to_radians() as f32);
    let d = dir * p.clip_rect().size().length();
    let foot = pt + dir * (p.clip_rect().center() - pt).dot(dir);
    if m.pattern == Pattern::Mirror || m.pattern == Pattern::Quad {
        crate::canvas::dashed_polyline(
            p,
            &[foot - d, foot + d],
            egui::Stroke::new(1.5, blue),
            7.,
            4.,
        );
    }
    if m.pattern == Pattern::Quad {
        let d = egui::vec2(-d.y, d.x);
        let f = pt + d.normalized() * (p.clip_rect().center() - pt).dot(d.normalized());
        crate::canvas::dashed_polyline(p, &[f - d, f + d], egui::Stroke::new(1.5, blue), 7., 4.);
    }
    p.circle_stroke(pt, 5., (2., blue));
    if !m.preview || axis.source.is_some_and(|id| app.selection.contains(&id)) {
        return;
    }
    let selection = app.selected_rc();
    let selection: &[tracedraw_core::Shape] = if m.continuous {
        let Some(shape) = m.pending.and_then(|id| app.doc().find_shape(id)) else {
            return;
        };
        std::slice::from_ref(shape)
    } else {
        selection.as_slice()
    };
    let transforms = m.transforms(axis);
    // Large arrays use outline boxes while editing, with full geometry on commit.
    if !m.continuous && transforms.len() * selection.len() > 128 {
        if let Some(b) = app.selection_bounds() {
            for t in transforms {
                let pts = [
                    (b.x0, b.y0),
                    (b.x1, b.y0),
                    (b.x1, b.y1),
                    (b.x0, b.y1),
                    (b.x0, b.y0),
                ]
                .map(|xy| app.view.to_screen(t * Point::from(xy)));
                p.add(egui::Shape::line(pts.to_vec(), egui::Stroke::new(1., blue)));
            }
        }
        return;
    }
    for t in transforms {
        for s in selection.iter() {
            for path in crate::canvas::transform_outline_paths(app, s, t) {
                for (points, _) in crate::canvas::flatten(&path, &app.view) {
                    p.add(egui::Shape::line(
                        points,
                        egui::Stroke::new(1.8, Color32::from_rgba_unmultiplied(246, 32, 142, 185)),
                    ));
                }
            }
        }
    }
}
pub fn overlay(app: &mut App, ui: &Ui, rect: egui::Rect) {
    if !active(app)
        || app.tool != Tool::Pick
        || !app.reference_mirror.ready(app)
        || app.reference_mirror.continuous
        || app.symmetry_edit.is_some()
        || !matches!(app.dialog, super::dialogs::Dialog::None)
        || app.reference_mirror.pattern != Pattern::Mirror
    {
        return;
    }
    let Some(b) = app.selection_bounds() else {
        return;
    };
    let screen = app.view.rect_to_screen(b);
    if !rect.intersects(screen) || rect.width() < 335. || rect.height() < 90. {
        return;
    }
    let x = (screen.center().x - 145.).clamp(rect.left() + 3., rect.right() - 330.);
    let y = if screen.bottom() + 45. < rect.bottom() {
        screen.bottom() + 14.
    } else {
        (screen.top() - 42.).max(rect.top() + 2.)
    };
    let mut m = app.reference_mirror.clone();
    let mut clicked = false;
    egui::Area::new(egui::Id::new("reference mirror overlay"))
        .order(egui::Order::Middle)
        .movable(false)
        .fixed_pos(egui::pos2(x, y))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    direction(ui, &mut m);
                    ui.add(
                        NumField::new(&mut m.offset)
                            .width(65.)
                            .unit_mm(1.)
                            .suffix(" mm")
                            .range(-1e9..=1e9),
                    )
                    .on_hover_text(tr("fx.offset"));
                    clicked = ui.button(tr("docker.apply")).clicked();
                });
            });
        });
    app.reference_mirror = m;
    if clicked {
        apply(app);
    }
}
fn angle(ui: &mut Ui, m: &mut Mirror) {
    ui.label(tr("dialog.angle"));
    if ui
        .add(
            NumField::new(&mut m.axis.angle)
                .width(72.)
                .suffix("°")
                .range(-360.0..=360.0),
        )
        .changed()
    {
        m.auto = false;
    }
}
fn direction(ui: &mut Ui, m: &mut Mirror) {
    for a in [0.0_f64, 90., 45., 135.] {
        let chosen = m.axis.angle.rem_euclid(180.) == a;
        let (rect, r) = ui.allocate_exact_size(egui::vec2(25., 22.), egui::Sense::click());
        let ink = if chosen || r.hovered() {
            Color32::WHITE
        } else {
            ui.visuals().text_color()
        };
        if chosen || r.hovered() {
            ui.painter()
                .rect_filled(rect, 3., Color32::from_rgb(0, 108, 185));
        }
        let axis = egui::Vec2::angled(-a.to_radians() as f32);
        let normal = egui::vec2(-axis.y, axis.x);
        let stroke = egui::Stroke::new(1.5, ink);
        let c = rect.center();
        ui.painter()
            .line_segment([c - normal * 7., c + normal * 7.], stroke);
        for side in [-1., 1.] {
            let tip = c + normal * (7. * side);
            let base = c + normal * (3. * side);
            ui.painter().line_segment([tip, base + axis * 3.5], stroke);
            ui.painter().line_segment([tip, base - axis * 3.5], stroke);
        }
        if r.on_hover_text(format!("{} {a}°", tr("dialog.angle")))
            .clicked()
        {
            m.axis.angle = a;
            m.auto = false;
            m.edge = 0;
        }
    }
}
fn length(ui: &mut Ui, v: &mut f64) {
    ui.add(
        NumField::new(v)
            .unit_mm(1.)
            .width(90.)
            .suffix(" mm")
            .max_decimals(6)
            .range(-1e9..=1e9),
    );
}
pub fn controls(app: &mut App, ui: &mut Ui, bar: bool) {
    let key = owner(app);
    let sel = app.selection_bounds();
    let mut m = app.reference_mirror.clone();
    let mut commit = false;
    let mut choose = false;
    let mut done = false;
    let mut unlink = false;
    if bar {
        ui.strong(tr("dialog.mirror"));
        choose = ui.button(tr("docker.form_reference")).clicked();
        direction(ui, &mut m);
        angle(ui, &mut m);
        ui.checkbox(&mut m.pinned, tr("mirror.pin"));
    } else {
        ui.spacing_mut().item_spacing.y = 6.;
        ui.add_space(3.);
        ui.label(
            egui::RichText::new(tr("mirror.reference"))
                .strong()
                .size(15.),
        );
        ui.horizontal_wrapped(|ui| {
            for (i, k) in [
                "size.quick",
                "dimension.precision",
                "preflight.defaults",
                "mirror.parametric",
            ]
            .iter()
            .enumerate()
            {
                if ui.selectable_label(m.tab == i, tr(k)).clicked() {
                    m.tab = i;
                }
            }
        });
        ui.separator();
        ui.strong(tr("docker.form_reference"));
        ui.horizontal_wrapped(|ui| {
            for (pick, k) in [
                (Pick::Object, "menu.object"),
                (Pick::Line, "dimension.line"),
                (Pick::Guide, "docker.guidelines"),
                (Pick::First, "mirror.points"),
            ] {
                if ui.selectable_label(m.pick == pick, tr(k)).clicked() {
                    m.pick = pick;
                    m.hover = None;
                    m.continuous = false;
                    choose = true;
                }
            }
        });
        if m.pick == Pick::Idle
            && ui
                .add_sized(
                    [ui.available_width(), 24.],
                    egui::Button::new(tr("mirror.choose")),
                )
                .clicked()
        {
            m.pick = Pick::Object;
            choose = true;
        }
        if m.pick != Pick::Idle {
            ui.colored_label(
                Color32::from_rgb(70, 167, 255),
                match m.pick {
                    Pick::Second(_) => format!("{} 2/2", tr("mirror.points")),
                    Pick::First => format!("{} 1/2", tr("mirror.points")),
                    Pick::Line => tr("envelope.straight_line"),
                    Pick::Guide => tr("docker.guidelines"),
                    _ => tr("mirror.choose"),
                },
            );
            if ui.button(tr("dialog.cancel")).clicked() {
                m.pick = Pick::Idle;
                m.hover = None;
            }
        }
        ui.checkbox(&mut m.pinned, tr("mirror.pin"));
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("fxp.direction"));
            if ui.selectable_label(m.auto, tr("fxp.auto")).clicked() {
                m.auto = true;
                m.edge = 0;
            }
            direction(ui, &mut m);
        });
        match m.tab {
            1 => {
                ui.horizontal_wrapped(|ui| {
                    for (i, t) in ["C", "◀", "▶", "\u{23F6}", "\u{23F7}"].iter().enumerate() {
                        if ui.selectable_label(m.edge == i, *t).clicked() {
                            m.edge = i;
                            m.pick = Pick::Object;
                            choose = true;
                        }
                    }
                });
                if ui
                    .add_enabled(
                        sel.is_some(),
                        egui::Button::new(tr("docker.align_center_short")),
                    )
                    .clicked()
                {
                    if let Some(b) = sel {
                        m.set(
                            Axis {
                                center: b.center(),
                                source: None,
                                ..m.axis
                            },
                            key,
                        );
                    }
                }
                let mut changed = false;
                ui.horizontal_wrapped(|ui| {
                    for (name, v) in [("X", &mut m.axis.center.x), ("Y", &mut m.axis.center.y)] {
                        ui.label(name);
                        changed |= ui
                            .add(
                                NumField::new(v)
                                    .unit_mm(1.)
                                    .width(88.)
                                    .suffix(" mm")
                                    .max_decimals(6)
                                    .range(-1e9..=1e9),
                            )
                            .changed();
                    }
                });
                if changed {
                    m.axis.source = None;
                    m.set(m.axis, key);
                }
                ui.horizontal(|ui| {
                    angle(ui, &mut m);
                });
                ui.horizontal(|ui| {
                    ui.label(tr("fx.offset"));
                    length(ui, &mut m.offset);
                });
                if m.pattern == Pattern::Mirror && m.mode != Mode::Link {
                    ui.horizontal(|ui| {
                        ui.label(tr("coords.angle"));
                        ui.add(
                            NumField::new(&mut m.extra_turn)
                                .suffix("°")
                                .range(-360.0..=360.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr("fxp.scale"));
                        ui.add(
                            NumField::new(&mut m.scale)
                                .suffix("%")
                                .range(0.001..=100000.),
                        );
                    });
                }
            }
            2 => {
                ui.horizontal_wrapped(|ui| {
                    for (kind, k) in [
                        (Pattern::Mirror, "dialog.mirror"),
                        (Pattern::Quad, "mirror.quad"),
                        (Pattern::Radial, "fill.radial"),
                        (Pattern::Linear, "fill.linear"),
                        (Pattern::Matrix, "docker.picture_mosaic_array"),
                        (Pattern::Transfer, "dialog.symbol_merge_to"),
                    ] {
                        if ui.selectable_label(m.pattern == kind, tr(k)).clicked() {
                            m.pattern = kind;
                            m.mode = Mode::Copy;
                            if matches!(kind, Pattern::Linear | Pattern::Matrix)
                                && m.owner.is_none()
                            {
                                if let Some(b) = sel {
                                    m.set(
                                        Axis {
                                            center: b.center(),
                                            source: None,
                                            ..m.axis
                                        },
                                        key,
                                    );
                                }
                            }
                        }
                    }
                });
                if m.pattern == Pattern::Transfer {
                    ui.horizontal(|ui| {
                        if ui.button(tr("border_grommet.source")).clicked() {
                            m.origin = None;
                            m.pick = Pick::Object;
                            m.edge = 0;
                            choose = true;
                        }
                        if ui
                            .add_enabled(
                                m.axis.source.is_some() && m.ready(app),
                                egui::Button::new(tr("print.destination")),
                            )
                            .clicked()
                        {
                            m.origin = m.axis.source.map(|id| (id, m.axis.center));
                            m.pick = Pick::Object;
                            m.edge = 0;
                            choose = true;
                        }
                    });
                    ui.checkbox(&mut m.flip, tr("dialog.mirror"));
                }
                if m.pattern == Pattern::Radial && m.mode != Mode::Link {
                    ui.horizontal(|ui| {
                        ui.label(tr("dialog.angle"));
                        ui.add(
                            NumField::new(&mut m.radial_step)
                                .suffix("°")
                                .range(-360.0..=360.0),
                        );
                        if ui.button(tr("fxp.auto")).clicked() {
                            m.radial_step = 0.;
                        }
                    });
                }
                if m.pattern == Pattern::Linear {
                    ui.checkbox(&mut m.alternate, tr("dialog.mirror"));
                }
                if matches!(
                    m.pattern,
                    Pattern::Linear | Pattern::Matrix | Pattern::Radial
                ) {
                    ui.horizontal(|ui| {
                        ui.label(tr("mirror.total"));
                        ui.add(egui::DragValue::new(&mut m.count).range(2..=32));
                    });
                }
                if matches!(m.pattern, Pattern::Linear | Pattern::Matrix) {
                    ui.horizontal(|ui| {
                        ui.label("ΔX");
                        length(ui, &mut m.dx);
                    });
                    if m.pattern == Pattern::Matrix {
                        ui.horizontal(|ui| {
                            ui.label(tr("grid_cut.rows"));
                            ui.add(egui::DragValue::new(&mut m.rows).range(2..=16));
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.label("ΔY");
                        length(ui, &mut m.dy);
                    });
                }
            }
            3 => {
                if app.symmetry_edit.is_some() {
                    done = ui.button(tr("menu.object.symmetry_finish")).clicked();
                } else if app.selected_symmetry().is_some() {
                    if ui.button(tr("menu.object.symmetry_edit")).clicked() {
                        app.edit_symmetry();
                    }
                    unlink = ui.button(tr("menu.object.symmetry_break")).clicked();
                }
                if app.symmetry_edit.is_some() {
                    ui.label(tr("status.editing_symmetry"));
                } else {
                    ui.label(tr("menu.object.symmetry_create"));
                }
            }
            _ => {}
        }
        ui.separator();
        ui.strong(tr("docker.corners_operation"));
        ui.radio_value(&mut m.mode, Mode::Copy, tr("mirror.copy"));
        if m.pattern == Pattern::Mirror {
            ui.radio_value(&mut m.mode, Mode::Move, tr("mirror.move"));
        }
        if !matches!(
            m.pattern,
            Pattern::Linear | Pattern::Matrix | Pattern::Transfer
        ) {
            ui.radio_value(&mut m.mode, Mode::Link, tr("recolor.link"));
        }
        ui.separator();
        ui.checkbox(&mut m.preview, tr("dialog.preview"));
        if !m.pinned || m.mode == Mode::Link || m.pick != Pick::Idle {
            m.continuous = false;
        }
        ui.add_enabled(
            m.ready(app) && m.mode != Mode::Link && m.pinned,
            egui::Checkbox::new(&mut m.continuous, tr("mirror.continuous")),
        );
    }
    if choose {
        if bar {
            m.pick = Pick::Object;
        }
        m.hover = None;
        m.continuous = false;
        app.set_tool(Tool::Pick);
    }
    if !m.pinned {
        m.continuous = false;
    }
    let can = m.ready(app)
        && (m.pattern != Pattern::Transfer || m.origin.is_some())
        && sel.is_some()
        && !m.axis.source.is_some_and(|id| app.selection.contains(&id))
        && app.symmetry_edit.is_none()
        && (m.mode != Mode::Link || app.selected_symmetry().is_none());
    if !bar {
        ui.add_space(6.);
    }
    let button_size = if bar {
        egui::vec2(64., 22.)
    } else {
        egui::vec2(ui.available_width(), 28.)
    };
    commit |= ui
        .add_enabled(
            can,
            egui::Button::new(egui::RichText::new(tr("docker.apply")).color(Color32::WHITE))
                .min_size(button_size)
                .fill(Color32::from_rgb(0, 108, 185)),
        )
        .clicked();
    app.reference_mirror = m;
    if done {
        app.finish_symmetry_edit();
    }
    if unlink {
        app.break_symmetry_link();
    }
    if commit {
        apply(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{geometry::Rect, ShapeKind};
    fn setup() -> App {
        let mut app = App::headless();
        let mut add = |x, y, w, h| {
            app.new_shape(ShapeKind::Rect {
                rect: Rect::new(x, y, x + w, y + h),
                radius: 0.,
                corners: None,
            })
            .unwrap()
        };
        let base = add(0., 0., 120., 100.);
        let a = add(20., 10., 8., 4.);
        let b = add(90., 17., 10., 6.);
        app.select(vec![a, b]);
        let key = owner(&app);
        app.reference_mirror.set(
            Axis {
                center: Point::new(60., 50.),
                angle: 0.,
                source: Some(base),
            },
            key,
        );
        app
    }
    fn count(app: &App) -> usize {
        app.page_layers().iter().map(|l| l.shapes.len()).sum()
    }
    #[test]
    fn copy_pair_leaves_plate_and_originals_and_undoes_once() {
        let mut app = setup();
        let ids = app.selection.clone();
        let before = count(&app);
        let b = app.selection_bounds().unwrap();
        apply(&mut app);
        assert_eq!(app.selection, ids);
        assert_eq!(count(&app), before + 2);
        assert_eq!(app.selection_bounds().unwrap(), b);
        let ref_id = app.reference_mirror.axis.source.unwrap();
        assert_eq!(
            app.doc().find_shape(ref_id).unwrap().bounds().center(),
            Point::new(60., 50.)
        );
        let last = app
            .page_layers()
            .into_iter()
            .flat_map(|l| l.shapes.iter())
            .map(|s| s.bounds().center().y)
            .collect::<Vec<_>>();
        assert!(last.contains(&88.) && last.contains(&80.), "{last:?}");
        app.undo();
        assert_eq!(count(&app), before);
    }
    #[test]
    fn precise_axis_and_patterns() {
        let mut app = setup();
        let axis = Axis::between(Point::ZERO, Point::new(2., 2.)).unwrap();
        let t = app.reference_mirror.transforms(axis)[0];
        assert!((t * Point::new(7., 2.) - Point::new(2., 7.)).hypot() < 1e-9);
        assert!(Axis::between(Point::ZERO, Point::ZERO).is_none());
        for (kind, n) in [
            (Pattern::Quad, 3),
            (Pattern::Radial, 3),
            (Pattern::Linear, 3),
            (Pattern::Matrix, 7),
        ] {
            app.reference_mirror.pattern = kind;
            let before = count(&app);
            apply(&mut app);
            assert_eq!(count(&app), before + 2 * n);
            app.undo();
            assert_eq!(count(&app), before);
        }
    }
    #[test]
    fn move_and_link() {
        let mut app = setup();
        app.reference_mirror.mode = Mode::Move;
        let b = app.selection_bounds().unwrap();
        apply(&mut app);
        assert!((app.selection_bounds().unwrap().y0 - (100. - b.y1)).abs() < 1e-7);
        app.undo();
        let mut linked = setup();
        linked.reference_mirror.mode = Mode::Link;
        apply(&mut linked);
        let (_, p, a, n) = linked.edited_symmetry().unwrap();
        assert_eq!((p, a, n), (Point::new(60., 50.), 0., 1));
    }
    #[test]
    fn transfer_and_diagonal_series() {
        let mut m = Mirror::default();
        m.pattern = Pattern::Linear;
        m.dx = 0.;
        m.dy = 5.;
        assert_eq!(m.transforms(m.axis)[2] * Point::ZERO, Point::new(0., 15.));
        let a = setup();
        m.pattern = Pattern::Transfer;
        m.origin = Some((a.selection[0], Point::new(5., 4.)));
        assert_eq!(
            m.transforms(m.axis)[0] * Point::new(6., 6.),
            Point::new(1., 2.)
        );
    }
    #[test]
    fn reference_is_protected_and_repeat_skips_identical_copies() {
        let mut app = setup();
        let n = count(&app);
        apply(&mut app);
        apply(&mut app);
        assert_eq!(count(&app), n + 2);
        app.select(vec![app.reference_mirror.axis.source.unwrap()]);
        apply(&mut app);
        assert_eq!(count(&app), n + 2);
    }
    #[test]
    fn line_and_guide_can_be_exact_references() {
        use tracedraw_core::{
            document::{Guide, GuideLine},
            BezPath,
        };
        let mut app = setup();
        let ids = app.selection.clone();
        let mut path = BezPath::new();
        path.move_to((180., 30.));
        path.line_to((200., 50.));
        app.new_shape(ShapeKind::Path {
            path,
            closed: false,
        })
        .unwrap();
        app.select(ids.clone());
        app.reference_mirror.pick = Pick::Line;
        let a = app
            .reference_mirror
            .candidate(&app, Point::new(190., 40.))
            .unwrap();
        assert_eq!(a.angle, 45.);
        assert_eq!(a.center, Point::new(190., 40.));
        app.show_guides = true;
        app.set_guides(
            vec![Guide::from(GuideLine::Horizontal { y: 35. })],
            "Guides",
        );
        app.reference_mirror.pick = Pick::Guide;
        let a = app
            .reference_mirror
            .candidate(&app, Point::new(20., 35.))
            .unwrap();
        assert_eq!(a.center.y, 35.);
        assert_eq!(a.angle, 0.);
    }
    #[test]
    fn fixed_axis_is_local_to_one_engine_and_page() {
        let app = setup();
        let other = setup();
        assert!(app.reference_mirror.ready(&app));
        assert!(!app.reference_mirror.ready(&other));
    }
    #[test]
    fn panels_render_without_editing() {
        let mut app = setup();
        open(&mut app);
        let ctx = crate::theme::ui_context();
        let n = count(&app);
        for i in 0..4 {
            app.reference_mirror.tab = i;
            let mut frame = ctx.run_ui(Default::default(), |ui| {
                controls(&mut app, ui, true);
                controls(&mut app, ui, false);
                paint(&app, ui.painter());
            });
            frame.textures_delta.clear();
        }
        assert_eq!(count(&app), n);
    }
}

#[cfg(test)]
pub(crate) fn pick_fixture(app: &mut App) {
    let key = owner(app);
    let axis = app
        .reference_mirror
        .candidate(app, Point::new(98., 50.))
        .expect("plate");
    app.reference_mirror.set(axis, key);
}
