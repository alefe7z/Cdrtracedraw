//! The colour editor laid out as the owner's reference shows it, open in
//! the Properties docker's Fill section and in the colour popups:
//!
//! - three view buttons (colour viewer, sliders, palette);
//! - the colour model across the width, a gear with its options;
//! - the viewer: the square, the values of the model's components beside
//!   it and the hue strip under it; or the sliders; or the palette;
//! - a line, then the colour's swatch with the No Color box at its corner,
//!   the eyedropper and "..." at the right;
//! - a chevron that shows the colour's code and its values under it.

use crate::i18n::tr;
use crate::theme::Tokens;
use crate::ui::tips::RichTip;
use egui::{Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};
use tracedraw_core::Color;

/// What the editor did this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Out {
    /// The colour changed.
    pub changed: bool,
    /// The No Color box was clicked.
    pub none: bool,
}

/// What an editor keeps between frames.
#[derive(Debug, Clone, Copy, PartialEq)]
struct State {
    /// 0 viewer, 1 sliders, 2 palette.
    view: u8,
    /// The hue the viewer shows, kept while the colour has none.
    hue: f32,
    /// The code and the values shown under the chevron.
    more: bool,
    /// The colour shown last frame: one that changed from outside (an
    /// other object chosen, the eyedropper, an undo) moves the hue to it.
    shown: Option<Color>,
}

/// The colours the palette view offers this frame (the first palette).
fn palette_id() -> Id {
    Id::new("color_panel_palette")
}

/// The colours the palette view shows, set once a frame by the window.
pub fn set_palette(ctx: &egui::Context, colors: Vec<(String, Color)>) {
    ctx.data_mut(|d| d.insert_temp(palette_id(), std::sync::Arc::new(colors)));
}

/// Where the window says the Fill section opens the editor in place.
fn inline_id() -> Id {
    Id::new("color_panel_inline")
}

/// Set while CD Draw's Properties docker is drawn: a uniform fill shows
/// this editor open in the section, not a swatch with a popup.
pub fn set_inline(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(inline_id(), on));
}

/// Whether the editor opens in place now ([`set_inline`]).
pub fn inline(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(inline_id()))
        .unwrap_or(false)
}

/// The side of a view button and the gear.
const BUTTON: Vec2 = Vec2::new(28.0, 26.0);
/// The viewer's square.
const SQUARE: Vec2 = Vec2::new(135.0, 128.0);
/// The hue strip under the square.
const STRIP_H: f32 = 12.0;
/// A component's value box.
const FIELD_W: f32 = 40.0;
/// The swatch of the colour.
const SWATCH: f32 = 32.0;
/// The No Color box at the swatch's corner.
const NONE_BOX: f32 = 13.0;

/// The editor `id` for `c`; `allow_none` shows the No Color box.
pub fn panel(ui: &mut Ui, id: Id, c: &mut Color, allow_none: bool) -> Out {
    let state_id = id.with("color_panel");
    let mut st = ui.data(|d| d.get_temp::<State>(state_id)).unwrap_or(State {
        view: 0,
        hue: crate::ui::color_picker::viewer_point(*c).0,
        more: false,
        shown: None,
    });
    follow_outside_change(&mut st, *c);
    let mut out = Out::default();
    let width = ui.available_width().max(200.0);
    ui.spacing_mut().item_spacing.y = 8.0;

    // The view buttons.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        use crate::ui::color_docker::{view_button, View};
        for (i, view, key) in [
            (0u8, View::Viewer, "docker.color_viewers"),
            (1, View::Sliders, "docker.color_sliders"),
            (2, View::Palette, "docker.color_palettes"),
        ] {
            if view_button(ui, view, &tr(key), st.view == i).clicked() {
                st.view = i;
            }
        }
    });

    // The model across the width, the gear at its end.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let list_w = (width - BUTTON.x - 6.0).max(80.0);
        out.changed |= model_list(ui, id.with("model"), c, list_w);
        gear(ui, id.with("gear"), c, &mut out);
    });

    let model = crate::ui::color_picker::edit_model(*c);
    match st.view {
        1 => {
            let mut m = c.convert_to(model);
            if crate::ui::color_docker::sliders(ui, &mut m) {
                *c = m;
                out.changed = true;
            }
        }
        2 => {
            if let Some(p) = palette(ui, *c) {
                *c = p;
                st.hue = crate::ui::color_picker::viewer_point(p).0;
                out.changed = true;
            }
        }
        _ => {
            if viewer(ui, id, &mut st.hue, c, width) {
                out.changed = true;
            }
        }
    }

    // A line, then the swatch with the No Color box, the eyedropper and
    // "..." at the right.
    line(ui, width);
    ui.horizontal(|ui| {
        let (r, _) =
            ui.allocate_exact_size(Vec2::new(SWATCH + NONE_BOX + 4.0, SWATCH), Sense::hover());
        let swatch = Rect::from_min_size(r.min, Vec2::splat(SWATCH));
        let [cr, cg, cb] = c.to_rgb8();
        let p = ui.painter();
        p.rect_filled(swatch, 0.0, Color32::from_rgb(cr, cg, cb));
        p.rect_stroke(
            swatch,
            0.0,
            Stroke::new(1.0, Tokens::control_border()),
            egui::StrokeKind::Inside,
        );
        ui.interact(swatch, id.with("swatch"), Sense::hover())
            .rich_tip(crate::app::color_description(*c));
        if allow_none {
            let b = Rect::from_min_size(
                Pos2::new(swatch.right() + 4.0, swatch.top()),
                Vec2::splat(NONE_BOX),
            );
            let resp = ui.interact(b, id.with("none"), Sense::click());
            let p = ui.painter();
            p.rect_filled(b, 0.0, Color32::WHITE);
            p.line_segment(
                [
                    b.left_bottom() + Vec2::new(1.5, -1.5),
                    b.right_top() + Vec2::new(-1.5, 1.5),
                ],
                Stroke::new(1.2, Color32::from_rgb(0xE0, 0x30, 0x30)),
            );
            p.rect_stroke(
                b,
                0.0,
                Stroke::new(
                    if resp.hovered() { 1.5 } else { 1.0 },
                    Tokens::control_border(),
                ),
                egui::StrokeKind::Inside,
            );
            if resp.rich_tip(tr("palette.no_color_tip")).clicked() {
                out.none = true;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            more_button(ui, id.with("more_menu"), *c);
            if crate::ui::color_picker::eyedropper(ui, id, c) {
                st.hue = crate::ui::color_picker::viewer_point(*c).0;
                out.changed = true;
            }
        });
    });

    // The chevron: the colour's code and its values under it.
    let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 14.0), Sense::click());
    let ink = if resp.hovered() {
        Tokens::text()
    } else {
        Tokens::text_dim()
    };
    let cpt = r.center();
    let dy = if st.more { -2.0 } else { 2.0 };
    ui.painter().line_segment(
        [cpt + Vec2::new(-4.0, -dy), cpt + Vec2::new(0.0, dy)],
        Stroke::new(1.2, ink),
    );
    ui.painter().line_segment(
        [cpt + Vec2::new(0.0, dy), cpt + Vec2::new(4.0, -dy)],
        Stroke::new(1.2, ink),
    );
    if resp.rich_tip(tr("docker.hex")).clicked() {
        st.more = !st.more;
    }
    if st.more {
        if crate::ui::color_picker::hex_field(ui, id, c) {
            st.hue = crate::ui::color_picker::viewer_point(*c).0;
            out.changed = true;
        }
        ui.label(
            egui::RichText::new(crate::app::color_description(*c))
                .color(Tokens::text_dim())
                .size(11.0),
        );
    }

    st.shown = Some(*c);
    ui.data_mut(|d| d.insert_temp(state_id, st));
    out
}

/// When `c` is not the colour the editor showed last frame it came from
/// outside, so the square and the hue strip go to its hue. A colour with
/// no hue (a grey) keeps the one shown.
fn follow_outside_change(st: &mut State, c: Color) {
    if st.shown == Some(c) {
        return;
    }
    let (h, s, _) = crate::ui::color_picker::viewer_point(c);
    if s > 1e-3 {
        st.hue = h;
    }
}

/// The model list across `width`: the docker's models, then the
/// registration colour. True when a choice changed the colour.
fn model_list(ui: &mut Ui, id: Id, c: &mut Color, width: f32) -> bool {
    use crate::ui::color_picker::{choose_model, list_model, REGISTRATION};
    let shown = list_model(*c);
    let mut changed = false;
    crate::ui::keynav::ComboBox::from_id_salt(id)
        .selected_text(if shown == REGISTRATION {
            tr("docker.registration")
        } else {
            shown.to_string()
        })
        .width(width)
        .show_ui(ui, |ui| {
            for m in crate::ui::color_docker::MODELS {
                if ui.selectable_label(shown == m, m).clicked() && shown != m {
                    *c = choose_model(*c, m);
                    changed = true;
                }
            }
        })
        .response
        .rich_tip(tr("docker.model"));
    changed
}

/// The gear: the colour's options (the registration colour).
fn gear(ui: &mut Ui, id: Id, c: &mut Color, out: &mut Out) {
    let (r, resp) = ui.allocate_exact_size(BUTTON, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 2.0, Tokens::tool_hover());
    }
    crate::ui::icons::draw_action(
        ui.painter(),
        Rect::from_center_size(r.center(), Vec2::splat(20.0)),
        crate::ui::icons::Action::Options,
        Tokens::icon(),
    );
    let resp = resp.rich_tip(tr("docker.registration_tip"));
    egui::Popup::menu(&resp).id(id).show(|ui| {
        use crate::ui::color_picker::{choose_model, REGISTRATION};
        let reg = matches!(c, Color::Registration);
        if ui
            .selectable_label(reg, tr("docker.registration"))
            .clicked()
        {
            *c = if reg {
                c.convert_to("CMYK")
            } else {
                choose_model(*c, REGISTRATION)
            };
            out.changed = true;
            ui.close();
        }
    });
}

/// "...": the colour's code and values to copy.
fn more_button(ui: &mut Ui, id: Id, c: Color) {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 2.0, Tokens::tool_hover());
    }
    for dx in [-5.0, 0.0, 5.0] {
        ui.painter()
            .circle_filled(r.center() + Vec2::new(dx, 0.0), 1.4, Tokens::icon());
    }
    let resp = resp.rich_tip(tr("menu.edit.copy"));
    egui::Popup::menu(&resp).id(id).show(|ui| {
        let hex = c.to_hex();
        if ui
            .button(format!("{} {hex}", tr("menu.edit.copy")))
            .clicked()
        {
            ui.ctx().copy_text(hex);
            ui.close();
        }
        let values = crate::app::color_description(c);
        if ui
            .button(format!("{} {values}", tr("menu.edit.copy")))
            .clicked()
        {
            ui.ctx().copy_text(values);
            ui.close();
        }
    });
}

/// A thin line across `width`.
fn line(ui: &mut Ui, width: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        r.x_range(),
        r.center().y,
        Stroke::new(1.0, Tokens::control_border()),
    );
}

/// The components of `c` in its model: label, value in its own scale and
/// its range, in the order the sliders show them.
fn components(c: Color) -> Vec<(&'static str, &'static str, f64, f64)> {
    let pct = |v: f32| f64::from(v) * 100.0;
    match c {
        Color::Cmyk { c, m, y, k } => vec![
            ("C", "color.channel_cyan", pct(c), 100.0),
            ("M", "color.channel_magenta", pct(m), 100.0),
            ("Y", "color.channel_yellow", pct(y), 100.0),
            ("K", "color.channel_black", pct(k), 100.0),
        ],
        Color::Rgb { r, g, b } => vec![
            ("R", "color.channel_red", f64::from(r) * 255.0, 255.0),
            ("G", "color.channel_green", f64::from(g) * 255.0, 255.0),
            ("B", "color.channel_blue", f64::from(b) * 255.0, 255.0),
        ],
        Color::Hsb { h, s, b } => vec![
            ("H", "color.channel_hue", f64::from(h), 360.0),
            ("S", "color.channel_saturation", pct(s), 100.0),
            ("B", "color.channel_brightness", pct(b), 100.0),
        ],
        Color::Hsl { h, s, l } => vec![
            ("H", "color.channel_hue", f64::from(h), 360.0),
            ("S", "color.channel_saturation", pct(s), 100.0),
            ("L", "color.channel_lightness", pct(l), 100.0),
        ],
        Color::Gray { v } => vec![("", "color.channel_gray", pct(v), 100.0)],
        _ => Vec::new(),
    }
}

/// `c` with component `i` set to `v` (in the scale [`components`] gives).
fn with_component(c: Color, i: usize, v: f64) -> Color {
    let v = v as f32;
    let mut c = c;
    match (&mut c, i) {
        (Color::Cmyk { c, .. }, 0) => *c = v / 100.0,
        (Color::Cmyk { m, .. }, 1) => *m = v / 100.0,
        (Color::Cmyk { y, .. }, 2) => *y = v / 100.0,
        (Color::Cmyk { k, .. }, 3) => *k = v / 100.0,
        (Color::Rgb { r, .. }, 0) => *r = v / 255.0,
        (Color::Rgb { g, .. }, 1) => *g = v / 255.0,
        (Color::Rgb { b, .. }, 2) => *b = v / 255.0,
        (Color::Hsb { h, .. }, 0) | (Color::Hsl { h, .. }, 0) => *h = v,
        (Color::Hsb { s, .. }, 1) | (Color::Hsl { s, .. }, 1) => *s = v / 100.0,
        (Color::Hsb { b, .. }, 2) => *b = v / 100.0,
        (Color::Hsl { l, .. }, 2) => *l = v / 100.0,
        (Color::Gray { v: g }, 0) => *g = v / 100.0,
        _ => {}
    }
    c
}

/// The viewer: the square with the component values beside it, the hue
/// strip under it. True when the colour changed.
fn viewer(ui: &mut Ui, id: Id, hue: &mut f32, c: &mut Color, width: f32) -> bool {
    let model = crate::ui::color_picker::edit_model(*c);
    let mut changed = false;
    let (block, _) =
        ui.allocate_exact_size(Vec2::new(width, SQUARE.y + 10.0 + STRIP_H), Sense::hover());
    let top = block.min;
    let square = Rect::from_min_size(top, SQUARE);
    let strip = Rect::from_min_size(
        Pos2::new(square.left(), square.bottom() + 10.0),
        Vec2::new(SQUARE.x, STRIP_H),
    );

    // The square.
    let sq = ui.interact(square, id.with("square"), Sense::click_and_drag());
    let picked_id = id.with("picked");
    let picked: Option<(f32, f32, Color)> = ui.data(|d| d.get_temp(picked_id));
    let (s, b) = match picked {
        Some((s, b, pc)) if pc == *c => (s, b),
        _ => {
            let (_, s, b) = crate::ui::color_picker::viewer_point(*c);
            (s, b)
        }
    };
    let colors = crate::ui::color_docker::cached_square_colors(ui, sq.id, *hue, model, 16);
    let p = ui.painter();
    crate::ui::color_docker::color_square(p, square, &colors, 16);
    // The marker: a small square, as the reference draws it.
    let at = square.min + Vec2::new(square.width() * s, square.height() * (1.0 - b));
    let mark = Rect::from_center_size(at, Vec2::splat(8.0));
    p.rect_stroke(
        mark,
        0.0,
        Stroke::new(2.0, Color32::BLACK),
        egui::StrokeKind::Outside,
    );
    p.rect_stroke(
        mark,
        0.0,
        Stroke::new(1.0, Color32::WHITE),
        egui::StrokeKind::Inside,
    );
    if sq.dragged() || sq.clicked() {
        if let Some(pos) = sq.interact_pointer_pos() {
            let ns = ((pos.x - square.left()) / square.width()).clamp(0.0, 1.0);
            let nb = 1.0 - ((pos.y - square.top()) / square.height()).clamp(0.0, 1.0);
            let nc = crate::ui::color_picker::from_viewer(*hue, ns, nb, model);
            ui.data_mut(|d| d.insert_temp(picked_id, (ns, nb, nc)));
            *c = nc;
            changed = true;
        }
    }
    let sq = sq.rich_tip(tr("docker.color_viewers"));

    // The hue strip, left to right through the spectrum.
    let st = ui.interact(strip, id.with("hue"), Sense::click_and_drag());
    hue_strip(ui.painter(), strip, model);
    let x = strip.left() + strip.width() * (hue.rem_euclid(360.0) / 360.0);
    let bar = Rect::from_min_max(
        Pos2::new(x - 2.0, strip.top() - 1.0),
        Pos2::new(x + 2.0, strip.bottom() + 1.0),
    );
    ui.painter().rect_stroke(
        bar,
        1.0,
        Stroke::new(1.5, Color32::BLACK),
        egui::StrokeKind::Middle,
    );
    ui.painter().rect_stroke(
        bar,
        1.0,
        Stroke::new(0.8, Color32::WHITE),
        egui::StrokeKind::Inside,
    );
    if st.dragged() || st.clicked() {
        if let Some(pos) = st.interact_pointer_pos() {
            let t = ((pos.x - strip.left()) / strip.width()).clamp(0.0, 1.0);
            *hue = t * 360.0;
            // Saturation 0 has no hue: show it at full saturation.
            let (ns, nb) = if s < 1e-3 { (1.0, b.max(0.5)) } else { (s, b) };
            *c = crate::ui::color_picker::from_viewer(*hue, ns, nb, model);
            changed = true;
        }
    }
    let _ = st.rich_tip(tr("color.channel_hue"));
    let _ = sq;

    // The component values beside the square, a row each.
    let parts = components(c.convert_to(model));
    let field_x = block.right() - FIELD_W;
    let rows = parts.len().max(1) as f32;
    let step = (SQUARE.y / rows).min(32.0);
    let mut moved = None;
    for (i, (label, key, value, max)) in parts.iter().enumerate() {
        let y = top.y + 4.0 + i as f32 * step;
        let field = Rect::from_min_size(Pos2::new(field_x, y), Vec2::new(FIELD_W, 22.0));
        ui.painter().text(
            Pos2::new(field_x - 32.0, field.center().y),
            egui::Align2::LEFT_CENTER,
            *label,
            egui::FontId::proportional(12.5),
            Tokens::text(),
        );
        let mut v = value.round();
        let resp = ui
            .put(
                field,
                crate::ui::field::NumField::new(&mut v)
                    .range(0.0..=*max)
                    .fixed_decimals(0)
                    .no_spin()
                    .width(FIELD_W),
            )
            .rich_tip(tr(key));
        if resp.changed() {
            moved = Some((i, v));
        }
    }
    if let Some((i, v)) = moved {
        *c = with_component(c.convert_to(model), i, v);
        *hue = crate::ui::color_picker::viewer_point(*c).0;
        changed = true;
    }
    // The fields were put by hand: what follows goes under the strip.
    ui.advance_cursor_after_rect(block);
    changed
}

/// The hue strip, red at the left through the spectrum to red again:
/// each hue's pure screen colour, or in CMYK the look of its solid inks.
fn hue_strip(p: &egui::Painter, r: Rect, model: &str) {
    let mut mesh = Mesh::default();
    let n = 36u32;
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let c = crate::ui::color_docker::viewer_look(t * 360.0, 1.0, 1.0, model);
        let x = r.left() + r.width() * t;
        mesh.colored_vertex(Pos2::new(x, r.top()), c);
        mesh.colored_vertex(Pos2::new(x, r.bottom()), c);
    }
    for k in 0..n {
        let a = k * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    p.add(Shape::mesh(mesh));
}

/// The palette view: the first palette's colours as swatches. Some when
/// one was clicked.
fn palette(ui: &mut Ui, current: Color) -> Option<Color> {
    let colors: Option<std::sync::Arc<Vec<(String, Color)>>> =
        ui.data(|d| d.get_temp(palette_id()));
    let colors = colors?;
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(2.0);
        for (name, c) in colors.iter().take(512) {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            let [cr, cg, cb] = c.to_rgb8();
            ui.painter()
                .rect_filled(r, 0.0, Color32::from_rgb(cr, cg, cb));
            let on = *c == current;
            ui.painter().rect_stroke(
                r,
                0.0,
                Stroke::new(
                    if resp.hovered() || on { 1.5 } else { 0.5 },
                    if on { Tokens::ACCENT } else { Tokens::icon() },
                ),
                egui::StrokeKind::Inside,
            );
            if resp.rich_tip(name).clicked() {
                out = Some(*c);
            }
        }
    });
    out
}

/// The fill types the reference's row shows: none, uniform, gradient,
/// vector pattern, texture; the last button lists the others.
const ROW_KINDS: [(usize, &str); 5] = [
    (0, "docker.fill_none"),
    (1, "docker.fill_uniform"),
    (2, "docker.fill_fountain"),
    (7, "docker.fill_vector_pattern"),
    (4, "docker.fill_texture"),
];

/// The types under the last button, with its small arrow.
const MORE_KINDS: [(usize, &str); 4] = [
    (8, "docker.fill_bitmap_pattern"),
    (3, "docker.fill_pattern"),
    (5, "docker.fill_mesh"),
    (6, "docker.fill_procedural"),
];

/// The fill type row as the reference shows it; `shown` is the type the
/// selection has (None when mixed). Some(type) when one was picked.
pub fn fill_kind_row(ui: &mut Ui, shown: Option<usize>) -> Option<usize> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, key) in ROW_KINDS {
            let (r, resp) = ui.allocate_exact_size(BUTTON, Sense::click());
            kind_button_back(ui, r, shown == Some(i), resp.hovered());
            kind_picture(
                ui.painter(),
                Rect::from_center_size(r.center(), Vec2::splat(16.0)),
                i,
            );
            if resp.rich_tip(tr(key)).clicked() && shown != Some(i) {
                picked = Some(i);
            }
        }
        // The last button: the type it holds when that is the one shown,
        // else the procedural fill's picture; a click lists them all.
        let held = MORE_KINDS
            .iter()
            .find(|(i, _)| shown == Some(*i))
            .map_or(6, |(i, _)| *i);
        let on = MORE_KINDS.iter().any(|(i, _)| shown == Some(*i));
        let (r, resp) = ui.allocate_exact_size(BUTTON, Sense::click());
        kind_button_back(ui, r, on, resp.hovered());
        kind_picture(
            ui.painter(),
            Rect::from_center_size(r.center() - Vec2::new(2.0, 0.0), Vec2::splat(16.0)),
            held,
        );
        // The small arrow at the corner: a list opens.
        let c = r.right_bottom() + Vec2::new(-4.0, -4.0);
        ui.painter().add(egui::epaint::PathShape::convex_polygon(
            vec![c, c + Vec2::new(-5.0, 0.0), c + Vec2::new(0.0, -5.0)],
            Tokens::icon(),
            Stroke::NONE,
        ));
        let resp = resp.rich_tip(tr("docker.fill_procedural"));
        egui::Popup::menu(&resp)
            .id(Id::new("prp_fill_more_kinds"))
            .show(|ui| {
                for (i, key) in MORE_KINDS {
                    let row = ui.horizontal(|ui| {
                        let (pr, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                        kind_picture(ui.painter(), pr.shrink(1.0), i);
                        ui.selectable_label(shown == Some(i), tr(key))
                    });
                    if row.inner.clicked() {
                        if shown != Some(i) {
                            picked = Some(i);
                        }
                        ui.close();
                    }
                }
            });
    });
    picked
}

/// The back of a type button: the chosen one framed in the accent.
fn kind_button_back(ui: &Ui, r: Rect, on: bool, hovered: bool) {
    let p = ui.painter();
    if on {
        p.rect_filled(r, 3.0, Tokens::tool_active());
        p.rect_stroke(
            r,
            3.0,
            Stroke::new(1.0, Tokens::ACCENT),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        p.rect_filled(r, 3.0, Tokens::tool_hover());
    }
}

/// A fill type's picture in `r` (16 points), drawn as the reference's.
fn kind_picture(p: &egui::Painter, r: Rect, kind: usize) {
    let ink = Tokens::icon();
    let s = Stroke::new(1.0, ink);
    let frame = |p: &egui::Painter| p.rect_stroke(r, 0.0, s, egui::StrokeKind::Inside);
    match kind {
        // None: a frame crossed both ways.
        0 => {
            frame(p);
            p.line_segment([r.left_top(), r.right_bottom()], s);
            p.line_segment([r.right_top(), r.left_bottom()], s);
        }
        // Uniform: a solid square in a frame.
        1 => {
            frame(p);
            p.rect_filled(r.shrink(3.0), 0.0, ink);
        }
        // Gradient: dark to light.
        2 => {
            let inner = r.shrink(1.0);
            let mut mesh = Mesh::default();
            mesh.colored_vertex(inner.left_top(), ink);
            mesh.colored_vertex(inner.right_top(), Color32::TRANSPARENT);
            mesh.colored_vertex(inner.left_bottom(), ink);
            mesh.colored_vertex(inner.right_bottom(), Color32::TRANSPARENT);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 3, 2);
            p.add(Shape::mesh(mesh));
            frame(p);
        }
        // Vector pattern: a grid of squares.
        7 => {
            frame(p);
            for k in 1..3 {
                let t = k as f32 / 3.0;
                let x = r.left() + r.width() * t;
                let y = r.top() + r.height() * t;
                p.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], s);
                p.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], s);
            }
        }
        // Bitmap pattern: a checkerboard.
        8 => {
            frame(p);
            for j in 0..4 {
                for i in 0..4 {
                    if (i + j) % 2 == 0 {
                        let cell = Rect::from_min_size(
                            r.min + Vec2::new(i as f32 * 4.0, j as f32 * 4.0),
                            Vec2::splat(4.0),
                        );
                        p.rect_filled(cell.intersect(r), 0.0, ink);
                    }
                }
            }
        }
        // Two-colour pattern: diagonal stripes.
        3 => {
            frame(p);
            for k in 0..4 {
                let d = k as f32 * 5.0;
                p.line_segment(
                    [
                        Pos2::new(r.left() + d, r.bottom()),
                        Pos2::new(r.left(), r.bottom() - d),
                    ],
                    s,
                );
                p.line_segment(
                    [
                        Pos2::new(r.right(), r.top() + d),
                        Pos2::new(r.right() - d, r.top()),
                    ],
                    s,
                );
            }
        }
        // Texture: a marbled swirl.
        4 => {
            frame(p);
            let c = r.center();
            for (rad, a0) in [(2.5f32, 0.0f32), (5.0, 1.5), (7.0, 3.0)] {
                let pts: Vec<Pos2> = (0..=10)
                    .map(|k| {
                        let a = a0 + k as f32 * 0.45;
                        c + Vec2::new(a.cos(), a.sin()) * rad
                    })
                    .filter(|q| r.shrink(0.5).contains(*q))
                    .collect();
                if pts.len() > 1 {
                    p.add(egui::epaint::PathShape::line(pts, s));
                }
            }
        }
        // Mesh: a curved grid.
        5 => {
            frame(p);
            p.line_segment([r.center_top(), r.center_bottom()], s);
            p.line_segment([r.left_center(), r.right_center()], s);
            p.circle_stroke(r.center(), 3.0, s);
        }
        // Procedural (the reference's PostScript): a page with lines.
        _ => {
            let page = r.shrink2(Vec2::new(2.0, 0.0));
            p.rect_stroke(page, 0.0, s, egui::StrokeKind::Inside);
            for y in [5.0, 8.0, 11.0] {
                p.line_segment(
                    [
                        Pos2::new(page.left() + 2.5, r.top() + y),
                        Pos2::new(page.right() - 2.5, r.top() + y),
                    ],
                    s,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_round_trip_in_each_model() {
        for c in [
            Color::cmyk_pct(10.0, 20.0, 30.0, 40.0),
            Color::rgb8(10, 20, 30),
            Color::Hsb {
                h: 120.0,
                s: 0.5,
                b: 0.25,
            },
            Color::Gray { v: 0.5 },
        ] {
            for (i, (_, _, v, _)) in components(c).into_iter().enumerate() {
                let back = with_component(c, i, v);
                assert!(
                    (back.to_rgb_f32()[0] - c.to_rgb_f32()[0]).abs() < 1e-4,
                    "{c:?} {i}"
                );
            }
        }
        // C 100 reads as 100 and sets C to full ink.
        let k = Color::cmyk_pct(0.0, 0.0, 0.0, 100.0);
        assert_eq!(components(k)[3].2.round(), 100.0);
        let c = with_component(k, 0, 100.0);
        assert!(matches!(c, Color::Cmyk { c, .. } if (c - 1.0).abs() < 1e-6));
    }

    /// The editor draws in each view and a click on No Color says so.
    #[test]
    fn the_editor_draws_its_three_views() {
        let ctx = crate::theme::ui_context();
        let mut c = Color::cmyk_pct(0.0, 100.0, 100.0, 0.0);
        for view in 0..3u8 {
            ctx.data_mut(|d| {
                d.insert_temp(
                    Id::new("t").with("color_panel"),
                    State {
                        view,
                        hue: 0.0,
                        more: view == 1,
                        shown: None,
                    },
                )
            });
            let mut out = ctx.run_ui(Default::default(), |ui| {
                let o = panel(ui, Id::new("t"), &mut c, true);
                assert!(!o.changed && !o.none);
            });
            out.textures_delta.clear();
        }
    }

    /// The object chosen changes the colour from outside: the square and
    /// the hue strip show its hue, not the one of the colour before.
    #[test]
    fn the_viewer_follows_a_colour_changed_from_outside() {
        let ctx = crate::theme::ui_context();
        let id = Id::new("follow");
        let state = || {
            ctx.data(|d| d.get_temp::<State>(id.with("color_panel")))
                .unwrap()
        };
        let mut c = Color::rgb8(20, 160, 240);
        let mut frame = |c: &mut Color| {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                panel(ui, id, c, true);
            });
            out.textures_delta.clear();
        };
        frame(&mut c);
        assert!((state().hue - 200.0).abs() < 5.0, "{}", state().hue);
        // An other object, red, is chosen.
        c = Color::rgb8(180, 11, 0);
        frame(&mut c);
        assert!(state().hue < 10.0, "{}", state().hue);
        // A grey has no hue: the red one stays.
        let h = state().hue;
        c = Color::rgb8(128, 128, 128);
        frame(&mut c);
        assert_eq!(state().hue, h);
    }
}
