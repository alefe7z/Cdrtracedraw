//! Files for the running window. CD Draw opens no port, not even on this
//! computer (AGENTS.md, "Offline only"), so every start is a window of
//! its own and a start never hands its files to another one. What is kept
//! is the window's inbox: the files of the command line after the first
//! and those the system asks the window to open (macOS sends them as an
//! event), which [`open_handed_over`] opens in tabs of their own between
//! frames, the window brought up for them first
//! ([`bring_up_for_handed_over`]).

use crate::app::App;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

/// The files of a start's arguments (every one not starting with `--`),
/// absolute, so that another process finds them.
pub fn file_args(args: &[String]) -> Vec<PathBuf> {
    args.iter()
        .filter(|a| !a.starts_with("--"))
        .map(|a| {
            let p = PathBuf::from(a);
            std::fs::canonicalize(&p)
                .or_else(|_| std::path::absolute(&p))
                .unwrap_or(p)
        })
        .collect()
}

/// Files the system asked the running window to open (macOS sends them
/// as an event, not on the command line, #646): into the window's inbox,
/// and the window woken to open them (when it exists; the first frame
/// reads the inbox anyway). They are kept too, for a start with another
/// renderer (see [`with_files_opened_by_system`]).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn deliver_opened(
    inbox: &Sender<Vec<PathBuf>>,
    wake: Option<&egui::Context>,
    files: Vec<PathBuf>,
) {
    if files.is_empty() {
        return;
    }
    if let Ok(mut kept) = OPENED_BY_SYSTEM.lock() {
        kept.extend(files.iter().cloned());
    }
    let _ = inbox.send(files);
    if let Some(ctx) = wake {
        ctx.request_repaint();
    }
}

/// The files the system asked this start to open (macOS), which a start
/// with another renderer must open in its stead: they never were on the
/// command line.
static OPENED_BY_SYSTEM: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// `args` with the files the system asked this start to open after them,
/// for a start that takes this one's place (`gpu::restart_with`, the
/// renderer watch): a window that failed to open, or came back black,
/// had them in its inbox only.
pub fn with_files_opened_by_system(args: &[String]) -> Vec<String> {
    let files = OPENED_BY_SYSTEM
        .lock()
        .map(|f| f.clone())
        .unwrap_or_default();
    with_files(args, &files)
}

/// `args` with `files` after them, each once.
fn with_files(args: &[String], files: &[PathBuf]) -> Vec<String> {
    let mut out = args.to_vec();
    for f in files {
        let f = f.to_string_lossy().into_owned();
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// The files later starts handed over: the channel they arrive on, and
/// the one they wait on until [`open_handed_over`] opens them.
pub struct Inbox {
    arriving: Receiver<Vec<PathBuf>>,
    waiting: (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>),
    /// Files came in this frame: they are opened from the next one on.
    fresh: bool,
}

impl Inbox {
    pub fn new(arriving: Receiver<Vec<PathBuf>>) -> Self {
        Inbox {
            arriving,
            waiting: std::sync::mpsc::channel(),
            fresh: false,
        }
    }
}

/// Bring the window up for files later starts handed over: restored when
/// it was minimized, focused and its taskbar button lit, before any of
/// them is read. The files wait for [`take_handed_over`] to open them.
///
/// This runs from the app's logic, which the window runs while it is
/// minimized too: a minimized window draws nothing, so it runs no ui at
/// all, and when this ran with the ui the files waited, unread and the
/// window down, until the user restored it from the taskbar (#2129). True
/// when files arrived.
pub fn bring_up_for_handed_over(ctx: &egui::Context, inbox: &mut Inbox) -> bool {
    let mut arrived = false;
    while let Ok(files) = inbox.arriving.try_recv() {
        arrived |= inbox.waiting.0.send(files).is_ok();
    }
    if arrived {
        inbox.fresh = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
            egui::UserAttentionType::Informational,
        ));
    }
    arrived
}

/// Bring the window up for the files later starts handed over
/// ([`bring_up_for_handed_over`]), then open them with
/// [`open_handed_over`]. The window comes up in the frame the files
/// arrive, whatever it shows (a question too: it is what the files wait
/// for), and before the files are read: a large drawing takes a while, and
/// Windows takes the right to come to the front back at the user's next
/// click or key (#2129). The files are opened from the next frame on. True
/// when files arrived or were opened (another frame is wanted).
pub fn take_handed_over(app: &mut App, ctx: &egui::Context, inbox: &mut Inbox) -> bool {
    bring_up_for_handed_over(ctx, inbox);
    if std::mem::take(&mut inbox.fresh) {
        return true;
    }
    open_handed_over(app, ctx, &inbox.waiting.1)
}

/// Open the files later starts handed over, each in a tab of its own (or
/// the tab of a drawing open from it, see `App::open_path`), and bring the
/// window up. Waits while a question or a dialog is up, or the drawings are
/// being closed. True when something was opened.
pub fn open_handed_over(app: &mut App, ctx: &egui::Context, rx: &Receiver<Vec<PathBuf>>) -> bool {
    if app.closing_all || !matches!(app.dialog, crate::ui::dialogs::Dialog::None) {
        return false;
    }
    let mut any = false;
    while let Ok(files) = rx.try_recv() {
        for f in files {
            app.open_path(f);
        }
        any = true;
    }
    if any {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
            egui::UserAttentionType::Informational,
        ));
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tracedraw-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    /// Files are made absolute and flags left out.
    #[test]
    fn file_arguments_are_absolute_and_flags_are_skipped() {
        let args: Vec<String> = ["--no-splash", "a.cdr", "--renderer=gl", "/x/b.tdraw"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let files = file_args(&args);
        assert_eq!(files.len(), 2);
        assert!(files.iter().all(|f| f.is_absolute()), "{files:?}");
        assert!(files[0].ends_with("a.cdr"));
    }
    use std::sync::mpsc::channel;

    /// Files macOS asks the window to open (#646) go to its inbox, and a
    /// start that takes the place (another renderer) gets them on its
    /// command line, each once, after the arguments it had.
    #[test]
    fn files_the_system_opens_reach_the_inbox_and_a_restart() {
        let (tx, rx) = channel();
        deliver_opened(&tx, None, Vec::new());
        assert!(rx.try_recv().is_err());
        let files = vec![PathBuf::from("/Users/a/b c.cdr"), PathBuf::from("/x.tdraw")];
        deliver_opened(&tx, None, files.clone());
        assert_eq!(rx.try_recv().ok(), Some(files.clone()));
        let args: Vec<String> = vec!["--no-splash".into(), "/x.tdraw".into()];
        assert_eq!(
            with_files(&args, &files),
            ["--no-splash", "/x.tdraw", "/Users/a/b c.cdr"]
        );
        let again = with_files_opened_by_system(&args);
        assert!(again.iter().any(|a| a == "/Users/a/b c.cdr"));
        assert_eq!(again.iter().filter(|a| *a == "/x.tdraw").count(), 1);
        assert_eq!(
            file_args(&again),
            [PathBuf::from("/x.tdraw"), PathBuf::from("/Users/a/b c.cdr")]
        );
    }

    /// The viewport commands `ctx` was sent since its last frame.
    fn sent_commands(ctx: &egui::Context) -> Vec<egui::ViewportCommand> {
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
        out.viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.commands.clone())
            .unwrap_or_default()
    }

    /// The window comes up in the frame the files arrive, restored from
    /// the taskbar and focused, before any of them is read and even while
    /// a question is up (#2129); the files open in the frames after it.
    #[test]
    fn the_window_comes_up_when_the_files_arrive_and_before_they_are_read() {
        let dir = temp_dir("instance-raise");
        let path = dir.join("art.tdraw");
        let doc =
            tracedraw_core::Document::new("Art", tracedraw_core::geometry::Size::new(50.0, 50.0));
        std::fs::write(&path, doc.to_json().expect("json")).expect("write");
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let _ = sent_commands(&ctx);
        let tabs = app.docs.len();
        let (tx, rx) = channel();
        let mut inbox = Inbox::new(rx);
        // Nothing came: nothing is asked of the window.
        assert!(!take_handed_over(&mut app, &ctx, &mut inbox));
        assert!(sent_commands(&ctx).is_empty());
        // The files arrive while a question is up.
        app.dialog = crate::ui::dialogs::Dialog::ConfirmResetSettings;
        tx.send(vec![path.clone()]).expect("send");
        assert!(take_handed_over(&mut app, &ctx, &mut inbox));
        assert_eq!(app.docs.len(), tabs, "not read yet");
        let sent = sent_commands(&ctx);
        let restore = sent
            .iter()
            .position(|c| *c == egui::ViewportCommand::Minimized(false))
            .expect("restored when minimized");
        let focus = sent
            .iter()
            .position(|c| *c == egui::ViewportCommand::Focus)
            .expect("brought to the front");
        assert!(restore < focus, "restored first: {sent:?}");
        // The question keeps the file waiting; the window is not asked
        // to come up over and over.
        assert!(!take_handed_over(&mut app, &ctx, &mut inbox));
        assert_eq!(app.docs.len(), tabs);
        assert!(sent_commands(&ctx).is_empty());
        // The question answered: the file opens.
        app.dialog = crate::ui::dialogs::Dialog::None;
        assert!(take_handed_over(&mut app, &ctx, &mut inbox));
        assert_eq!(app.docs.len(), tabs + 1);
        assert_eq!(app.file.as_deref(), Some(path.as_path()));
        assert!(
            !take_handed_over(&mut app, &ctx, &mut inbox),
            "nothing more"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A minimized window runs the app's logic and no ui: the files that
    /// arrive while it is down bring it up from there, and open once it
    /// is drawn again (#2129, still down on 0.44.0).
    #[test]
    fn a_minimized_window_comes_up_for_the_files_from_its_logic() {
        let dir = temp_dir("instance-minimized");
        let path = dir.join("art.tdraw");
        let doc =
            tracedraw_core::Document::new("Art", tracedraw_core::geometry::Size::new(50.0, 50.0));
        std::fs::write(&path, doc.to_json().expect("json")).expect("write");
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let _ = sent_commands(&ctx);
        let tabs = app.docs.len();
        let (tx, rx) = channel();
        let mut inbox = Inbox::new(rx);
        let down = egui::RawInput::default();
        let logic = |ctx: &egui::Context, inbox: &mut Inbox| {
            let mut arrived = false;
            let out = ctx.run_logic(&down, |ctx| {
                arrived = bring_up_for_handed_over(ctx, inbox);
            });
            let sent = out
                .viewport_commands
                .get(&egui::ViewportId::ROOT)
                .cloned()
                .unwrap_or_default();
            (arrived, sent)
        };
        // Nothing came: the window is left down.
        let (arrived, sent) = logic(&ctx, &mut inbox);
        assert!(!arrived);
        assert!(sent.is_empty(), "{sent:?}");
        // The files arrive: the window is restored and brought forward
        // with no ui pass.
        tx.send(vec![path.clone()]).expect("send");
        let (arrived, sent) = logic(&ctx, &mut inbox);
        assert!(arrived);
        let restore = sent
            .iter()
            .position(|c| *c == egui::ViewportCommand::Minimized(false))
            .expect("restored");
        let focus = sent
            .iter()
            .position(|c| *c == egui::ViewportCommand::Focus)
            .expect("brought to the front");
        assert!(restore < focus, "{sent:?}");
        assert_eq!(app.docs.len(), tabs, "not read while down");
        // Drawn again: the first frame shows the window, the next opens
        // the file, and the window is not asked to come up twice for it.
        assert!(take_handed_over(&mut app, &ctx, &mut inbox));
        assert_eq!(app.docs.len(), tabs);
        assert!(take_handed_over(&mut app, &ctx, &mut inbox));
        assert_eq!(app.docs.len(), tabs + 1);
        assert_eq!(app.file.as_deref(), Some(path.as_path()));
        let (arrived, _) = logic(&ctx, &mut inbox);
        assert!(!arrived);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A handed-over file opens in a tab of its own once no dialog is up.
    #[test]
    fn a_handed_over_file_opens_in_a_tab_once_no_question_is_up() {
        let dir = temp_dir("instance-open");
        let path = dir.join("art.tdraw");
        let doc =
            tracedraw_core::Document::new("Art", tracedraw_core::geometry::Size::new(50.0, 50.0));
        std::fs::write(&path, doc.to_json().expect("json")).expect("write");
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let tabs = app.docs.len();
        let (tx, rx) = channel();
        tx.send(vec![path.clone()]).expect("send");
        app.dialog = crate::ui::dialogs::Dialog::ConfirmResetSettings;
        assert!(
            !open_handed_over(&mut app, &ctx, &rx),
            "waits for the question"
        );
        app.dialog = crate::ui::dialogs::Dialog::None;
        assert!(open_handed_over(&mut app, &ctx, &rx));
        assert_eq!(app.docs.len(), tabs + 1);
        assert_eq!(app.file.as_deref(), Some(path.as_path()));
        assert!(!open_handed_over(&mut app, &ctx, &rx), "nothing more");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The Linux launcher gives every file selected to one start.
    #[test]
    fn the_linux_launcher_starts_once_for_several_files() {
        let desktop = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/linux/tracedraw.desktop"),
        )
        .expect("desktop file");
        assert!(desktop.contains("Exec=tracedraw %F"), "{desktop}");
    }
}
