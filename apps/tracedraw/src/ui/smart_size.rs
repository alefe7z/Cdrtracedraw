//! The editor's Object Size window. Only the document preview touches geometry.
use super::{
    dialogs::{end_object_size_preview, object_size_live, object_size_ok},
    field, propbar,
};
use crate::{
    app::{App, Units},
    i18n::tr,
};
use egui::{
    pos2, vec2, Align2, Color32 as C, Context, FontId, Id, Order, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui,
};
use tracedraw_core::{geometry::Affine, ShapeKind};

const BLUE: C = C::from_rgb(0, 142, 231);
const INK: C = C::from_gray(240);
const EDGE: C = C::from_gray(106);
const W: f32 = 370.;
type Size = (f64, f64);

#[derive(Clone)]
struct Panel {
    base: Size,
    origin: (u8, u8),
    units: Units,
    tab: usize,
    live: bool,
    labels: bool,
    pin: bool,
    pick: bool,
    more: bool,
    copies: usize,
    factor: f64,
    step: f64,
    pos: Pos2,
    favorites: Vec<Size>,
    history: Vec<Size>,
}
impl Panel {
    fn resize(&self, size: &mut Size, axis: usize, value: f64, lock: bool) {
        if !value.is_finite() || value <= 0. {
            return;
        }
        let old = *size;
        if axis == 0 {
            size.0 = value;
            if lock && old.0 > 0. {
                size.1 = old.1 * (value / old.0)
            }
        } else {
            size.1 = value;
            if lock && old.1 > 0. {
                size.0 = old.0 * (value / old.1)
            }
        }
        if !size.0.is_finite() || !size.1.is_finite() || size.0.max(size.1) > 1e10 {
            *size = old;
        }
    }
    fn reset(&mut self, size: &mut Size) {
        *size = self.base;
        self.copies = 0;
        self.factor = 100.;
        self.pick = false;
    }
    fn commit(&mut self, app: &mut App, size: Size, locked: bool) {
        app.object_origin = self.origin;
        // A preview already occupies a step. Rebuild it inside the group
        // when copies must share the same Undo command.
        if self.copies > 0 {
            end_object_size_preview(app);
        }
        let mark = app.engine.begin_group();
        object_size_ok(app, size.0, size.1, locked);
        for _ in 0..self.copies {
            let Some(b) = app.selection_bounds() else {
                break;
            };
            let s = self.factor / 100.;
            if b.width().max(b.height()) * s > 1e10 || b.width().max(b.height()) * s < 0.001 {
                break;
            }
            let p = propbar::origin_point(b, self.origin).to_vec2();
            app.copy_selection_by(Affine::translate(p) * Affine::scale(s) * Affine::translate(-p));
        }
        app.engine.end_group(mark, "dialog.object_size");
        self.history.retain(|x| *x != size);
        self.history.insert(0, size);
        self.history.truncate(12);
        self.base = app
            .selection_bounds()
            .map_or(size, |b| (b.width(), b.height()));
        self.copies = 0;
    }
}
fn text(ui: &Ui, r: Rect, label: &str, px: f32, center: bool) {
    let font = FontId::proportional(px);
    let width = ui
        .painter()
        .layout_no_wrap(label.into(), font.clone(), INK)
        .size()
        .x;
    let scale = (r.width() / width.max(1.)).min(1.);
    let (p, a) = if center {
        (r.center(), Align2::CENTER_CENTER)
    } else {
        (r.left_center(), Align2::LEFT_CENTER)
    };
    ui.painter()
        .text(p, a, label, FontId::proportional(px * scale), INK);
}
fn frame(ui: &Ui, r: Rect, bg: C, edge: C) {
    ui.painter().rect_filled(r, 1., bg);
    ui.painter()
        .rect_stroke(r, 1., Stroke::new(0.8, edge), StrokeKind::Inside);
}
fn hit(ui: &mut Ui, r: Rect, id: &str, active: bool, boxed: bool) -> egui::Response {
    let a = ui
        .interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if active || a.hovered() || boxed {
        frame(
            ui,
            r,
            if active {
                C::from_rgb(0, 111, 193)
            } else if a.hovered() {
                C::from_gray(77)
            } else {
                C::from_gray(54)
            },
            if active { BLUE } else { EDGE },
        );
    }
    a
}
fn icon(ui: &mut Ui, r: Rect, id: &str, tip: &str, on: bool) -> bool {
    let a = hit(ui, r, id, false, matches!(id, "swap" | "undo" | "pick"));
    let c = r.center();
    let p = ui.painter();
    let color = if on { BLUE } else { INK };
    let st = Stroke::new(1.25, color);
    let line = |pts: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            pts.iter().map(|&(x, y)| c + vec2(x, y)).collect(),
            st,
        ));
    };
    match id {
        "lock" => {
            p.rect_filled(
                Rect::from_center_size(c + vec2(0., 3.), vec2(12., 9.)),
                1.,
                color,
            );
            line(&[
                (-4., 0.),
                (-4., -5.),
                (-2., -8.),
                (2., -8.),
                (4., -5.),
                (4., if on { 0. } else { -3. }),
            ]);
        }
        "swap" => {
            line(&[(-5., 0.), (-8., -3.), (6., -3.)]);
            line(&[(-8., -3.), (-5., -6.)]);
            line(&[(5., 0.), (8., 3.), (-6., 3.)]);
            line(&[(8., 3.), (5., 6.)]);
        }
        "pick" => {
            line(&[
                (-7., 7.),
                (-6., 3.),
                (2., -5.),
                (5., -2.),
                (-3., 6.),
                (-7., 7.),
            ]);
            line(&[(0., -6.), (6., 0.)]);
            p.circle_filled(c + vec2(5., -5.), 2.6, color);
        }
        "pin" => {
            line(&[
                (-4., -6.),
                (4., -6.),
                (2., -4.),
                (2., -1.),
                (5., 2.),
                (-5., 2.),
                (-2., -1.),
                (-2., -4.),
                (-4., -6.),
            ]);
            line(&[(0., 2.), (0., 7.)]);
        }
        "close" => {
            line(&[(-5., -5.), (5., 5.)]);
            line(&[(5., -5.), (-5., 5.)]);
        }
        "undo" => {
            line(&[(-6., -7.), (-6., -2.), (-1., -2.)]);
            line(&[
                (-6., -2.),
                (-3., -5.),
                (2., -6.),
                (6., -3.),
                (6., 3.),
                (3., 6.),
                (-2., 6.),
                (-5., 4.),
            ]);
        }
        _ => {
            p.circle_stroke(c, 6., st);
            line(&[(0., -4.), (0., 0.), (4., 0.)]);
        }
    }
    a.on_hover_text(tr(tip)).clicked()
}
fn number(v: f64, full: bool) -> String {
    let mut t = format!("{v:.3}");
    if !full {
        t = t.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if crate::i18n::language() == "pt-BR" {
        t = t.replace('.', ",");
    }
    t
}
// Keep the raw expression until blur. Evaluate each valid edit, not the
// displayed rounded value, so tabbing never rounds the underlying drawing.
fn input(
    ui: &mut Ui,
    r: Rect,
    id: Id,
    u: Units,
    mm: f64,
    focus: bool,
    inline: bool,
    step: f64,
) -> Option<f64> {
    let focused = ui.memory(|m| m.has_focus(id));
    let mut buf = if focused && !focus {
        ui.data(|d| d.get_temp::<String>(id))
            .unwrap_or_else(|| number(u.from_mm(mm), !inline))
    } else {
        number(u.from_mm(mm), !inline)
    };
    if inline && !focused {
        buf.push_str(&format!(" {}", u.short()));
    }
    let ink = if inline {
        C::from_rgb(0, 103, 221)
    } else {
        INK
    };
    frame(
        ui,
        r,
        if inline { C::WHITE } else { C::from_gray(24) },
        if inline || focused { BLUE } else { EDGE },
    );
    let mut inner = r.shrink(2.);
    let mut value = None;
    if !inline {
        inner.max.x -= 15.;
        let x = r.right() - 14.;
        ui.painter().vline(x, r.y_range(), Stroke::new(0.7, EDGE));
        for (i, d) in [(0, -1.), (1, 1.)] {
            let boxr = Rect::from_min_size(
                pos2(x, r.top() + i as f32 * r.height() / 2.),
                vec2(14., r.height() / 2.),
            );
            let a = ui.interact(boxr, id.with(i), Sense::click());
            let c = boxr.center();
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    c + vec2(-3., -d * 2.),
                    c + vec2(3., -d * 2.),
                    c + vec2(0., d * 2.),
                ],
                if a.hovered() { BLUE } else { INK },
                Stroke::NONE,
            ));
            if a.clicked() {
                value = Some(mm - u.to_mm(step) * d as f64);
            }
        }
    }
    let a = ui.place(
        inner,
        egui::TextEdit::singleline(&mut buf)
            .id(id)
            .font(FontId::proportional(12.))
            .margin(0)
            .frame(egui::Frame::NONE)
            .text_color(ink)
            .horizontal_align(if inline {
                egui::Align::Center
            } else {
                egui::Align::Min
            })
            .vertical_align(egui::Align::Center),
    );
    if focus {
        a.request_focus();
    }
    field::select_all_when_focused(ui, &a, focus || a.gained_focus(), &buf);
    if a.changed() {
        value = field::parse(&buf, Some(u.mm())).map(|v| u.to_mm(v));
    }
    if a.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, buf));
    }
    value
}
fn dimensions(ctx: &Context, b: Rect, state: &Panel, size: &mut Size, locked: bool) {
    let screen = ctx.content_rect();
    let pen = Stroke::new(1., C::from_rgb(0, 103, 221));
    let p = ctx.layer_painter(egui::LayerId::new(Order::Middle, Id::new("size guides")));
    for i in 0..2 {
        let (a, z, offset) = if i == 0 {
            (
                b.left_top(),
                b.right_top(),
                vec2(
                    0.,
                    if b.top() > screen.top() + 50. {
                        -36.
                    } else {
                        36.
                    },
                ),
            )
        } else {
            (
                b.left_top(),
                b.left_bottom(),
                vec2(
                    if b.left() > screen.left() + 82. {
                        -58.
                    } else {
                        58.
                    },
                    0.,
                ),
            )
        };
        let start = a + offset;
        let end = z + offset;
        for (tip, base) in [(start, a), (end, z)] {
            p.line_segment([base + offset * 0.2, tip + offset * 0.15], pen);
            let d = (start + (end - start) * 0.5 - tip).normalized();
            if d.length() > 0. {
                p.add(egui::Shape::convex_polygon(
                    vec![
                        tip,
                        tip + d * 9. + d.rot90() * 3.,
                        tip + d * 9. - d.rot90() * 3.,
                    ],
                    pen.color,
                    Stroke::NONE,
                ));
            }
        }
        p.line_segment([start, end], pen);
        let center = start + (end - start) * 0.5;
        let id = Id::new(("object dimension", i));
        egui::Area::new(id)
            .order(Order::Foreground)
            .fade_in(false)
            .fixed_pos(center - vec2(35., 10.))
            .default_size(vec2(70., 20.))
            .show(ctx, |ui| {
                let r = ui.allocate_exact_size(vec2(70., 20.), Sense::hover()).0;
                if let Some(v) = input(
                    ui,
                    r,
                    id.with("field"),
                    state.units,
                    if i == 0 { size.0 } else { size.1 },
                    false,
                    true,
                    state.step,
                ) {
                    state.resize(size, i, v, locked);
                }
            });
    }
}
fn check(ui: &mut Ui, r: Rect, id: &str, v: &mut bool) {
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if resp.clicked() {
        *v = !*v;
    }
    let c = r.left_center() + vec2(7., 0.);
    frame(
        ui,
        Rect::from_center_size(c, vec2(13., 13.)),
        if *v { BLUE } else { C::from_gray(38) },
        if resp.hovered() {
            INK
        } else if *v {
            BLUE
        } else {
            EDGE
        },
    );
    if *v {
        ui.painter().add(egui::Shape::line(
            vec![c + vec2(-4., 0.), c + vec2(-1., 3.), c + vec2(4., -3.)],
            Stroke::new(1.4, C::WHITE),
        ));
    }
    text(
        ui,
        Rect::from_min_max(r.min + vec2(20., 0.), r.max),
        &tr(id),
        12.,
        false,
    );
}
fn row(ui: &mut Ui, r: Rect, body: impl FnOnce(&mut Ui)) {
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(r)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        body,
    );
}
fn extra(ui: &mut Ui, state: &mut Panel, size: &mut Size, locked: bool, r: Rect) {
    let u = state.units;
    if state.tab == 1 {
        for i in 0..2 {
            row(ui, r.translate(vec2(0., i as f32 * 26.)), |ui| {
                ui.label(tr(if i == 0 {
                    "dialog.width"
                } else {
                    "dialog.height"
                }));
                let base = if i == 0 { state.base.0 } else { state.base.1 };
                let mut pct = if base > 0. {
                    100. * (if i == 0 { size.0 } else { size.1 }) / base
                } else {
                    0.
                };
                if ui
                    .add(
                        egui::DragValue::new(&mut pct)
                            .range(0.001..=100000.)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    state.resize(size, i, base * pct / 100., locked);
                }
                ui.label(format!("{} {}", number(u.from_mm(base), false), u.short()));
            });
        }
    } else if state.tab == 2 {
        row(ui, r, |ui| {
            ui.label(tr("print.copies"));
            ui.add(egui::DragValue::new(&mut state.copies).range(0..=100));
            ui.label(tr("fxp.scale"));
            ui.add(
                egui::DragValue::new(&mut state.factor)
                    .range(1.0..=500.)
                    .suffix(" %"),
            );
        });
        row(ui, r.translate(vec2(0., 26.)), |ui| {
            ui.label(tr("docker.fit_to_path_spin_progressive"));
            let s = (state.factor / 100.).powi(state.copies as i32);
            ui.label(format!(
                "{} × {} {}",
                number(u.from_mm(size.0 * s), false),
                number(u.from_mm(size.1 * s), false),
                u.short()
            ));
        });
    }
}
pub(super) fn show(
    app: &mut App,
    ctx: &Context,
    w: &mut f64,
    h: &mut f64,
    locked: &mut bool,
    fresh: &mut bool,
) -> bool {
    let Some(b) = app.selection_bounds() else {
        return true;
    };
    let bounds = app.view.rect_to_screen(b);
    let id = Id::new("smart object size");
    let first = std::mem::take(fresh);
    let mut size = (*w, *h);
    let screen = ctx.content_rect();
    let x = if bounds.right() + W + 42. < screen.right() {
        bounds.right() + 38.
    } else {
        bounds.left() - W - 46.
    };
    let mut state = ctx.data(|d| d.get_temp::<Panel>(id)).unwrap_or(Panel {
        base: size,
        origin: app.object_origin,
        units: app.units,
        tab: 0,
        live: true,
        labels: true,
        pin: false,
        pick: false,
        more: false,
        copies: 0,
        factor: 100.,
        step: 0.1,
        pos: pos2(x, bounds.center().y - 139.),
        favorites: vec![],
        history: vec![],
    });
    if first {
        state.base = size;
        state.origin = app.object_origin;
        state.units = app.units;
        state.tab = 0;
        state.pick = false;
        state.copies = 0;
        state.factor = 100.;
        if !state.pin {
            state.pos = pos2(x, bounds.center().y - 139.);
        }
    }
    let before = state.origin;
    let circle = app.selection.len() == 1
        && app
            .selected_rc()
            .first()
            .is_some_and(|s| matches!(s.kind, ShapeKind::Ellipse { arc: None, .. }));
    let popup = egui::Popup::is_any_open(ctx);
    let (enter, esc) = ctx.input(|i| {
        (
            i.key_pressed(egui::Key::Enter),
            i.key_pressed(egui::Key::Escape),
        )
    });
    let mut close = false;
    let mut apply = false;
    let mut ok = false;
    if !popup && esc {
        if state.pick {
            state.pick = false;
        } else {
            close = true;
        }
    }
    if state.labels {
        dimensions(ctx, bounds, &state, &mut size, *locked);
    }
    let more = state.more;
    let ext = if state.tab == 0 { 0. } else { 54. };
    let height = 278. + ext + if more { 32. } else { 0. };
    state.pos.x = state
        .pos
        .x
        .clamp(screen.left(), (screen.right() - W).max(screen.left()));
    state.pos.y = state
        .pos
        .y
        .clamp(screen.top(), (screen.bottom() - height).max(screen.top()));
    let area = Rect::from_min_size(state.pos, vec2(W, height));
    if state.pick {
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if let Some(at) = ctx.input(|i| {
            i.pointer
                .interact_pos()
                .filter(|p| !area.contains(*p) && i.pointer.primary_clicked())
        }) {
            if let Some(target) = app.hit_test(app.view.to_page(at)).and_then(|id| {
                app.doc()
                    .shape(id)
                    .ok()
                    .map(|(_, s)| app.own_visual_bounds(s))
            }) {
                size = (target.width(), target.height());
                state.pick = false;
            }
        }
    }
    egui::Area::new(id)
        .fixed_pos(state.pos)
        .order(Order::Foreground)
        .fade_in(false)
        .default_size(area.size())
        .show(ctx, |ui| {
            let o = ui.min_rect().min;
            ui.set_min_size(area.size());
            let r = |x, y, w, h| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
            let p = ui.painter().clone();
            let rule = |y| {
                p.hline(o.x + 12. ..=o.x + 358., o.y + y, Stroke::new(0.7, EDGE));
            };
            frame(ui, r(0., 0., W, height), C::from_gray(38), C::from_gray(19));
            p.rect_filled(r(0., 0., W, 26.), 1., C::from_gray(27));
            let drag = ui.interact(r(0., 0., 302., 26.), id.with("drag"), Sense::drag());
            if drag.dragged() {
                state.pos += drag.drag_delta();
            }
            let pen = Stroke::new(1., INK);
            for x in [13., 31.] {
                p.vline(o.x + x, o.y + 8. ..=o.y + 18., pen);
            }
            for sign in [-1., 1.] {
                p.arrow(o + vec2(22., 13.), vec2(8. * sign, 0.), pen);
            }
            text(
                ui,
                r(41., 0., 255., 26.),
                &tr("dialog.object_size"),
                14.,
                false,
            );
            if icon(ui, r(304., 1., 28., 24.), "pin", "size.pin", state.pin) {
                state.pin = !state.pin;
            }
            close |= icon(ui, r(338., 1., 28., 24.), "close", "dialog.cancel", false);
            for (i, key) in ["size.quick", "dimension.precision", "menu.effects.creative"]
                .iter()
                .enumerate()
            {
                let a = r(12. + 116. * i as f32, 26., 114., 24.);
                if hit(ui, a, key, false, false).clicked() {
                    state.tab = i;
                    if i != 2 {
                        state.copies = 0;
                    }
                    ctx.request_repaint();
                }
                text(ui, a, &tr(key), 13., true);
                if state.tab == i {
                    p.rect_filled(
                        Rect::from_min_size(a.left_bottom() - vec2(0., 3.), vec2(112., 3.)),
                        0.,
                        BLUE,
                    );
                }
            }
            rule(50.);
            for i in 0..2 {
                let y = 60. + i as f32 * 25.;
                let label = r(15., y, 63., 21.);
                let a = ui
                    .interact(label, id.with(("label", i)), Sense::drag())
                    .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                text(
                    ui,
                    label,
                    &tr(if i == 0 {
                        "dialog.width"
                    } else {
                        "dialog.height"
                    }),
                    12.,
                    false,
                );
                let v = if i == 0 { size.0 } else { size.1 };
                let mut change = input(
                    ui,
                    r(82., y, 85., 21.),
                    id.with(("box", i)),
                    state.units,
                    v,
                    first && i == 0,
                    false,
                    state.step,
                );
                if a.dragged() {
                    let f = ui.input(|i| {
                        if i.modifiers.shift {
                            10.
                        } else if i.modifiers.ctrl {
                            0.1
                        } else {
                            1.
                        }
                    });
                    change = Some(v + state.units.to_mm(state.step * f * a.drag_delta().x as f64));
                }
                if let Some(new) = change {
                    state.resize(&mut size, i, new, *locked);
                }
            }
            for y in [70., 95.] {
                p.hline(o.x + 171. ..=o.x + 178., o.y + y, pen);
            }
            p.vline(o.x + 178., o.y + 70. ..=o.y + 95., pen);
            p.hline(o.x + 178. ..=o.x + 185., o.y + 83., pen);
            if icon(
                ui,
                r(186., 68., 26., 30.),
                "lock",
                "toolbar.lock_ratio",
                *locked,
            ) {
                *locked = !*locked;
            }
            p.vline(o.x + 222., o.y + 59. ..=o.y + 109., Stroke::new(1., EDGE));
            row(ui, r(241., 59., 111., 21.), |ui| {
                egui::ComboBox::from_id_salt("measurement")
                    .width(110.)
                    .selected_text(state.units.short())
                    .show_ui(ui, |ui| {
                        for u in [
                            Units::Millimeters,
                            Units::Centimeters,
                            Units::Meters,
                            Units::Inches,
                            Units::Points,
                            Units::Pixels,
                            Units::Feet,
                        ] {
                            ui.selectable_value(&mut state.units, u, u.short());
                        }
                    });
            });
            if icon(ui, r(241., 85., 32., 24.), "swap", "dialog.swap", false) {
                size = (size.1, size.0);
            }
            if icon(
                ui,
                r(280., 85., 32., 24.),
                "pick",
                "docker.eyedropper",
                state.pick,
            ) {
                state.pick = !state.pick;
            }
            if icon(ui, r(319., 85., 32., 24.), "undo", "window.restore", false) {
                state.reset(&mut size);
            }
            rule(118.);
            let u = state.units;
            let fmt = |mm| format!("{} {}", number(u.from_mm(mm), false), u.short());
            if circle && (size.0 - size.1).abs() < 1e-6 {
                text(ui, r(16., 119., 82., 23.), &tr("coords.circle"), 12., false);
                text(
                    ui,
                    r(100., 119., 85., 23.),
                    &format!("Ø {}", fmt(size.0)),
                    12.,
                    false,
                );
                text(
                    ui,
                    r(190., 119., 155., 23.),
                    &format!("R {}", fmt(size.0 / 2.)),
                    12.,
                    false,
                );
            } else {
                text(
                    ui,
                    r(15., 119., 330., 23.),
                    &format!("{} × {}", fmt(size.0), fmt(size.1)),
                    12.,
                    false,
                );
            }
            rule(142.);
            for y in 0..3 {
                for x in 0..3 {
                    let a = r(40. + 22. * x as f32, 150. + 18. * y as f32, 12., 12.);
                    let resp = ui.interact(a.expand(3.), id.with((x, y)), Sense::click());
                    if resp.clicked() {
                        state.origin = (x, y);
                    }
                    let active = state.origin == (x, y);
                    frame(
                        ui,
                        a,
                        if active { BLUE } else { C::from_gray(39) },
                        if active || resp.hovered() { BLUE } else { INK },
                    );
                }
            }
            p.vline(o.x + 135., o.y + 151. ..=o.y + 197., Stroke::new(1., EDGE));
            check(ui, r(168., 151., 185., 20.), "size.live", &mut state.live);
            check(
                ui,
                r(168., 173., 185., 20.),
                "dialog.object_size_live",
                &mut state.labels,
            );
            rule(206.);
            extra(ui, &mut state, &mut size, *locked, r(16., 207., 338., 25.));
            let y = 206. + ext;
            if hit(ui, r(12., y, 278., 30.), "advanced", false, false).clicked() {
                state.more = !more;
            }
            let c = o + vec2(22., y + 15.);
            let d = if more { vec2(0., 4.) } else { vec2(4., 0.) };
            p.add(egui::Shape::line(
                vec![
                    c - d * 0.5 + d.rot90(),
                    c + d * 0.5,
                    c - d * 0.5 - d.rot90(),
                ],
                pen,
            ));
            text(
                ui,
                r(36., y, 250., 30.),
                &tr("docker.picture_mosaic_advanced"),
                12.,
                false,
            );
            for fav in [true, false] {
                let key = if fav {
                    "font_manager.favorites"
                } else {
                    "pixel.section.history"
                };
                let a = r(if fav { 305. } else { 332. }, y + 2., 26., 26.);
                let button = hit(ui, a, key, false, false).on_hover_text(tr(key));
                let list = if fav {
                    &mut state.favorites
                } else {
                    &mut state.history
                };
                let active = fav && list.contains(&size);
                let st = Stroke::new(1.2, if active { BLUE } else { INK });
                let c = a.center();
                if fav {
                    p.add(egui::Shape::line(
                        (0..=10)
                            .map(|i| {
                                let t = i as f32 * std::f32::consts::PI / 5.;
                                c + vec2(t.sin(), -t.cos()) * if i % 2 == 0 { 7. } else { 3.5 }
                            })
                            .collect(),
                        st,
                    ));
                } else {
                    p.circle_stroke(c, 6., st);
                    p.add(egui::Shape::line(
                        vec![c - vec2(0., 4.), c, c + vec2(4., 0.)],
                        st,
                    ));
                }
                egui::Popup::menu(&button).show(|ui| {
                    ui.strong(tr(key));
                    if fav && ui.button(if active { "−" } else { "+" }).clicked() {
                        if active {
                            list.retain(|v| *v != size);
                        } else {
                            list.push(size);
                        }
                        ui.close();
                    }
                    for &pair in list.iter() {
                        if ui
                            .button(format!("{} × {}", fmt(pair.0), fmt(pair.1)))
                            .clicked()
                        {
                            size = pair;
                            ui.close();
                        }
                    }
                });
            }
            rule(y + 30.);
            if more {
                row(ui, r(15., y + 31., 338., 28.), |ui| {
                    ui.label(tr("size.step"));
                    ui.add(
                        egui::DragValue::new(&mut state.step)
                            .speed(0.01)
                            .range(0.001..=10000.)
                            .suffix(format!(" {}", u.short())),
                    );
                });
            }
            for (i, key) in ["docker.apply", "dialog.ok", "dialog.cancel"]
                .iter()
                .enumerate()
            {
                let a = r(12. + 118. * i as f32, height - 36., 110., 25.);
                if hit(ui, a, key, i == 1, true).clicked() {
                    match i {
                        0 => apply = true,
                        1 => ok = true,
                        _ => close = true,
                    }
                }
                text(ui, a, &tr(key), 12., true);
            }
        });
    if state.origin != before {
        end_object_size_preview(app);
    }
    if enter && !popup && !state.pick {
        ok = true;
    }
    if !close {
        if ok || apply {
            state.commit(app, size, *locked);
            size = state.base;
            close = ok && !state.pin;
        } else {
            let origin = app.object_origin;
            app.object_origin = state.origin;
            object_size_live(app, size.0, size.1, state.live && size != state.base);
            app.object_origin = origin;
        }
    }
    if (*w, *h) != size || before != state.origin || apply {
        ctx.request_repaint();
    }
    (*w, *h) = size;
    ctx.data_mut(|d| d.insert_temp(id, state));
    close
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::dialogs::{self, Dialog};
    fn setup() -> (App, Context) {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Ellipse {
                rect: tracedraw_core::geometry::Rect::new(0., 0., 5., 5.),
                arc: None,
            })
            .unwrap();
        app.select(vec![id]);
        app.units = Units::Millimeters;
        app.scale_locked = true;
        app.object_origin = (1, 1);
        app.view = crate::view::View::new(36., pos2(115., 310.));
        app.dialog = dialogs::object_size_dialog(&app).unwrap();
        let ctx = crate::theme::ui_context();
        draw(&mut app, &ctx, vec![]);
        (app, ctx)
    }
    fn draw(app: &mut App, ctx: &Context, events: Vec<egui::Event>) {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 440.))),
                events,
                ..Default::default()
            },
            |ui| dialogs::show(app, ui.ctx()),
        );
        out.textures_delta.clear();
    }
    fn key(k: egui::Key) -> egui::Event {
        egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }
    #[test]
    fn typing_changes_geometry_and_escape_restores() {
        let (mut app, ctx) = setup();
        draw(&mut app, &ctx, vec![egui::Event::Text("2,5+5".into())]);
        let b = app.selection_bounds().unwrap();
        assert!((b.width() - 7.5).abs() < 0.01, "{b:?}");
        assert!((b.center().x - 2.5).abs() < 0.01);
        draw(&mut app, &ctx, vec![key(egui::Key::Escape)]);
        assert!(matches!(app.dialog, Dialog::None));
        assert!((app.selection_bounds().unwrap().width() - 5.).abs() < 0.01);
        assert!(!app.engine.in_preview());
    }
    #[test]
    fn repeated_width_then_enter_preserves_center_and_ratio() {
        let (mut app, ctx) = setup();
        draw(&mut app, &ctx, vec![key(egui::Key::Escape)]);
        for x in [0., 100., 200.] {
            let id = app
                .new_shape(ShapeKind::Ellipse {
                    rect: tracedraw_core::geometry::Rect::new(x, 0., x + 90., 79.022),
                    arc: None,
                })
                .unwrap();
            app.select(vec![id]);
            app.dialog = dialogs::object_size_dialog(&app).unwrap();
            draw(&mut app, &ctx, vec![]);
            draw(&mut app, &ctx, vec![egui::Event::Text("5".into())]);
            draw(
                &mut app,
                &ctx,
                vec![egui::Event::Text("0".into()), key(egui::Key::Enter)],
            );
            assert!(matches!(app.dialog, Dialog::None));
            let b = app.selection_bounds().unwrap();
            assert!((b.width() - 50.).abs() < 0.001, "{b:?}");
            assert!((b.height() - 79.022 * 50. / 90.).abs() < 0.001);
            assert!((b.center().x - x - 45.).abs() < 0.001);
            assert!((b.center().y - 39.511).abs() < 0.001);
            assert!(!app.engine.in_preview());
        }
    }
    #[test]
    fn advanced_and_tabs_draw_without_committing() {
        let (mut app, ctx) = setup();
        let id = Id::new("smart object size");
        for tab in [1, 2, 0] {
            let mut panel = ctx.data(|d| d.get_temp::<Panel>(id)).unwrap();
            panel.tab = tab;
            panel.more = true;
            ctx.data_mut(|d| d.insert_temp(id, panel));
            draw(&mut app, &ctx, vec![]);
            assert!(!app.engine.in_preview());
        }
    }
    #[test]
    fn growing_copies_and_base_resize_share_undo() {
        let (mut app, ctx) = setup();
        let original = app.selection[0];
        let mut panel = ctx
            .data(|d| d.get_temp::<Panel>(Id::new("smart object size")))
            .unwrap();
        panel.copies = 2;
        panel.factor = 150.;
        panel.origin = (0, 2);
        object_size_live(&mut app, 10., 10., true);
        panel.commit(&mut app, (10., 10.), true);
        let copy = app.selection[0];
        assert_ne!(original, copy);
        let bounds = app.selection_bounds().unwrap();
        assert!((bounds.width() - 22.5).abs() < 0.01);
        assert!(bounds.x0.abs() < 0.01);
        app.undo();
        assert!(app.doc().shape(copy).is_err());
        assert!((app.doc().shape(original).unwrap().1.bounds().width() - 5.).abs() < 0.01);
    }
}
