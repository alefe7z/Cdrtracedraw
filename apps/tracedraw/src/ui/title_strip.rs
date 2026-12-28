//! The window's title bar drawn by the program, with the search field in
//! it (owner, 2026-12-26): the icon and the drawing's name at the left,
//! a rounded search field and Minimize, Maximize and Close at the right.
//! The system's own title bar has no room for a field, so it is turned
//! off while this one shows. Moving, snapping and resizing go to the
//! system, as with its own bar. On at first on Windows and Linux; Window > Toolbars
//! > Search in the Title Bar turns it on or off. See
//! `docs/behavior/command-search.md`.

use crate::app::App;
use crate::theme::{Theme, Tokens};
use crate::ui::tips::RichTip as _;
use egui::{Align2, Color32, FontId, Id, Order, Rect, Sense, Stroke, Ui, Vec2, ViewportCommand};

/// The strip's height, that of the system's title bar at 100%.
pub const HEIGHT: f32 = 32.0;
const FIELD_W: f32 = 260.0;
const FIELD_H: f32 = 18.0;
/// Between the field and the Minimize button.
const FIELD_GAP: f32 = 24.0;
/// How far inside the window's edge a drag resizes it.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;
/// The menu row that shows or hides it.
pub const MENU_KEY: &str = "menu.window.title_search";
/// The part that moves the window (its id, temporary data).
const MOVER: &str = "title_strip_mover";
/// Where the field is (temporary data).
pub const FIELD_RECT: &str = "title_search_field";

/// Whether the program draws the title bar.
pub fn on(app: &App) -> bool {
    app.settings.title_search
}

fn fullscreen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen).unwrap_or(false)
}

/// Turns the system's title bar off while this one shows, and back on.
pub fn sync(ctx: &egui::Context, on: bool) {
    let id = Id::new("title_strip_on");
    let was = ctx.data(|d| d.get_temp::<bool>(id));
    if was.unwrap_or(false) != on {
        ctx.send_viewport_cmd(ViewportCommand::Decorations(!on));
    }
    if was != Some(on) {
        ctx.data_mut(|d| d.insert_temp(id, on));
    }
}

fn fill() -> Color32 {
    match crate::theme::theme() {
        Theme::HighContrast => Tokens::menu_bar(),
        t if t.is_dark() => Color32::from_rgb(32, 32, 32),
        _ => Color32::from_rgb(243, 243, 243),
    }
}

/// The strip at the top of the window, with `title` as its text.
pub fn show(app: &mut App, ui: &mut Ui, title: &str) {
    let ctx = ui.ctx().clone();
    sync(&ctx, on(app));
    ctx.data_mut(|d| d.remove::<Rect>(Id::new(FIELD_RECT)));
    if !on(app) || fullscreen(&ctx) {
        return;
    }
    let rect = egui::Panel::top("title_strip")
        .frame(egui::Frame::new().fill(fill()))
        .exact_size(HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| ui.max_rect())
        .inner;
    // A dialog blocks what is under it; the title bar stays usable, as
    // the system's does. The search's own list is not a dialog.
    let blocked = ctx.memory(|m| m.top_modal_layer()).is_some() && !app.command_search.open;
    if blocked {
        egui::Area::new(Id::new("title_strip_over"))
            .order(Order::Tooltip)
            .fixed_pos(rect.min)
            .constrain(false)
            .show(&ctx, |ui| {
                ui.painter().rect_filled(rect, 0.0, fill());
                contents(app, ui, rect, title, false);
            });
    } else {
        // A child of its own, which takes no room under the strip.
        let inner = egui::UiBuilder::new().id_salt("title_strip_in").max_rect(rect);
        contents(app, &mut ui.new_child(inner), rect, title, true);
    }
    edges(&ctx);
}

fn contents(app: &mut App, ui: &mut Ui, rect: Rect, title: &str, search: bool) {
    let focused = ui.input(|i| i.viewport().focused).unwrap_or(true);
    let ink = if focused { Tokens::text() } else { Tokens::text_dim() };
    let split = rect.right() - crate::window_buttons::WIDTH;
    // The whole strip but the buttons moves the window; the field, added
    // after, takes its own clicks.
    let drag = Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom()));
    let area = crate::window_buttons::title_area(ui, drag);
    let field = Rect::from_center_size(
        egui::pos2(split - FIELD_GAP - FIELD_W / 2.0, rect.center().y),
        Vec2::new(FIELD_W, FIELD_H),
    );
    // A narrow window keeps the name's start and the buttons.
    let room = field.left() > rect.left() + 120.0;
    let icon = Rect::from_center_size(
        egui::pos2(rect.left() + 18.0, rect.center().y),
        Vec2::splat(16.0),
    );
    if let Some(t) = icon_texture(ui.ctx()) {
        egui::Image::new((t.id(), icon.size())).paint_at(ui, icon);
    }
    let left = icon.right() + 8.0;
    let end = if room { field.left() - 12.0 } else { split - 8.0 };
    let mut job = egui::text::LayoutJob::simple_singleline(
        title.to_string(),
        FontId::proportional(12.0),
        ink,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width((end - left).max(0.0));
    let galley = ui.painter().layout_job(job);
    let at = Align2::LEFT_CENTER.anchor_size(egui::pos2(left, rect.center().y), galley.size());
    ui.painter().galley(at.min, galley, ink);
    if room {
        search_field(app, ui, field, search);
    }
    if let Some(area) = area {
        ui.ctx().data_mut(|d| d.insert_temp(Id::new(MOVER), area.id));
        area.context_menu(|ui| strip_menu(app, ui));
    }
    let buttons = Rect::from_min_max(egui::pos2(split, rect.top()), rect.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(buttons), |ui| {
        crate::window_buttons::show(app, ui)
    });
}

/// The rounded field: a click opens the search in it.
fn search_field(app: &mut App, ui: &mut Ui, rect: Rect, search: bool) {
    let resp = ui.interact(rect.expand2(Vec2::new(0.0, 3.0)), Id::new("title_search"), Sense::click());
    paint_field(ui, rect, resp.hovered() && search);
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(FIELD_RECT), rect));
    if !search {
        return;
    }
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::Text)
        .rich_tip(crate::ui::tips::pair(super::command_search::MENU_ALL, "search.field_tip"));
    if resp.clicked() {
        app.command_search.open_at(FIELD_RECT);
    }
    resp.context_menu(|ui| strip_menu(app, ui));
}

/// The field's outline and magnifier.
pub fn paint_field(ui: &Ui, rect: Rect, lit: bool) {
    let p = ui.painter();
    let line = match crate::theme::theme() {
        Theme::HighContrast => Tokens::text(),
        t if t.is_dark() => Color32::from_gray(if lit { 200 } else { 145 }),
        _ => Color32::from_gray(if lit { 60 } else { 120 }),
    };
    p.rect(
        rect,
        rect.height() / 2.0,
        fill(),
        Stroke::new(1.0, line),
        egui::StrokeKind::Inside,
    );
    let ink = Tokens::text();
    let c = egui::pos2(rect.left() + 11.0, rect.center().y - 0.5);
    p.circle_stroke(c, 3.6, Stroke::new(1.2, ink));
    p.line_segment(
        [c + Vec2::splat(2.6), c + Vec2::splat(5.4)],
        Stroke::new(1.2, ink),
    );
}

/// Where the text of the field `rect` starts and ends.
pub fn text_rect(rect: Rect) -> Rect {
    Rect::from_min_max(
        egui::pos2(rect.left() + 20.0, rect.top()),
        egui::pos2(rect.right() - 10.0, rect.bottom()),
    )
}

/// A right click on the strip.
fn strip_menu(app: &mut App, ui: &mut Ui) {
    use crate::ui::menus::{check, item, sep};
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    let size = if maximized { "window.restore" } else { "window.maximize" };
    if item(ui, size, "", true) {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
    if item(ui, "window.minimize", "", true) {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    sep(ui);
    let shown = on(app);
    if check(ui, MENU_KEY, "", shown) {
        app.settings.title_search = !shown;
        app.settings.save();
    }
    sep(ui);
    if item(ui, "window.close", "", true) {
        app.request_exit();
    }
}

fn icon_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = Id::new("title_strip_icon");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let icon = crate::splash::window_icon();
    if icon.width == 0 {
        return None;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    let options = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let t = ctx.load_texture("title_strip_icon", image, options);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// The resize a press at `p` in the window `w` starts.
fn edge_at(w: Rect, p: egui::Pos2) -> Option<egui::ResizeDirection> {
    use egui::ResizeDirection as R;
    if !w.contains(p) {
        return None;
    }
    let near = |d: f32| d < EDGE;
    let (l, r) = (p.x - w.left(), w.right() - p.x);
    let (t, b) = (p.y - w.top(), w.bottom() - p.y);
    if !(near(l) || near(r) || near(t) || near(b)) {
        return None;
    }
    // Near a corner either edge resizes both ways.
    Some(match (l < CORNER, r < CORNER, t < CORNER, b < CORNER) {
        (true, _, true, _) => R::NorthWest,
        (_, true, true, _) => R::NorthEast,
        (true, _, _, true) => R::SouthWest,
        (_, true, _, true) => R::SouthEast,
        _ if near(l) => R::West,
        _ if near(r) => R::East,
        _ if near(t) => R::North,
        _ => R::South,
    })
}

/// The window's edges, which the system no longer draws: pointed at they
/// show the resize cursor, and a press hands the resize to the system.
fn edges(ctx: &egui::Context) {
    use egui::ResizeDirection as R;
    if ctx.input(|i| i.viewport().maximized).unwrap_or(false) {
        return;
    }
    let w = ctx.viewport_rect();
    // A drag begun inside (an object, a panel) is not taken at the edge.
    // One handed to the system still counts as going on, for X11 keeps
    // the button's release to itself: those are the strip's own.
    let edge = |n: usize| Id::new(("title_strip_edge", n)).with("press");
    let mover = ctx.data(|d| d.get_temp::<Id>(Id::new(MOVER)));
    let ours = |id: Id| Some(id) == mover || (0..4).any(|n| id == edge(n));
    if ctx.dragged_id().is_some_and(|id| !ours(id)) {
        return;
    }
    let Some(dir) = ctx
        .input(|i| i.pointer.latest_pos())
        .and_then(|p| edge_at(w, p))
    else {
        return;
    };
    let cursor = match dir {
        R::North | R::South => egui::CursorIcon::ResizeVertical,
        R::East | R::West => egui::CursorIcon::ResizeHorizontal,
        R::NorthWest | R::SouthEast => egui::CursorIcon::ResizeNwSe,
        R::NorthEast | R::SouthWest => egui::CursorIcon::ResizeNeSw,
    };
    // Four thin strips over everything, so that the press reaches nothing
    // under them.
    let strips = [
        Rect::from_min_max(w.min, egui::pos2(w.right(), w.top() + EDGE)),
        Rect::from_min_max(egui::pos2(w.left(), w.bottom() - EDGE), w.max),
        Rect::from_min_max(w.min, egui::pos2(w.left() + EDGE, w.bottom())),
        Rect::from_min_max(egui::pos2(w.right() - EDGE, w.top()), w.max),
    ];
    for (n, r) in strips.into_iter().enumerate() {
        egui::Area::new(Id::new(("title_strip_edge", n)))
            .order(Order::Debug)
            .fixed_pos(r.min)
            .constrain(false)
            .show(ctx, |ui| {
                ui.allocate_rect(r, Sense::hover());
                let resp = ui.interact(r, edge(n), Sense::drag()).on_hover_cursor(cursor);
                if resp.drag_started()
                    || (resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()))
                {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) -> Vec<ViewportCommand> {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1400.0, 800.0))),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| crate::ui::root(app, ui));
        out.textures_delta.clear();
        out.viewport_output.values().flat_map(|v| v.commands.clone()).collect()
    }

    fn press(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// The strip takes the system's title bar away and gives it back; a
    /// click on the field opens the search there, and what is typed goes
    /// in it.
    #[test]
    fn the_field_in_the_title_bar_opens_the_search_in_it() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        app.settings.title_search = true;
        let mut sent = frame(&ctx, &mut app, vec![]);
        sent.extend(frame(&ctx, &mut app, vec![]));
        let off = sent.iter().filter(|c| **c == ViewportCommand::Decorations(false));
        assert_eq!(off.count(), 1);
        let field = ctx.data(|d| d.get_temp::<Rect>(Id::new(FIELD_RECT))).unwrap();
        assert!(field.bottom() < HEIGHT && field.right() < 1400.0 - crate::window_buttons::WIDTH);
        let at = field.center();
        frame(&ctx, &mut app, vec![egui::Event::PointerMoved(at)]);
        frame(&ctx, &mut app, vec![press(at, true)]);
        frame(&ctx, &mut app, vec![press(at, false)]);
        assert!(app.command_search.open);
        frame(&ctx, &mut app, vec![]);
        frame(&ctx, &mut app, vec![egui::Event::Text("zoom".into())]);
        assert_eq!(app.command_search.query, "zoom");
        app.command_search.close();
        app.settings.title_search = false;
        assert!(frame(&ctx, &mut app, vec![]).contains(&ViewportCommand::Decorations(true)));
    }

    #[test]
    fn the_strip_moves_the_window_and_its_edges_resize_it() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        app.settings.title_search = true;
        for _ in 0..3 {
            frame(&ctx, &mut app, vec![]);
        }
        let at = egui::pos2(600.0, 16.0);
        frame(&ctx, &mut app, vec![egui::Event::PointerMoved(at)]);
        let mut sent = frame(&ctx, &mut app, vec![press(at, true)]);
        for dx in [4.0, 12.0, 24.0] {
            let to = at + Vec2::new(dx, 0.0);
            sent.extend(frame(&ctx, &mut app, vec![egui::Event::PointerMoved(to)]));
        }
        frame(&ctx, &mut app, vec![press(at, false)]);
        assert!(sent.contains(&ViewportCommand::StartDrag), "{sent:?}");
        let at = egui::pos2(1398.0, 400.0);
        frame(&ctx, &mut app, vec![egui::Event::PointerMoved(at)]);
        frame(&ctx, &mut app, vec![]);
        let sent = frame(&ctx, &mut app, vec![press(at, true)]);
        let east = ViewportCommand::BeginResize(egui::ResizeDirection::East);
        assert!(sent.contains(&east), "{sent:?}");
    }

    #[test]
    fn corners_resize_both_ways_and_the_middle_not_at_all() {
        use egui::ResizeDirection as R;
        let w = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(800.0, 600.0));
        for (x, y, d) in [
            (1.0, 1.0, Some(R::NorthWest)),
            (799.0, 598.0, Some(R::SouthEast)),
            (400.0, 2.0, Some(R::North)),
            (2.0, 300.0, Some(R::West)),
            (400.0, 300.0, None),
            (9.0, 9.0, None),
        ] {
            assert_eq!(edge_at(w, egui::pos2(x, y)), d, "{x} {y}");
        }
    }
}
