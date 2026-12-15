//! The keys shortcuts can use beyond what `App::keyboard` reads: the keys
//! egui does not report (Pause, Print Screen, Scroll Lock, the keypad as
//! its own keys, media and browser keys: [`Extra`]), read from Windows
//! each frame (elsewhere from the window's key events, kept by the
//! patched eframe), and Shift, Ctrl, Alt or the Windows key tapped alone
//! ([`Tap`]). It also takes the keys of a command waiting for its
//! shortcut (Options > Customization > Commands), any key at all, Esc
//! included, before the dialog's own Esc handling sees them.
//!
//! `ui::show` calls [`frame`] once a frame, before `App::keyboard`; a
//! shortcut found here runs its menu command (`App::pending_command`) or
//! picks its tool, and the keys it used are taken out of the input.
//! See docs/behavior/shortcuts.md, "Any key".

use crate::app::App;
use crate::shortcuts::{self, Code, Extra, Tap};
use egui::{Context, Event, Key, Modifiers};
use std::cell::{Cell, RefCell};

thread_local! {
    /// The extra keys held down at the last look, by virtual-key code.
    static HELD: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
    /// A modifier pressed with no other key since: its tap on release.
    static PENDING_TAP: Cell<Option<Tap>> = const { Cell::new(None) };
}

/// One frame: the key presses this module reads, then the waiting
/// command's capture or the user's shortcuts.
pub fn frame(app: &mut App, ctx: &Context) {
    let mods = ctx.input(|i| i.modifiers);
    let mut presses: Vec<(Modifiers, Code)> = poll(ctx)
        .into_iter()
        .map(|e| (mods, Code::Extra(e)))
        .collect();
    let events = ctx.input(|i| i.events.clone());
    presses.extend(taps(&events).into_iter().map(|(m, t)| (m, Code::Tap(t))));

    if app.shortcut_editor.capture.is_some() {
        capture(app, ctx, &presses, &events);
        return;
    }
    if presses.is_empty() || blocked(app, ctx) {
        return;
    }
    for (m, code) in presses {
        let text = shortcuts::format_code(m, code);
        if run(app, &text) {
            if let Code::Extra(e) = code {
                // The keypad key's twin (its digit) is not also a press.
                if let Some(twin) = e.twin() {
                    take_key(ctx, twin);
                }
            }
            return;
        }
    }
}

/// Run the command or pick the tool the user gave `text`; false when it
/// is nobody's shortcut.
fn run(app: &mut App, text: &str) -> bool {
    let Some(id) = app
        .settings
        .shortcuts
        .iter()
        .find(|(_, v)| !v.is_empty() && shortcuts::same(v, text))
        .map(|(id, _)| id.clone())
    else {
        return false;
    };
    match crate::tools::Tool::ALL.iter().find(|t| t.id() == id) {
        Some(t) => app.set_tool(*t),
        None => app.pending_command = Some(id),
    }
    true
}

/// When the keyboard belongs to something else, as in `App::keyboard`:
/// a macro's form, a dialog, a field, text being typed, an open menu.
fn blocked(app: &App, ctx: &Context) -> bool {
    app.macros.modal()
        || !matches!(app.dialog, crate::ui::dialogs::Dialog::None)
        || ctx.egui_wants_keyboard_input()
        || app.text_edit.is_some()
        || app.table_edit.is_some()
        || egui::Popup::is_any_open(ctx)
}

/// A command waiting for its keys (only while Options shows the
/// Commands page) takes the first key pressed this frame: an extra key or
/// a tap, else any key egui reports with the modifiers held, Esc, Tab,
/// Enter and Space alone included. The keys are taken out of the input,
/// so Esc does not also close the options.
fn capture(app: &mut App, ctx: &Context, presses: &[(Modifiers, Code)], events: &[Event]) {
    let on_page = matches!(app.dialog, crate::ui::dialogs::Dialog::Options)
        && app.options_page == crate::ui::options::OptionsPage::Commands;
    if !on_page {
        app.shortcut_editor.capture = None;
        return;
    }
    let plain = events.iter().find_map(|e| match e {
        Event::Key {
            key,
            pressed: true,
            repeat: false,
            modifiers,
            ..
        } if shortcuts::allowed(*modifiers, *key) => Some((*modifiers, Code::Key(*key))),
        _ => None,
    });
    let Some((m, code)) = presses.first().copied().or(plain) else {
        return;
    };
    let Some(target) = app.shortcut_editor.capture.take() else {
        return;
    };
    crate::ui::options::set_menu_shortcut(app, &target, &shortcuts::format_code(m, code));
    ctx.input_mut(|i| {
        i.events
            .retain(|e| !matches!(e, Event::Key { pressed: true, .. } | Event::Text(_)))
    });
}

/// Take every press of `key` (and the text it typed) out of this frame's
/// input.
fn take_key(ctx: &Context, key: Key) {
    ctx.input_mut(|i| {
        i.events.retain(|e| match e {
            Event::Key { key: k, .. } => *k != key,
            Event::Text(_) => false,
            _ => true,
        })
    });
}

/// The modifier taps among `events`: a modifier released with no other
/// key or button pressed since it went down. The modifiers held with it
/// (less its own) come along: holding Ctrl and tapping Shift is
/// Ctrl+LShift.
pub fn taps(events: &[Event]) -> Vec<(Modifiers, Tap)> {
    let mut out = Vec::new();
    for e in events {
        match e {
            Event::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } => match (Tap::of(*key), *pressed) {
                (Some(t), true) if !repeat => PENDING_TAP.set(Some(t)),
                (Some(_), true) => {}
                (Some(t), false) => {
                    if PENDING_TAP.get() == Some(t) {
                        out.push((t.without_own(*modifiers), t));
                    }
                    PENDING_TAP.set(None);
                }
                (None, true) => PENDING_TAP.set(None),
                (None, false) => {}
            },
            Event::PointerButton { pressed: true, .. } | Event::MouseWheel { .. } => {
                PENDING_TAP.set(None)
            }
            _ => {}
        }
    }
    out
}

/// The extra keys that went down since the last look, while the window
/// has the focus: on Windows read from the system, elsewhere from the
/// window's key events.
fn poll(ctx: &Context) -> Vec<Extra> {
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    #[cfg(not(target_os = "windows"))]
    system::refresh();
    let mut out = Vec::new();
    HELD.with_borrow_mut(|held| {
        for (extra, vk) in Extra::ALL {
            let (down, since) = system::state(vk);
            let was = held[vk as usize];
            held[vk as usize] = down;
            // A tap between two looks only sets the "since" bit.
            if focused && !was && (down || since) {
                out.push(extra);
            }
        }
    });
    out
}

#[cfg(target_os = "windows")]
mod system {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vkey: i32) -> i16;
    }

    /// Whether the key is down, and whether it was pressed since the
    /// last call.
    pub fn state(vk: u8) -> (bool, bool) {
        // SAFETY: GetAsyncKeyState takes any virtual-key code and only
        // reads the keyboard state.
        let s = unsafe { GetAsyncKeyState(vk as i32) } as u16;
        (s & 0x8000 != 0, s & 1 != 0)
    }
}

/// Outside Windows the keys come from the window's own key events, which
/// the patched eframe keeps by their physical key (`eframe::take_raw_keys`,
/// vendor/README.md): X11, Wayland and macOS alike.
#[cfg(not(target_os = "windows"))]
mod system {
    use std::cell::RefCell;

    thread_local! {
        /// By virtual-key code: down now, and pressed since the last look.
        static KEYS: RefCell<[(bool, bool); 256]> = const { RefCell::new([(false, false); 256]) };
    }

    /// Take the window's key events since the last frame.
    pub fn refresh() {
        let events = eframe::take_raw_keys();
        KEYS.with_borrow_mut(|keys| {
            for (name, pressed) in events {
                if let Some(vk) = super::vk_of(&name) {
                    let k = &mut keys[vk as usize];
                    k.0 = pressed;
                    k.1 |= pressed;
                }
            }
        });
    }

    /// Whether the key is down, and whether it was pressed since the
    /// last call (as Windows' GetAsyncKeyState tells it).
    pub fn state(vk: u8) -> (bool, bool) {
        KEYS.with_borrow_mut(|keys| {
            let k = &mut keys[vk as usize];
            let out = *k;
            k.1 = false;
            out
        })
    }
}

/// The virtual-key code (as in [`Extra::ALL`]) of a key by its winit
/// `KeyCode` name, for the keys egui does not report. Execute has no key
/// of its own outside Windows.
#[cfg_attr(target_os = "windows", allow(dead_code))]
fn vk_of(name: &str) -> Option<u8> {
    if let Some(d) = name.strip_prefix("Numpad").and_then(|d| d.parse::<u8>().ok()) {
        return (d <= 9).then_some(0x60 + d);
    }
    Some(match name {
        "Pause" => 0x13,
        "CapsLock" => 0x14,
        "PrintScreen" => 0x2C,
        "ScrollLock" => 0x91,
        "NumLock" => 0x90,
        "ContextMenu" => 0x5D,
        "NumpadMultiply" => 0x6A,
        "NumpadAdd" => 0x6B,
        "NumpadSubtract" => 0x6D,
        "NumpadDecimal" => 0x6E,
        "NumpadDivide" => 0x6F,
        "NumpadClear" => 0x0C,
        "Help" => 0x2F,
        "Select" => 0x29,
        "Sleep" => 0x5F,
        "BrowserForward" => 0xA7,
        "BrowserRefresh" => 0xA8,
        "BrowserStop" => 0xA9,
        "BrowserSearch" => 0xAA,
        "BrowserFavorites" => 0xAB,
        "BrowserHome" => 0xAC,
        "AudioVolumeMute" => 0xAD,
        "AudioVolumeDown" => 0xAE,
        "AudioVolumeUp" => 0xAF,
        "MediaTrackNext" => 0xB0,
        "MediaTrackPrevious" => 0xB1,
        "MediaStop" => 0xB2,
        "MediaPlayPause" => 0xB3,
        "LaunchMail" => 0xB4,
        "MediaSelect" => 0xB5,
        "LaunchApp1" => 0xB6,
        "LaunchApp2" => 0xB7,
        "Convert" => 0x1C,
        "NonConvert" => 0x1D,
        "KanaMode" => 0x15,
        "Lang2" => 0x19,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Outside Windows every extra key but Execute comes from a winit key
    /// of its own, each to the code the list gives it.
    #[test]
    fn every_extra_key_but_execute_has_a_winit_key() {
        let names = [
            "Pause", "CapsLock", "PrintScreen", "ScrollLock", "NumLock", "ContextMenu",
            "Numpad0", "Numpad1", "Numpad2", "Numpad3", "Numpad4", "Numpad5", "Numpad6",
            "Numpad7", "Numpad8", "Numpad9", "NumpadMultiply", "NumpadAdd", "NumpadSubtract",
            "NumpadDecimal", "NumpadDivide", "NumpadClear", "Help", "Select", "Sleep",
            "BrowserForward", "BrowserRefresh", "BrowserStop", "BrowserSearch",
            "BrowserFavorites", "BrowserHome", "AudioVolumeMute", "AudioVolumeDown",
            "AudioVolumeUp", "MediaTrackNext", "MediaTrackPrevious", "MediaStop",
            "MediaPlayPause", "LaunchMail", "MediaSelect", "LaunchApp1", "LaunchApp2",
            "Convert", "NonConvert", "KanaMode", "Lang2",
        ];
        let mut codes: Vec<u8> = names.iter().map(|n| vk_of(n).expect(n)).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), names.len(), "two names share a code");
        let mut missing: Vec<Extra> = Extra::ALL
            .iter()
            .filter(|(_, vk)| !codes.contains(vk))
            .map(|(e, _)| *e)
            .collect();
        missing.retain(|e| *e != Extra::Execute);
        assert!(missing.is_empty(), "{missing:?}");
        assert!(codes.iter().all(|c| Extra::ALL.iter().any(|(_, vk)| vk == c)));
        assert_eq!(vk_of("KeyA"), None);
        assert_eq!(vk_of("Numpad10"), None);
    }

    fn key(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn a_modifier_alone_is_a_tap_but_not_when_it_modifies_a_key() {
        PENDING_TAP.set(None);
        let t = taps(&[
            key(Key::ShiftLeft, true, Modifiers::SHIFT),
            key(Key::ShiftLeft, false, Modifiers::NONE),
        ]);
        assert_eq!(t, vec![(Modifiers::NONE, Tap::LShift)]);
        // Ctrl+E: Ctrl is not tapped.
        let t = taps(&[
            key(Key::ControlLeft, true, Modifiers::COMMAND),
            key(Key::E, true, Modifiers::COMMAND),
            key(Key::E, false, Modifiers::COMMAND),
            key(Key::ControlLeft, false, Modifiers::NONE),
        ]);
        assert!(t.is_empty());
        // Holding Ctrl and tapping the right Alt.
        let t = taps(&[
            key(Key::ControlLeft, true, Modifiers::COMMAND),
            key(Key::AltRight, true, Modifiers::COMMAND | Modifiers::ALT),
            key(Key::AltRight, false, Modifiers::COMMAND),
        ]);
        assert_eq!(t, vec![(Modifiers::COMMAND, Tap::RAlt)]);
        assert_eq!(
            shortcuts::format_code(t[0].0, Code::Tap(t[0].1)),
            "Ctrl+RAlt"
        );
        // A click between press and release: no tap.
        PENDING_TAP.set(None);
        let t = taps(&[
            key(Key::AltLeft, true, Modifiers::ALT),
            Event::PointerButton {
                pos: egui::Pos2::ZERO,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::ALT,
            },
            key(Key::AltLeft, false, Modifiers::NONE),
        ]);
        assert!(t.is_empty());
    }

    /// A shortcut of the user's on a tap runs its command; one on a tool
    /// picks the tool.
    #[test]
    fn taps_run_commands_and_pick_tools() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        app.settings
            .shortcuts
            .push(("menu.file.export".into(), "RCtrl".into()));
        PENDING_TAP.set(None);
        let input = egui::RawInput {
            events: vec![
                key(Key::ControlRight, true, Modifiers::COMMAND),
                key(Key::ControlRight, false, Modifiers::NONE),
            ],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| frame(&mut app, ui.ctx()));
        out.textures_delta.clear();
        assert_eq!(app.pending_command.as_deref(), Some("menu.file.export"));
        app.pending_command = None;
        let tool = crate::tools::Tool::ALL[3];
        app.settings
            .shortcuts
            .push((tool.id().into(), "LAlt".into()));
        let input = egui::RawInput {
            events: vec![
                key(Key::AltLeft, true, Modifiers::ALT),
                key(Key::AltLeft, false, Modifiers::NONE),
            ],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| frame(&mut app, ui.ctx()));
        out.textures_delta.clear();
        assert_eq!(app.tool, tool);
        assert!(app.pending_command.is_none());
    }

    /// Any key egui reports, alone or with any of Ctrl, Alt and Shift,
    /// can be given to a tool and picks it in the drawing window: none is
    /// held back for the program (Esc, Tab, Enter, Space, the arrows and
    /// the letters too, Alt and a letter over the menus' access keys).
    #[test]
    fn every_key_with_every_modifier_can_be_a_shortcut() {
        use crate::tools::Tool;
        let combos = [
            Modifiers::NONE,
            Modifiers::SHIFT,
            Modifiers::COMMAND,
            Modifiers::ALT,
            Modifiers::COMMAND | Modifiers::SHIFT,
            Modifiers::COMMAND | Modifiers::ALT,
            Modifiers::ALT | Modifiers::SHIFT,
            Modifiers::COMMAND | Modifiers::ALT | Modifiers::SHIFT,
        ];
        let mut refused = Vec::new();
        for k in Key::ALL
            .iter()
            .copied()
            .filter(|k| shortcuts::allowed(Modifiers::NONE, *k))
        {
            for m in combos {
                let text = shortcuts::format(m, k);
                if shortcuts::parse(&text) != Some((m, k)) {
                    refused.push(format!("{text}: not read back"));
                    continue;
                }
                // A window of its own for each key.
                let ctx = crate::theme::ui_context();
                let mut app = App::headless();
                app.show_welcome = false;
                let run = |app: &mut App, events: Vec<Event>| {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1400.0, 900.0),
                        )),
                        events,
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| crate::ui::root(app, ui));
                    out.textures_delta.clear();
                };
                run(&mut app, Vec::new());
                app.settings.shortcuts = vec![(Tool::Rectangle.id().to_string(), text.clone())];
                // As a keyboard sends it: the modifiers go down one by one,
                // then the key, then everything comes up again.
                let mods: Vec<(Key, Modifiers)> = [
                    (m.command, Key::ControlLeft, Modifiers::COMMAND),
                    (m.alt, Key::AltLeft, Modifiers::ALT),
                    (m.shift, Key::ShiftLeft, Modifiers::SHIFT),
                ]
                .into_iter()
                .filter(|(on, _, _)| *on)
                .map(|(_, k, f)| (k, f))
                .collect();
                let mut held = Modifiers::NONE;
                for (mk, f) in &mods {
                    held = held | *f;
                    run(
                        &mut app,
                        vec![Event::ModifiersChanged(held), key(*mk, true, held)],
                    );
                }
                run(&mut app, vec![key(k, true, m)]);
                run(&mut app, vec![key(k, false, m)]);
                for (mk, f) in mods.iter().rev() {
                    held = Modifiers {
                        alt: held.alt && *f != Modifiers::ALT,
                        shift: held.shift && *f != Modifiers::SHIFT,
                        ctrl: held.ctrl && *f != Modifiers::COMMAND,
                        command: held.command && *f != Modifiers::COMMAND,
                        mac_cmd: false,
                    };
                    run(
                        &mut app,
                        vec![Event::ModifiersChanged(held), key(*mk, false, held)],
                    );
                }
                if app.tool != Tool::Rectangle {
                    refused.push(format!(
                        "{text} (menu open: {:?})",
                        crate::ui::keynav::open_title(&ctx)
                    ));
                }
            }
        }
        assert!(refused.is_empty(), "keys that did not work: {refused:#?}");
    }
}
