//! File > Version History: each save of a drawing kept as a version of
//! its own, in the program's settings folder, so that any of them can be
//! opened again, compared with the drawing, or brought back. The oldest
//! go once there are more than the number asked for; one kept with a
//! note stays until it is deleted.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::ui::btn_icons::IconUi as _;
use crate::ui::dialogs::window;
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use serde::{Deserialize, Serialize};
use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};

/// Larger files are not kept on each save (only with Keep a Version).
const LARGEST: usize = 300 << 20;

/// One version kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Version {
    /// Its file's name in the drawing's folder of versions.
    pub file: String,
    /// When, in seconds.
    pub time: i64,
    pub bytes: u64,
    #[serde(default)]
    pub note: String,
    /// A hash of what it holds.
    pub mark: u64,
}

/// The versions of one drawing, the oldest first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    /// The drawing's file, for people reading the folder.
    pub drawing: String,
    pub versions: Vec<Version>,
}

fn mark_of(bytes: &[u8]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// The folder of the versions of the drawing at `path`.
pub fn folder_of(path: &Path) -> Option<PathBuf> {
    let whole = crate::files::canonical(path);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    whole.to_string_lossy().hash(&mut h);
    Some(crate::settings::config_dir()?.join("versions").join(format!("{:016x}", h.finish())))
}

pub fn history(path: &Path) -> History {
    folder_of(path)
        .and_then(|d| crate::files::read(d.join("versions.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn write_history(path: &Path, h: &History) -> Result<(), String> {
    let dir = folder_of(path).ok_or("no folder")?;
    let json = serde_json::to_vec_pretty(h).map_err(|e| e.to_string())?;
    crate::files::write(dir.join("versions.json"), json).map_err(|e| e.to_string())
}

/// Keep `bytes` as a version of the drawing at `path`, unless the last
/// one holds the same; without a note at most `most` stay.
pub fn keep(path: &Path, bytes: Vec<u8>, note: &str, most: usize) -> Result<bool, String> {
    let dir = folder_of(path).ok_or("no folder")?;
    let mut h = history(path);
    let mark = mark_of(&bytes);
    if let Some(last) = h.versions.last_mut().filter(|v| v.mark == mark) {
        if note.is_empty() || last.note == note {
            return Ok(false);
        }
        last.note = note.to_string();
        write_history(path, &h)?;
        return Ok(true);
    }
    crate::files::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let time = jiff::Timestamp::now().as_second();
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "tdraw".into());
    let mut file = format!("{time}.{ext}");
    let mut n = 1;
    while crate::files::exists(dir.join(&file)) {
        n += 1;
        file = format!("{time}-{n}.{ext}");
    }
    let size = bytes.len() as u64;
    crate::files::write(dir.join(&file), bytes).map_err(|e| e.to_string())?;
    h.drawing = path.display().to_string();
    h.versions.push(Version { file, time, bytes: size, note: note.to_string(), mark });
    let mut over = h.versions.iter().filter(|v| v.note.is_empty()).count().saturating_sub(most.max(1));
    h.versions.retain(|v| {
        let goes = over > 0 && v.note.is_empty();
        if goes {
            over -= 1;
            let _ = crate::files::remove(dir.join(&v.file));
        }
        !goes
    });
    write_history(path, &h)?;
    Ok(true)
}

fn delete(path: &Path, file: &str) {
    let mut h = history(path);
    h.versions.retain(|v| v.file != file);
    if write_history(path, &h).is_ok() {
        if let Some(dir) = folder_of(path) {
            let _ = crate::files::remove(dir.join(file));
        }
    }
}

/// The dialog's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub picked: Option<String>,
    pub note: String,
    /// Going back asked for once: the button asks again.
    sure: bool,
    message: String,
}

impl App {
    /// The versions a save keeps: none when turned off.
    fn versions_kept(&self) -> usize {
        self.settings.backup.versions as usize
    }

    /// After a save to `path`: the file kept as a version.
    pub(crate) fn keep_saved_version(&mut self, path: &Path) {
        let most = self.versions_kept();
        if most == 0 || crate::files::WEB || crate::files::is_document_path(path) {
            return;
        }
        match crate::files::read(path) {
            Ok(bytes) if bytes.len() <= LARGEST => {
                if let Err(e) = keep(path, bytes, "", most) {
                    log::warn!("version of {} not kept: {e}", path.display());
                }
            }
            Ok(_) => {}
            Err(e) => log::warn!("version of {} not kept: {e}", path.display()),
        }
    }

    /// The drawing as its file would hold it now.
    fn bytes_now(&self, path: &Path) -> Result<Vec<u8>, String> {
        if crate::app::is_cdr_path(path) {
            let previews = crate::app::cdr_previews(self.doc());
            return Ok(tracedraw_cdr::write::document_to_cdr_version_with(self.doc(), self.cdr_save_version(), &previews));
        }
        let mut out = Vec::new();
        let doc = tracedraw_text::fonts().with_carried_fonts(self.doc());
        crate::thumbnails::write_saved(&doc, &mut out, tracedraw_core::document::TDRAW_FORMAT_VERSION)
            .map_err(|e| e.to_string())?;
        Ok(out)
    }

    /// Keep the drawing as it is now, saved or not, with a note.
    pub fn keep_version_now(&mut self, note: &str) -> Result<bool, String> {
        let path = self.file.clone().ok_or_else(|| tr("versions.save_first"))?;
        let bytes = if self.engine.is_dirty() {
            self.bytes_now(&path)?
        } else {
            crate::files::read(&path).map_err(|e| e.to_string())?
        };
        keep(&path, bytes, note.trim(), self.versions_kept().max(1))
    }

    /// Open a version as a drawing of its own, not saved yet.
    pub fn open_version(&mut self, file: &str, when: &str) -> Result<(), String> {
        let path = self.file.clone().ok_or_else(|| tr("versions.save_first"))?;
        let dir = folder_of(&path).ok_or("no folder")?;
        let mut doc = crate::read_any::read(&dir.join(file))?;
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        doc.title = format!("{stem} ({when})");
        self.open_document(doc, None);
        self.engine.mark_unsaved();
        Ok(())
    }

    /// Put a version back in the drawing's file and window. What the
    /// drawing holds now is kept as a version first.
    pub fn go_back_to_version(&mut self, file: &str) -> Result<(), String> {
        let path = self.file.clone().ok_or_else(|| tr("versions.save_first"))?;
        let from = folder_of(&path).ok_or("no folder")?.join(file);
        // Read before anything is written: a version that does not open
        // changes nothing.
        let doc = crate::read_any::read(&from)?;
        let bytes = crate::files::read(&from).map_err(|e| e.to_string())?;
        self.keep_version_now(&tr("versions.before_back"))?;
        self.wait_for_saving();
        crate::files::write(&path, bytes).map_err(|e| e.to_string())?;
        let version = self.cdr_version;
        let old = self.active_doc;
        let lone = !self.has_twin(old);
        self.open_document(doc, Some(path.clone()));
        self.cdr_version = version;
        self.engine.mark_saved();
        if lone && old + 1 < self.docs.len() {
            self.docs.remove(old);
            let last = self.docs.len() - 1;
            let fresh = self.docs.remove(last);
            self.docs.insert(old, fresh);
            self.active_doc = old;
        }
        self.sync_file_holds();
        self.status = trf("versions.back_done", &[("p", &path.display().to_string())]);
        Ok(())
    }
}

fn size_text(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / f64::from(1 << 20)),
        b => format!("{:.0} KB", (b as f64 / 1024.0).ceil()),
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut State, close: &mut bool) {
    enum Do {
        Open(String, String),
        Back(String),
        Compare(String, String),
    }
    let path = app.file.clone();
    let id = egui::Id::new("version_history_list");
    // Read again only after something changed.
    let kept = ctx.data(|d| d.get_temp::<(Option<PathBuf>, History)>(id)).filter(|k| k.0 == path);
    let list = kept.map(|k| k.1).unwrap_or_else(|| {
        let h = path.as_deref().map(history).unwrap_or_default();
        ctx.data_mut(|d| d.insert_temp(id, (path.clone(), h.clone())));
        h
    });
    let forget = || ctx.data_mut(|d| d.remove::<(Option<PathBuf>, History)>(id));
    let tz = jiff::tz::TimeZone::system();
    let mut act = None;
    let title = tr("menu.file.version_history");
    window(ctx, title.trim_end_matches('.').to_string()).show(ctx, |ui| {
        ui.set_width(440.0);
        if path.is_none() {
            ui.label(tr("versions.save_first"));
        }
        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(230.0).auto_shrink([false, false]).show(ui, |ui| {
                if list.versions.is_empty() {
                    ui.weak(tr("versions.none"));
                }
                for v in list.versions.iter().rev() {
                    let when = crate::time_tracker::date_time(v.time, &tz);
                    let mut text = format!("{when}   {}", size_text(v.bytes));
                    if !v.note.is_empty() {
                        text = format!("{text}   {}", v.note);
                    }
                    let on = st.picked.as_deref() == Some(v.file.as_str());
                    if ui.selectable_label(on, text).rich_tip(keyed("versions.row")).clicked() {
                        st.picked = Some(v.file.clone());
                        st.sure = false;
                    }
                }
            });
        });
        let picked = list.versions.iter().find(|v| st.picked.as_deref() == Some(v.file.as_str())).cloned();
        let some = picked.is_some();
        ui.horizontal_wrapped(|ui| {
            let button = |ui: &mut egui::Ui, key: &str| {
                ui.add_enabled(some, crate::ui::btn_icons::Ib::new(key)).rich_tip(keyed(key)).clicked()
            };
            if let Some(v) = &picked {
                let when = crate::time_tracker::date_time(v.time, &tz);
                if button(ui, "versions.open") {
                    act = Some(Do::Open(v.file.clone(), when.clone()));
                }
                if button(ui, "versions.compare") {
                    act = Some(Do::Compare(v.file.clone(), when));
                }
                let key = if st.sure { "versions.back_sure" } else { "versions.back" };
                if button(ui, key) {
                    if st.sure {
                        act = Some(Do::Back(v.file.clone()));
                    }
                    st.sure = !st.sure;
                }
                if button(ui, "versions.delete") {
                    if let Some(p) = &path {
                        delete(p, &v.file);
                    }
                    st.picked = None;
                    forget();
                }
            } else {
                for key in ["versions.open", "versions.compare", "versions.back", "versions.delete"] {
                    button(ui, key);
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut st.note).hint_text(tr("versions.note")).desired_width(230.0),
            )
            .rich_tip(keyed("versions.note"));
            if ui
                .add_enabled(path.is_some(), crate::ui::btn_icons::Ib::new("versions.keep"))
                .rich_tip(keyed("versions.keep"))
                .clicked()
            {
                st.message = match app.keep_version_now(&st.note) {
                    Ok(true) => tr("versions.kept"),
                    Ok(false) => tr("versions.same"),
                    Err(e) => e,
                };
                st.note.clear();
                forget();
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("versions.most"));
            if ui
                .add(NumField::new(&mut app.settings.backup.versions).range(0..=500).speed(1.0))
                .rich_tip(keyed("versions.most"))
                .changed()
            {
                app.settings.save();
            }
        });
        if !st.message.is_empty() {
            ui.label(st.message.clone());
        }
        ui.add_space(6.0);
        if ui.ibutton("dialog.close").rich_tip(keyed("dialog.close")).clicked() {
            *close = true;
        }
    });
    let done = match act {
        None => return,
        Some(Do::Open(file, when)) => app.open_version(&file, &when),
        Some(Do::Back(file)) => app.go_back_to_version(&file),
        Some(Do::Compare(file, when)) => match path.as_deref().and_then(folder_of) {
            Some(dir) => crate::read_any::read(&dir.join(file)).map(|doc| app.compare_with(doc, when)),
            None => Ok(()),
        },
    };
    forget();
    match done {
        Ok(()) => *close = true,
        Err(e) => st.message = e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::ShapeKind;

    fn count(app: &App) -> usize {
        app.doc().pages.iter().flat_map(|p| &p.layers).map(|l| l.shapes.len()).sum()
    }

    #[test]
    fn saves_are_kept_and_any_can_come_back() {
        let dir = std::env::temp_dir().join(format!("cd_versions_{}", std::process::id()));
        crate::files::create_dir_all(&dir).expect("folder");
        for name in ["a.tdraw", "a.cdr"] {
            let path = dir.join(name);
            let _ = std::fs::remove_dir_all(folder_of(&path).expect("folder"));
            let mut app = App::headless();
            app.settings.backup.versions = 3;
            for i in 0..5 {
                let x = f64::from(i) * 12.0;
                app.new_shape(ShapeKind::Rect { rect: Rect::new(x, 0.0, x + 10.0, 10.0), radius: 0.0, corners: None });
                app.save_to(path.clone());
            }
            let h = history(&path);
            assert_eq!(h.versions.len(), 3, "{name}: only the newest stay");
            assert_eq!(app.keep_version_now("noted"), Ok(true));
            assert_eq!(app.keep_version_now("noted"), Ok(false), "the same twice");
            let first = h.versions[0].file.clone();
            let tabs = app.docs.len();
            app.go_back_to_version(&first).expect("back");
            assert_eq!(count(&app), 3, "{name}");
            assert_eq!((app.docs.len(), app.file.clone()), (tabs, Some(path.clone())));
            assert!(!app.engine.is_dirty());
            assert_eq!(crate::read_any::read(&path).expect("file").pages[0].layers.iter().map(|l| l.shapes.len()).sum::<usize>(), 3);
            assert!(history(&path).versions.iter().any(|v| v.note == "noted" || !v.note.is_empty()));
            app.open_version(&first, "then").expect("opened");
            assert_eq!((app.docs.len(), app.file.clone()), (tabs + 1, None));
            let _ = std::fs::remove_dir_all(folder_of(&path).expect("folder"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
