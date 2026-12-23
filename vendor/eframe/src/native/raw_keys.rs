// TraceDraw: the physical keys of the window's key events, kept for the
// application (see vendor/README.md). egui-winit reports no key egui has
// no name for (Pause, Print Screen, the keypad apart from the digits,
// the media and browser keys...), so the application could not make
// shortcuts of them outside Windows, where it reads them from the system
// instead. Here every key press and release the window gets is kept by
// its winit `KeyCode` name until the application takes them, on X11,
// Wayland and macOS alike.

use std::sync::Mutex;

/// The key events since the application last took them: the key's
/// `KeyCode` name (`"Pause"`, `"Numpad1"`, `"AudioVolumeUp"`) and whether
/// it went down.
static KEYS: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

/// At most this many are kept when nobody takes them.
const MOST: usize = 256;

/// Keep a key event of the window (repeats of a held key are left out).
pub(crate) fn note(event: &winit::event::WindowEvent) {
    let winit::event::WindowEvent::KeyboardInput { event, .. } = event else {
        return;
    };
    if event.repeat {
        return;
    }
    let winit::keyboard::PhysicalKey::Code(code) = event.physical_key else {
        return;
    };
    let pressed = event.state == winit::event::ElementState::Pressed;
    if let Ok(mut keys) = KEYS.lock() {
        if keys.len() >= MOST {
            keys.remove(0);
        }
        keys.push((format!("{code:?}"), pressed));
    }
}

/// The window's key events since the last call, oldest first: each key's
/// winit `KeyCode` name and whether it went down (else up).
#[allow(dead_code)]
pub fn take_raw_keys() -> Vec<(String, bool)> {
    KEYS.lock().map(|mut k| std::mem::take(&mut *k)).unwrap_or_default()
}
