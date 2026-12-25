//! File > Convert Several Files: many drawings (`.cdr`, PDF, SVG, ...)
//! read one after the other and written in another format, or in another
//! `.cdr` version, on a thread of their own. No file is ever replaced:
//! a name taken gets a number.

use crate::app::App;
use crate::export::ExportWork;
use crate::i18n::{tr, trf};
use crate::ui::btn_icons::IconUi as _;
use crate::ui::dialogs::{window, Dialog, ExportState, EXPORT_FORMATS};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

/// The formats offered, by extension; `cdr` and `tdraw` besides those of
/// File > Export.
const FORMATS: [&str; 14] = [
    "pdf", "svg", "png", "jpg", "cdr", "tdraw", "eps", "ai", "dxf", "plt", "tif", "webp", "emf", "psd",
];

const FOLDER: &str = "batch-convert-folder";

/// The dialog's settings, kept for the next time it opens.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub files: Vec<PathBuf>,
    /// The folder written to; empty for each file's own.
    pub folder: String,
    pub format: usize,
    pub cdr_version: u16,
    pub dpi: f64,
    pub text_as_curves: bool,
    pub transparent: bool,
}

impl Default for Batch {
    fn default() -> Self {
        Batch {
            files: Vec::new(),
            folder: String::new(),
            format: 0,
            cdr_version: tracedraw_cdr::write::DEFAULT_VERSION,
            dpi: 300.0,
            text_as_curves: false,
            transparent: true,
        }
    }
}

impl Batch {
    fn ext(&self) -> &'static str {
        FORMATS.get(self.format).copied().unwrap_or("pdf")
    }

    fn takes_dpi(&self) -> bool {
        matches!(self.ext(), "png" | "jpg" | "tif" | "webp" | "psd")
    }

    fn add(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if crate::read_any::EXTENSIONS.contains(&ext.as_str()) && !self.files.contains(&p) {
                self.files.push(p);
            }
        }
    }
}

/// What came of one file.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub file: PathBuf,
    /// Where it went, or why it did not.
    pub result: Result<PathBuf, String>,
}

/// A conversion under way, or over.
pub struct Job {
    total: usize,
    done: Vec<Done>,
    rx: Receiver<Done>,
    cancel: Arc<AtomicBool>,
    over: bool,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// The colour profiles of the program, for the files that carry one.
#[derive(Clone, Default)]
struct Profiles {
    cmyk: Option<Vec<u8>>,
}

fn convert(file: &Path, st: &Batch, profiles: &Profiles) -> Result<PathBuf, String> {
    let doc = crate::read_any::read(file)?;
    let stem = file.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let folder = match st.folder.trim() {
        "" => file.parent().map(Path::to_path_buf).unwrap_or_default(),
        f => PathBuf::from(f),
    };
    let ext = st.ext();
    let target = folder.join(format!("{stem}.{ext}"));
    let unique = |bytes: Vec<u8>| crate::files::write_unique(&target, bytes).map_err(|e| e.to_string());
    match ext {
        "cdr" => {
            let doc = tracedraw_io::for_output(&doc);
            let previews = crate::app::cdr_previews(&doc);
            unique(tracedraw_cdr::write::document_to_cdr_version_with(&doc, st.cdr_version, &previews))
        }
        "tdraw" => {
            let mut bytes = Vec::new();
            let doc = tracedraw_text::fonts().with_carried_fonts(&doc);
            crate::thumbnails::write_saved(&doc, &mut bytes, tracedraw_core::document::TDRAW_FORMAT_VERSION)
                .map_err(|e| e.to_string())?;
            unique(bytes)
        }
        _ => {
            let format = EXPORT_FORMATS.iter().position(|f| f.1 == ext).unwrap_or(0);
            let options = ExportState {
                format,
                dpi: st.dpi,
                all_pages: true,
                text_as_curves: st.text_as_curves,
                transparent: st.transparent,
                ..ExportState::default()
            };
            ExportWork::of_document(doc, &target, &options, profiles.cmyk.clone())
                .run_listing(&AtomicUsize::new(0))?
                .into_iter()
                .next()
                .ok_or_else(|| tr("batch_convert.no_pages"))
        }
    }
}

impl Job {
    fn start(st: Batch, profiles: Profiles) -> Job {
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let total = st.files.len();
        let stop = cancel.clone();
        std::thread::spawn(move || {
            for file in &st.files {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                // A file that brings a reader down fails alone.
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| convert(file, &st, &profiles)))
                    .unwrap_or_else(|_| Err(tr("batch_convert.unreadable")));
                if tx.send(Done { file: file.clone(), result }).is_err() {
                    return;
                }
            }
        });
        Job { total, done: Vec::new(), rx, cancel, over: false }
    }

    fn poll(&mut self) {
        loop {
            match self.rx.try_recv() {
                Ok(d) => self.done.push(d),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.over = true;
                    break;
                }
            }
        }
        self.over |= self.done.len() >= self.total;
    }

    fn failed(&self) -> usize {
        self.done.iter().filter(|d| d.result.is_err()).count()
    }
}

impl App {
    pub fn open_batch_convert(&mut self) {
        self.more.batch_job = None;
        let mut st = self.more.batch.clone();
        st.files.clear();
        self.dialog = Dialog::BatchConvert(Box::new(st));
    }

    fn start_batch(&mut self, st: &Batch) {
        self.more.batch = st.clone();
        self.more.batch.files.clear();
        let profiles = Profiles { cmyk: self.settings_cmyk_profile().map(|p| p.data.to_vec()) };
        self.more.batch_job = Some(Job::start(st.clone(), profiles));
    }
}

/// Whether a file name in the list is cut short.
fn file_label(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Batch, close: &mut bool) {
    if let Some(dir) = crate::files::take_picked(FOLDER) {
        st.folder = dir.display().to_string();
    }
    if let Some(more) = app.more.batch_added.take() {
        st.add(more);
    }
    if let Some(job) = app.more.batch_job.as_mut() {
        job.poll();
        if !job.over {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }
    }
    let busy = app.more.batch_job.as_ref().is_some_and(|j| !j.over);
    let token = match crate::files::FolderUse::ExportAssets.action() {
        crate::files::FolderAction::PickFolder(t) => Some(t),
        _ => None,
    };
    let title = tr("menu.file.batch_convert");
    window(ctx, title.trim_end_matches('.').to_string()).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal(|ui| {
                if ui.ibutton("batch_convert.add").rich_tip(keyed("batch_convert.add")).clicked() {
                    crate::files::Dialog::new()
                        .add_filter(tr("file.drawings"), crate::read_any::EXTENSIONS)
                        .pick_files(app, |app, paths| app.more.batch_added = Some(paths));
                }
                if ui.ibutton("batch_convert.add_folder").rich_tip(keyed("batch_convert.add_folder")).clicked() {
                    if let Some(t) = token.clone() {
                        crate::files::pick_folder_with(t, None, |app, dir| {
                            let mut all = crate::files::list_dir(&dir);
                            all.sort();
                            app.more.batch_added = Some(all);
                        });
                    }
                }
                let some = !st.files.is_empty();
                if ui
                    .add_enabled(some, crate::ui::btn_icons::Ib::new("batch_convert.clear"))
                    .rich_tip(keyed("batch_convert.clear"))
                    .clicked()
                {
                    st.files.clear();
                    app.more.batch_job = None;
                }
            });
            let mut remove = None;
            let results: std::collections::HashMap<PathBuf, Result<PathBuf, String>> = app
                .more
                .batch_job
                .iter()
                .flat_map(|j| j.done.iter().map(|d| (d.file.clone(), d.result.clone())))
                .collect();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(180.0).auto_shrink([false, false]).show(ui, |ui| {
                    if st.files.is_empty() {
                        ui.weak(tr("batch_convert.none"));
                    }
                    for (i, f) in st.files.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.small_button("×").rich_tip(keyed("batch_convert.remove")).clicked() {
                                remove = Some(i);
                            }
                            let (mark, tip) = match results.get(f) {
                                None => ("", f.display().to_string()),
                                Some(Ok(p)) => ("✔ ", p.display().to_string()),
                                Some(Err(e)) => ("✖ ", e.clone()),
                            };
                            ui.add(egui::Label::new(format!("{mark}{}", file_label(f))).truncate()).rich_tip(tip);
                        });
                    }
                });
            });
            if let Some(i) = remove {
                st.files.remove(i);
            }
            ui.add_space(4.0);
            egui::Grid::new("batch_convert").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label(tr("batch_convert.format"));
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("batch_convert_format")
                        .selected_text(st.ext().to_uppercase())
                        .show_ui(ui, |ui| {
                            for (i, f) in FORMATS.iter().enumerate() {
                                ui.selectable_value(&mut st.format, i, f.to_uppercase());
                            }
                        })
                        .response
                        .rich_tip(keyed("batch_convert.format"));
                    if st.ext() == "cdr" {
                        egui::ComboBox::from_id_salt("batch_convert_version")
                            .selected_text(crate::ui::save_as::version_label(st.cdr_version))
                            .show_ui(ui, |ui| {
                                for v in tracedraw_cdr::write::versions().rev() {
                                    ui.selectable_value(&mut st.cdr_version, v, crate::ui::save_as::version_label(v));
                                }
                            })
                            .response
                            .rich_tip(keyed("batch_convert.version"));
                    }
                    if st.takes_dpi() {
                        ui.add(NumField::new(&mut st.dpi).range(10.0..=2400.0).speed(10.0).suffix(" dpi"))
                            .rich_tip(keyed("batch_convert.dpi"));
                    }
                });
                ui.end_row();
                ui.label(tr("batch_convert.folder"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut st.folder)
                            .hint_text(tr("batch_convert.same_folder"))
                            .desired_width(250.0),
                    )
                    .rich_tip(keyed("batch_convert.folder"));
                    if ui.add_enabled(token.is_some(), crate::ui::btn_icons::Ib::new("publish.browse"))
                        .rich_tip(keyed("batch_convert.folder"))
                        .clicked() {
                        if let Some(t) = token.clone() {
                            crate::files::pick_folder_into(t, None, FOLDER);
                        }
                    }
                });
                ui.end_row();
            });
            if st.ext() == "pdf" {
                ui.checkbox(&mut st.text_as_curves, tr("batch_convert.curves")).rich_tip(keyed("batch_convert.curves"));
            }
            if matches!(st.ext(), "png" | "webp" | "tif") {
                ui.checkbox(&mut st.transparent, tr("batch_convert.transparent"))
                    .rich_tip(keyed("batch_convert.transparent"));
            }
        });
        if let Some(j) = &app.more.batch_job {
            ui.add_space(4.0);
            let part = j.done.len() as f32 / j.total.max(1) as f32;
            ui.add(egui::ProgressBar::new(part).text(format!("{} / {}", j.done.len(), j.total)));
            if j.over {
                let failed = j.failed();
                ui.label(trf(
                    "batch_convert.done",
                    &[("n", &(j.done.len() - failed).to_string()), ("failed", &failed.to_string())],
                ));
            }
        }
        ui.add_space(6.0);
        let mut start = false;
        ui.horizontal(|ui| {
            start = ui
                .add_enabled(!busy && !st.files.is_empty(), crate::ui::btn_icons::Ib::new("batch_convert.start"))
                .rich_tip(keyed("batch_convert.start"))
                .clicked();
            let key = if busy { "batch_convert.stop" } else { "dialog.close" };
            if ui.button(tr(key)).rich_tip(keyed(key)).clicked() {
                if busy {
                    app.more.batch_job = None;
                } else {
                    *close = true;
                }
            }
        });
        if start {
            app.start_batch(st);
        }
    });
    if *close {
        app.more.batch_job = None;
        let mut kept = st.clone();
        kept.files.clear();
        app.more.batch = kept;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_converted_and_none_is_replaced() {
        let dir = std::env::temp_dir().join(format!("cd_batch_convert_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::files::create_dir_all(&dir).expect("folder");
        let mut app = App::headless();
        app.new_shape(tracedraw_core::ShapeKind::Rect {
            rect: tracedraw_core::geometry::Rect::new(10.0, 10.0, 60.0, 40.0),
            radius: 0.0,
            corners: None,
        })
        .expect("rect");
        let a = dir.join("art.cdr");
        crate::files::write(&a, tracedraw_cdr::write::document_to_cdr(app.doc())).expect("cdr");
        let bad = dir.join("bad.cdr");
        crate::files::write(&bad, b"nothing".to_vec()).expect("bad");
        let before = crate::files::read(&a).expect("there");
        for (format, ext) in FORMATS.iter().enumerate() {
            let st = Batch { files: vec![a.clone(), bad.clone()], format, cdr_version: 17, dpi: 72.0, ..Default::default() };
            let mut job = Job::start(st, Profiles::default());
            while !job.over {
                job.poll();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(job.done.len(), 2, "{ext}");
            assert_eq!(job.failed(), 1, "{ext}: {:?}", job.done);
            let out = job.done[0].result.clone().expect("written");
            assert!(crate::files::exists(&out) && out != a, "{ext}: {}", out.display());
            assert_eq!(out.extension().and_then(|e| e.to_str()), Some(*ext));
        }
        assert_eq!(crate::files::read(&a).expect("there"), before, "the original stays");
        let old = dir.join("art (2).cdr");
        let (_, report) = tracedraw_cdr::open(if crate::files::exists(&old) { old } else { dir.join("art-2.cdr") }).expect("opens");
        assert!(report.version.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
