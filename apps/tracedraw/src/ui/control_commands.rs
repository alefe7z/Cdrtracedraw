//! Every control of the program is a command of its own (owner,
//! 2026-12-15): each button, check box, option, list and field of the
//! bars, panels and dialogs that has a name (its text, or the name of its
//! tip) is listed in Find Functions and in Options > Customization >
//! Commands, and takes a shortcut. The command does what a click on the
//! control does: a button runs, a check box turns on or off, a list
//! opens and a field takes the keyboard, ready for a value and Enter.
//!
//! A control is named by the i18n key of its name, so its command and
//! shortcut keep across languages: `ctl.toolbar.rotation_angle` is the
//! property bar's "Angle of rotation". The controls drawn are noted as
//! they are drawn (egui's widget descriptions through
//! `egui::widget_hook`, and the rich tips); those ever drawn are kept in
//! the settings, and the ones of every bar, panel and dialog are listed
//! in `control_commands.txt` (kept complete by a test), so the commands
//! are there before their controls were ever shown.
//!
//! A command runs when its control is on screen: the click is sent to
//! where the control was drawn, through the frame's input, so the control
//! does whatever a click of the user's does. A control not on screen
//! says so in the status bar.

use crate::i18n::tr;
use egui::{Pos2, Rect, Response};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

#[cfg(test)]
thread_local! {
    /// Names of controls drawn that name no command (for the audit).
    pub static UNNAMED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// What the ids of the controls' commands start with.
pub const PREFIX: &str = "ctl.";

/// The controls of every bar, panel and dialog: i18n keys, one a line.
const LISTED: &str = include_str!("control_commands.txt");

/// Where a click sent to a control is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Click {
    Idle,
    /// Press at the point on the next frame; `true` for a field.
    Press(Pos2, bool),
    /// Release there on the next frame, then put the pointer back.
    Release(Pos2, Option<Pos2>, bool),
    /// A field clicked: its text selected, so what is typed replaces it.
    SelectAll,
    /// A right click where the pointer is (a right-click menu's row
    /// asked for), pressed on the next frame.
    Secondary,
    /// Released on the frame after.
    SecondaryRelease(Pos2),
}

/// The small box a field's command opens at the pointer (as in other
/// drawing programs): the field's value selected, typed over, and on
/// Enter given to the field itself.
#[derive(Debug, Clone)]
struct Quick {
    key: String,
    /// The point of the field the value goes to.
    target: Pos2,
    /// Where the box is (the pointer when it opened); set on its first
    /// frame.
    at: Option<Pos2>,
    text: String,
    /// What the field shows after the number ("°", "mm"...).
    suffix: String,
    /// Its first frame: the box takes the keys, a click is not outside.
    fresh: bool,
}

/// Split a field's text into its number and what follows it.
fn split_value(text: &str) -> (String, String) {
    let t = text.trim();
    let end = t
        .char_indices()
        .find(|&(i, c)| {
            !(c.is_ascii_digit() || matches!(c, '.' | ',') || (i == 0 && matches!(c, '-' | '+' | '\u{2212}')))
        })
        .map_or(t.len(), |(i, _)| i);
    if end == 0 {
        return (t.to_string(), String::new());
    }
    (t[..end].to_string(), t[end..].trim().to_string())
}

struct State {
    /// The interface language the names were read in.
    lang: String,
    /// Names (as shown, trimmed) to their i18n keys.
    names: HashMap<String, String>,
    /// Names to the key a tip was last built from (`tips::keyed`,
    /// `tips::pair`): the exact key, where two keys share a name.
    built: HashMap<String, String>,
    /// The keys of the controls drawn this run.
    seen: HashSet<String>,
    /// Keys first drawn since the app last took them.
    fresh: Vec<String>,
    /// The control a command asked for, and the frames it has waited.
    pending: Option<(String, u8)>,
    /// The frames the pending command may wait: more for a row of a
    /// right-click menu, which opens first.
    limit: u8,
    /// The pending command is a row of a right-click menu.
    row: bool,
    click: Click,
    /// The text boxes drawn this frame and their text.
    texts: Vec<(Rect, String)>,
    quick: Option<Quick>,
    /// The value to type in the field once it is clicked.
    typed: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        lang: String::new(),
        names: HashMap::new(),
        built: HashMap::new(),
        seen: HashSet::new(),
        fresh: Vec::new(),
        pending: None,
        limit: 2,
        row: false,
        click: Click::Idle,
        texts: Vec::new(),
        quick: None,
        typed: None,
    });
}

/// Keys that are commands already: the menus' and the tools'.
fn is_command_already(key: &str) -> bool {
    // A control named by a command's tip or description is that command.
    if let Some(own) = key.strip_suffix("_desc").or_else(|| key.strip_suffix("_tip")) {
        if crate::i18n::english(own).is_some() && is_command_already(own) {
            return true;
        }
    }
    if key.starts_with("menu.") {
        // A row of a right-click menu or an option inside a menu is no
        // command of the menu bar (owner, 2026-12-17).
        return crate::ui::menus::is_menu_command(key).unwrap_or(true);
    }
    key.starts_with("tool.") || key.starts_with("tools.")
}

/// Rows of the right-click menus that only open a submenu (of fixed rows
/// or of a list: pages, collections, workspaces): no function of their
/// own. Their rows are commands one by one.
pub(crate) const CONTEXT_SUBMENUS: &[&str] = &[
    "bars.button_size",
    "bars.customize",
    "bars.default_button_size",
    "bars.toolbox_toolbar",
    "context.frame_type",
    "context.internet_links",
    "context.replace",
    "context.wrap_paragraph_text",
    "docker.color_styles",
    "docker.move_to_page",
    "docker.object_styles",
    "docker.show_on",
    "font_manager.add_to_collection",
    "menu.bitmaps.centerline_trace",
    "menu.bitmaps.outline_trace",
    "menu.bitmaps.trace",
    "menu.edit.select_all",
    "menu.edit.select_similar",
    "menu.object.hide",
    "menu.object.order",
    "menu.table",
    "menu.window.workspace",
    "pages.master_menu",
    "palette.add_from_bitmap",
    "palette.open_bar",
    "palette.palette",
    "palette.position",
    "palette.rows",
    "palette.size",
    "shelf.move_to_folder",
];

/// The right-click menu `key` is a row of (its first), when it is one
/// of their functions and no command of the menu bar.
fn context_menu_of(key: &str) -> Option<&'static crate::ui::context_menus::MenuDefinition> {
    if CONTEXT_SUBMENUS.contains(&key)
        || crate::ui::menus::is_menu_command(key).unwrap_or(key.starts_with("menu."))
    {
        return None;
    }
    crate::ui::context_menus::CATALOG
        .iter()
        .find(|m| m.items.contains(&key))
}

/// The functions of the right-click menus (owner, 2026-12-17): each a
/// command, run by a right click where the pointer is and its row.
pub fn context_keys() -> Vec<&'static str> {
    let mut out = BTreeSet::new();
    for m in crate::ui::context_menus::CATALOG {
        for k in m.items {
            if context_menu_of(k).is_some() && crate::i18n::english(k).is_some() {
                out.insert(*k);
            }
        }
    }
    out.into_iter().collect()
}

/// A name that is a sentence (a tip that explains rather than names)
/// names no command.
fn is_sentence(name: &str) -> bool {
    name.chars().count() > 60 || name.ends_with('.') && name.contains(' ')
}

/// A command's name from a control named by a sentence (its tip): the
/// sentence up to its first stop, at most 60 characters.
fn short(name: &str) -> String {
    if !is_sentence(name) {
        return name.to_string();
    }
    let cut = name
        .find(". ")
        .or_else(|| name.find(": "))
        .or_else(|| name.find("; "))
        .unwrap_or(name.len());
    let first = name[..cut].trim_end_matches('.');
    if first.chars().count() <= 60 {
        first.to_string()
    } else {
        let mut s: String = first.chars().take(59).collect();
        s.push('\u{2026}');
        s
    }
}

/// A name as compared: without the "..." of a menu item, the colon of a
/// label, a shortcut in brackets or spaces around it.
fn plain(name: &str) -> &str {
    let mut n = name.trim();
    if let Some((bare, _)) = n
        .strip_suffix(')')
        .and_then(|x| x.rsplit_once(" ("))
        .filter(|(_, keys)| crate::shortcuts::parse(keys).is_some())
    {
        n = bare;
    }
    n.trim_end_matches("...")
        .trim_end_matches('\u{2026}')
        .trim_end_matches([':', '\u{ff1a}'])
        .trim()
}

/// A tip named `name` was built from the key `key`.
pub fn named_by(name: &str, key: &str) {
    let name = plain(name);
    if name.is_empty() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.built.get(name).map(String::as_str) != Some(key) {
            s.built.insert(name.to_string(), key.to_string());
        }
    });
}

/// The i18n key named `name` in the interface language.
fn key_of(state: &mut State, name: &str) -> Option<String> {
    if let Some(k) = state.built.get(plain(name)) {
        return Some(k.clone());
    }
    let lang = crate::i18n::language();
    if state.lang != lang || state.names.is_empty() {
        let mut keys = crate::i18n::english_keys();
        // A fixed order: of two keys with one name the first wins.
        keys.sort();
        let mut names = HashMap::with_capacity(keys.len());
        // Names first; then the tips' and descriptions' keys, for a
        // control named by its tip alone (owner, 2026-12-17: every
        // function a command).
        let (tips, own): (Vec<String>, Vec<String>) = keys
            .into_iter()
            .partition(|k| k.ends_with("_desc") || k.ends_with("_tip"));
        for key in own.into_iter().chain(tips) {
            let shown = tr(&key);
            let p = plain(&shown);
            if !p.is_empty() {
                names.entry(p.to_string()).or_insert(key);
            }
        }
        state.names = names;
        state.lang = lang;
    }
    state.names.get(plain(name)).cloned()
}

/// A control named `name` drawn at `rect`: noted, and clicked when a
/// command asked for it.
fn note_at(name: &str, enabled: bool, target: impl FnOnce() -> Option<(Pos2, bool)>) {
    if name.trim().is_empty() || crate::ui::menus::invoke::active() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(key) = key_of(&mut s, name) else {
            #[cfg(test)]
            UNNAMED.with(|u| u.borrow_mut().insert(name.to_string()));
            return;
        };
        if is_command_already(&key) {
            return;
        }
        if !s.seen.contains(&key) {
            s.seen.insert(key.clone());
            s.fresh.push(key.clone());
        }
        let asked = matches!(&s.pending, Some((k, _)) if *k == key);
        if asked && enabled {
            if let Some((p, field)) = target() {
                s.pending = None;
                // A field: the box at the pointer, with the field's value.
                let text = field
                    .then(|| {
                        s.texts
                            .iter()
                            .rev()
                            .find(|(r, _)| r.expand(1.0).contains(p))
                            .map(|(_, t)| t.clone())
                    })
                    .flatten();
                match text {
                    Some(t) => {
                        let (text, suffix) = split_value(&t);
                        s.quick = Some(Quick { key, target: p, at: None, text, suffix, fresh: true });
                    }
                    None => s.click = Click::Press(p, field),
                }
            }
        }
    });
}

/// A widget described to egui (`egui::widget_hook`): a control that
/// takes clicks or the keyboard, named by its text.
pub fn widget_hook(resp: &Response, info: &dyn Fn() -> egui::WidgetInfo) {
    if !(resp.sense.senses_click() || resp.sense.is_focusable()) {
        return;
    }
    let info = info();
    use egui::WidgetType as W;
    if info.typ == W::TextEdit {
        if let Some(t) = &info.current_text_value {
            let r = resp.interact_rect;
            STATE.with(|s| s.borrow_mut().texts.push((r, t.clone())));
        }
    }
    if !matches!(
        info.typ,
        W::Button
            | W::Checkbox
            | W::RadioButton
            | W::SelectableLabel
            | W::ComboBox
            | W::Slider
            | W::DragValue
            | W::TextEdit
            | W::CollapsingHeader
            | W::ColorButton
            | W::Link
    ) {
        return;
    }
    let Some(label) = info.label.as_deref() else {
        return;
    };
    let rect = resp.interact_rect;
    let field = matches!(info.typ, W::TextEdit | W::DragValue);
    note_at(label, resp.enabled(), || {
        rect.is_positive().then(|| (rect.center(), field))
    });
}

/// A control with the rich tip `tip` (its name on the first line).
pub fn note_tip(resp: &Response, tip: &str) {
    if !(resp.sense.senses_click() || resp.sense.is_focusable()) {
        return;
    }
    let name = tip.lines().next().unwrap_or("");
    let rect = resp.interact_rect;
    let field = resp.sense.senses_drag() && resp.sense.is_focusable();
    note_at(name, resp.enabled(), || {
        rect.is_positive().then(|| (rect.center(), field))
    });
}

/// Controls drawn together under one tip (a field with its arrows, a
/// picture and the field after it): the command clicks the field, else
/// the largest control that takes clicks.
pub fn note_group(ui: &egui::Ui, rect: Rect, tip: &str) {
    let name = tip.lines().next().unwrap_or("");
    let layer = ui.layer_id();
    let ctx = ui.ctx().clone();
    note_at(name, ui.is_enabled(), || {
        ctx.viewport(|v| {
            let mut best: Option<(bool, f32, Pos2)> = None;
            for w in v.this_pass.widgets.get_layer(layer) {
                if !w.enabled || !rect.contains_rect(w.interact_rect.shrink(0.5)) {
                    continue;
                }
                if !w.sense.senses_click() {
                    continue;
                }
                // A field (a text box, a value dragged) takes clicks and
                // drags; its arrows and the buttons beside it clicks only.
                let field = w.sense.senses_drag();
                let size = w.interact_rect.area();
                let better = match best {
                    None => true,
                    Some((f, a, _)) => (field, size) > (f, a),
                };
                if better {
                    best = Some((field, size, w.interact_rect.center()));
                }
            }
            best.map(|(field, _, p)| (p, field))
        })
    });
}

/// Run the command `id` (a `ctl.` id): its control is clicked when it is
/// next drawn.
pub fn fire(ctx: &egui::Context, id: &str) {
    let key = id.strip_prefix(PREFIX).unwrap_or(id).to_string();
    let row = context_menu_of(&key).is_some();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.pending = Some((key, 0));
        s.row = row;
        s.limit = if row { 8 } else { 2 };
        if row {
            // As the user would: a right click where the pointer is,
            // then the row.
            s.click = Click::Secondary;
        }
    });
    ctx.request_repaint();
}

/// A row of a right-click menu drawn: true (the command taken) when a
/// command asked for it.
pub fn take_row(key: &str) -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let asked = s.row && matches!(&s.pending, Some((k, _)) if k == key);
        if asked {
            s.pending = None;
            s.row = false;
            // The row was there before the right click went out.
            if s.click == Click::Secondary {
                s.click = Click::Idle;
            }
        }
        asked
    })
}

/// Whether a command waits for a row of a right-click menu.
pub fn row_pending() -> bool {
    STATE.with(|s| {
        let s = s.borrow();
        s.row && s.pending.is_some()
    })
}

/// Each frame: a command whose control was not drawn within two frames
/// is given up. Its name, to say so.
pub fn age() -> Option<String> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let limit = s.limit;
        match s.pending.as_mut() {
            Some((_, n)) if *n >= limit => s.pending.take().map(|(k, _)| name(&k)),
            Some((_, n)) => {
                *n += 1;
                None
            }
            None => None,
        }
    })
}

/// The frame's input (eframe's raw input hook): the click a command
/// asked for, pressed on one frame and released on the next, then the
/// pointer back where it was.
pub fn raw_input(ctx: &egui::Context, raw: &mut egui::RawInput) {
    let click = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.texts.clear();
        // Escape closes the box at the pointer, and only the box: the
        // drawing keeps its selection.
        if s.quick.is_some() {
            let before = raw.events.len();
            raw.events.retain(|e| {
                !matches!(e, egui::Event::Key { key: egui::Key::Escape, .. })
            });
            if raw.events.len() != before {
                s.quick = None;
            }
        }
        s.click
    });
    let button = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let next = match click {
        Click::Idle => return,
        Click::Secondary => match ctx.input(|i| i.pointer.latest_pos()) {
            Some(p) => {
                raw.events.push(egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: Default::default(),
                });
                Click::SecondaryRelease(p)
            }
            None => Click::Idle,
        },
        Click::SecondaryRelease(p) => {
            raw.events.push(egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: Default::default(),
            });
            Click::Idle
        }
        Click::Press(p, field) => {
            let back = ctx.input(|i| i.pointer.latest_pos());
            raw.events.push(egui::Event::PointerMoved(p));
            raw.events.push(button(p, true));
            Click::Release(p, back, field)
        }
        Click::Release(p, back, field) => {
            raw.events.push(button(p, false));
            if let Some(b) = back {
                raw.events.push(egui::Event::PointerMoved(b));
            }
            if field {
                Click::SelectAll
            } else {
                Click::Idle
            }
        }
        Click::SelectAll => {
            // Only while a text box has the keyboard: Ctrl+A is Select
            // All on the drawing otherwise.
            let typed = STATE.with(|s| s.borrow_mut().typed.take());
            if ctx.egui_wants_keyboard_input() {
                raw.events.push(key(egui::Key::A, egui::Modifiers::COMMAND));
                // The value typed in the box at the pointer, then Enter.
                if let Some(t) = typed {
                    raw.events.push(egui::Event::Text(t));
                    raw.events.push(key(egui::Key::Enter, egui::Modifiers::NONE));
                }
            }
            Click::Idle
        }
    };
    STATE.with(|s| s.borrow_mut().click = next);
    ctx.request_repaint();
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

/// The picture beside a field's box, for the fields that have one.
fn pic_of(key: &str) -> Option<crate::ui::propbar::Pic> {
    use crate::ui::propbar::Pic;
    match key {
        "toolbar.rotation_angle" => Some(Pic::Rotate),
        _ => None,
    }
}

/// The box's value and the field's suffix, while it is open.
#[cfg(test)]
pub fn quick_value() -> Option<(String, String)> {
    STATE.with(|s| s.borrow().quick.as_ref().map(|q| (q.text.clone(), q.suffix.clone())))
}

/// Whether the box at the pointer is open.
pub fn quick_open() -> bool {
    STATE.with(|s| s.borrow().quick.is_some())
}

/// Draw the box a field's command opened at the pointer: Enter gives
/// the value typed to the field, Escape or a click elsewhere closes it.
pub fn quick_box(ctx: &egui::Context) {
    let Some(mut q) = STATE.with(|s| s.borrow().quick.clone()) else {
        return;
    };
    let at = *q.at.get_or_insert_with(|| {
        let p = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(q.target);
        let screen = ctx.content_rect();
        egui::pos2(
            (p.x + 12.0).clamp(screen.left(), (screen.right() - 160.0).max(screen.left())),
            (p.y + 12.0).clamp(screen.top(), (screen.bottom() - 40.0).max(screen.top())),
        )
    });
    let mut enter = false;
    let mut focused = false;
    let area = egui::Area::new(egui::Id::new("control_command_quick_box"))
        .fixed_pos(at)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::Tokens::panel())
                .stroke(egui::Stroke::new(1.0, crate::theme::Tokens::border()))
                .inner_margin(egui::Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        match pic_of(&q.key) {
                            Some(pic) => {
                                let (r, _) =
                                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                                let color = ui.visuals().text_color();
                                crate::ui::propbar::draw_pic(ui.painter(), r, pic, color);
                            }
                            None => {
                                ui.label(name(&q.key));
                            }
                        }
                        let resp = ui.add(egui::TextEdit::singleline(&mut q.text).desired_width(56.0));
                        if q.fresh {
                            resp.request_focus();
                        }
                        crate::ui::field::select_all_when_focused(ui, &resp, q.fresh, &q.text);
                        focused = resp.has_focus();
                        if resp.has_focus() || resp.lost_focus() {
                            enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        }
                        if !q.suffix.is_empty() {
                            ui.label(&q.suffix);
                        }
                    });
                });
        });
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let clicked_out = !q.fresh
        && ctx.input(|i| i.pointer.any_pressed())
        && ctx.pointer_interact_pos().is_some_and(|p| !area.response.rect.contains(p));
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if enter {
            let typed = q.text.trim().to_string();
            s.quick = None;
            if !typed.is_empty() {
                s.typed = Some(typed);
                s.click = Click::Press(q.target, true);
            }
        } else if escape || clicked_out {
            s.quick = None;
        } else {
            if focused {
                q.fresh = false;
            }
            s.quick = Some(q);
        }
    });
    ctx.request_repaint();
}

/// The keys of the controls first drawn since the last call.
pub fn take_fresh() -> Vec<String> {
    STATE.with(|s| std::mem::take(&mut s.borrow_mut().fresh))
}

/// The keys of the controls drawn this run.
#[cfg(test)]
pub fn seen() -> BTreeSet<String> {
    STATE.with(|s| s.borrow().seen.iter().cloned().collect())
}

/// The name of the control `key` (or `ctl.` id) in the interface
/// language.
pub fn name(key: &str) -> String {
    let key = key.strip_prefix(PREFIX).unwrap_or(key);
    let own = short(plain(&tr(key)));
    // A right-click menu's row: the menu's name before it.
    match context_menu_of(key) {
        Some(m) => format!("{} \u{203a} {own}", tr(m.key)),
        None => own,
    }
}

/// Every control's key: those of `control_commands.txt`, those kept in
/// the settings and those drawn this run, which the language names.
pub fn known(kept: &[String]) -> Vec<String> {
    let mut all: BTreeSet<String> = LISTED
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect();
    all.extend(kept.iter().cloned());
    STATE.with(|s| all.extend(s.borrow().seen.iter().cloned()));
    all.extend(context_keys().into_iter().map(str::to_string));
    all.into_iter()
        .filter(|k| !is_command_already(k) && crate::i18n::english(k).is_some())
        .collect()
}

/// The `ctl.` id of the control `key`.
pub fn id(key: &str) -> String {
    format!("{PREFIX}{key}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row of the right-click menus is a command: of the menu bar,
    /// or of its own here, or a submenu whose rows are (owner,
    /// 2026-12-17: every function takes a shortcut).
    #[test]
    fn every_right_click_row_is_a_command() {
        crate::i18n::set_language("en");
        let ctx = crate::theme::ui_context();
        let mut app = crate::app::App::headless();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = crate::ui::menus::commands(&mut app, ui.ctx());
        });
        out.textures_delta.clear();
        let own: BTreeSet<&str> = context_keys().into_iter().collect();
        let known: BTreeSet<String> = known(&[]).into_iter().collect();
        let mut left = Vec::new();
        for m in crate::ui::context_menus::CATALOG {
            for k in m.items {
                let menu_bar = crate::ui::menus::is_menu_command(k) == Some(true);
                if !(menu_bar || own.contains(k) || CONTEXT_SUBMENUS.contains(k)) {
                    left.push(format!("{}: {k}", m.id));
                }
                if own.contains(k) {
                    assert!(known.contains(*k), "{k} is not listed");
                }
            }
        }
        assert!(left.is_empty(), "rows that are no command: {left:#?}");
        assert!(own.len() > 150, "{}", own.len());
        // A row of the right-click menu only, named after its menu.
        assert!(own.contains("menu.object.add_guidelines"));
        assert_eq!(name("ctl.palette.rename"), format!("{} \u{203a} {}", tr("context_menu.palette"), plain(&tr("palette.rename"))));
    }

    /// The submenus listed open a submenu: a row of `sub` or of a menu
    /// button, in the source.
    #[test]
    fn the_listed_submenus_are_submenus() {
        let mut src = String::new();
        let mut dirs = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    src.push_str(&std::fs::read_to_string(&p).unwrap());
                }
            }
        }
        let compact: String = src.split_whitespace().collect::<Vec<_>>().join("");
        for k in CONTEXT_SUBMENUS {
            let opens = ["sub(ui,", "sub_if(ui,", "sub_dynamic(ui,", "todo_sub(ui,"]
                .iter()
                .any(|f| compact.contains(&format!("{f}\"{k}\"")))
                || compact.contains(&format!("menu_button(tr(\"{k}\")"))
                || compact.contains(&format!("menu_button(\"{k}\""));
            assert!(opens, "{k} opens no submenu");
        }
    }

    #[test]
    fn names_lose_dots_colons_and_shortcuts() {
        assert_eq!(plain(" Angle of rotation: "), "Angle of rotation");
        assert_eq!(plain("Export..."), "Export");
        assert_eq!(plain("Convert to Curves (Ctrl+Q)"), "Convert to Curves");
        assert_eq!(plain("Width (mm)"), "Width (mm)");
    }

    #[test]
    fn a_field_value_splits_into_number_and_unit() {
        assert_eq!(split_value("0.0 \u{00B0}"), ("0.0".into(), "\u{00B0}".into()));
        assert_eq!(split_value("-12,5 mm"), ("-12,5".into(), "mm".into()));
        assert_eq!(split_value("Arial"), ("Arial".into(), String::new()));
    }

    #[test]
    fn the_rotation_angle_is_a_control_command() {
        assert!(known(&[]).contains(&"toolbar.rotation_angle".to_string()));
        // Named in each language; read without switching the language,
        // which the tests running beside this one share.
        let named = |code: &str| plain(&crate::i18n::tr_in(code, "toolbar.rotation_angle")).to_string();
        assert_eq!(named("en"), "Angle of rotation");
        assert_eq!(named("pt-BR"), "Ângulo de rotação");
    }
}
