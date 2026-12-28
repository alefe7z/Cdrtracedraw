//! Font files are opened in memory. Python is optional and only used for explicit conversions.
use super::*;
use serde_json::{json, Value};
use std::sync::Mutex;
type Pending = Arc<Mutex<Option<Result<Vec<u8>, String>>>>;
#[derive(Default, Clone)]
pub(super) struct Files {
    pub imported: bool,
    face: usize,
    freeze: bool,
    subset: bool,
    unhint: bool,
    family: String,
    format: usize,
    pub(super) job: Option<(Pending, bool)>,
}
const LIMIT: usize = 64 * 1024 * 1024;
const FORMATS: [&str; 3] = ["sfnt", "woff", "woff2"];
fn pending_id() -> Id {
    Id::new("type-open-source")
}
fn decode(bytes: Arc<Vec<u8>>, index: u32) -> Option<Source> {
    let face = Face::parse(&bytes, index).ok()?;
    let name = face
        .names()
        .into_iter()
        .filter(|n| n.name_id == 1 || n.name_id == 16)
        .find_map(|n| n.to_string())
        .unwrap_or_else(|| "OpenType".into());
    Some(Source { name, bytes, index })
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn convert(data: &[u8], opts: &Value) -> Result<Vec<u8>, String> {
    let bytes = run_worker(data, opts, false)?;
    if opts.get("confirmed_install").and_then(Value::as_bool) == Some(true) {
        let face = Face::parse(&bytes, 0).map_err(|_| "Invalid installation output".to_owned())?;
        if face.number_of_glyphs() == 0 || !bytes.starts_with(&[0, 1, 0, 0]) {
            return Err("Invalid Studio font".into());
        }
        return run_worker(&bytes, &json!({}), true);
    }
    Ok(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_worker(data: &[u8], opts: &Value, installer: bool) -> Result<Vec<u8>, String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let python = std::env::var_os("CD_DRAW_PYTHON")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            if cfg!(windows) {
                "python".into()
            } else {
                "python3".into()
            }
        });
    let mut cmd = Command::new(python);
    let temporary = opts.get("temporary").and_then(Value::as_bool) == Some(true)
        || matches!(opts.get("source").and_then(Value::as_str), Some("ufoz" | "photo"));
    let guard = if installer {
        cmd.arg("-S");
        ""
    } else if temporary {
        concat!("ALLOW_TEMP=True\n",include_str!("../../../../../scripts/typography/worker_guard.py"))
    } else {
        include_str!("../../../../../scripts/typography/worker_guard.py")
    };
    let script = if installer {
        include_str!("../../../../../scripts/typography/install_font.py")
    } else if opts.get("studio").is_some() {
        include_str!("../../../../../scripts/typography/build_family.py")
    } else {
        include_str!("../../../../../scripts/typography/font_io.py")
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .args([
            "-I",
            "-c",
            "import sys; b=sys.stdin.buffer; n=int(b.readline()); exec(compile(b.read(n),'<CD Draw>', 'exec'))",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stdin = child.stdin.take().ok_or("stdin")?;
    use std::{
        io::Read,
        time::{Duration, Instant},
    };
    let stdout = child.stdout.take().ok_or("stdout")?;
    let stderr = child.stderr.take().ok_or("stderr")?;
    std::thread::scope(|scope| {
        let input = scope.spawn(move || {
            writeln!(stdin, "{}", guard.len() + script.len())
                .and_then(|_| stdin.write_all(guard.as_bytes()))
                .and_then(|_| stdin.write_all(script.as_bytes()))
                .and_then(|_| writeln!(stdin, "{opts}"))
                .and_then(|_| stdin.write_all(data))
        });
        let out = scope.spawn(move || {
            let mut buf = Vec::new();
            stdout
                .take(LIMIT as u64 + 1)
                .read_to_end(&mut buf)
                .map(|_| buf)
        });
        let err = scope.spawn(move || {
            let mut buf = Vec::new();
            let _ = stderr.take(65536).read_to_end(&mut buf);
            buf
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(exit)) => break exit,
                Ok(None) if start.elapsed() < Duration::from_secs(180) => {
                    std::thread::sleep(Duration::from_millis(15))
                }
                result => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(result
                        .err()
                        .map(|e| e.to_string())
                        .unwrap_or_else(|| "180 s".to_owned()));
                }
            }
        };
        let bytes = out
            .join()
            .map_err(|_| "stdout")?
            .map_err(|e| e.to_string())?;
        let msg = err.join().map_err(|_| "stderr")?;
        if !status.success() {
            return Err(String::from_utf8_lossy(&msg)
                .chars()
                .rev()
                .take(400)
                .collect::<String>()
                .chars()
                .rev()
                .collect());
        }
        input
            .join()
            .map_err(|_| "stdin")?
            .map_err(|e| e.to_string())?;
        if bytes.is_empty() || bytes.len() > LIMIT {
            return Err("64 MiB".into());
        }
        Ok(bytes)
    })
}
#[cfg(target_arch = "wasm32")]
pub(super) fn convert(_: &[u8], _: &Value) -> Result<Vec<u8>, String> {
    Err("Python".into())
}
pub(super) fn start(w: &mut Hub, ctx: &Context, bytes: Arc<Vec<u8>>, opts: Value, import: bool) {
    let result = Pending::default();
    w.files.job = Some((result.clone(), import));
    w.notice.clear();
    let ctx = ctx.clone();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || {
        let value = convert(&bytes, &opts);
        if let Ok(mut job) = result.lock() {
            *job = Some(value);
        }
        ctx.request_repaint();
    });
    #[cfg(target_arch = "wasm32")]
    {
        w.files.job = None;
        w.notice = tr("type.requires");
    }
}
fn load(w: &mut Hub, data: Arc<Vec<u8>>, index: u32) {
    if let Some(src) = decode(data, index) {
        w.sample.axes = src.axes();
        w.src = Arc::new(src);
        w.cache = None;
        w.notice.clear();
        w.files = Files {
            imported: true,
            face: index as usize + 1,
            ..Default::default()
        };
    } else {
        w.notice = tr("type.bad");
    }
}
fn save(app: &mut App, data: Vec<u8>) {
    let ext = match data.get(..4) {
        _ if data.first() == Some(&b'{') => "json",
        Some(b"<?xm") => "ttx",
        Some(b"Spli") => "sfd",
        Some(b"wOFF") => "woff",
        Some(b"wOF2") => "woff2",
        Some(b"OTTO") => "otf",
        Some(b"ttcf") => "ttc",
        _ => "ttf",
    };
    crate::files::Dialog::new()
        .add_filter(ext, &[ext])
        .set_file_name(format!("CD-Export.{ext}"))
        .save_bytes(app, data);
}
pub(super) fn controls(app: &mut App, ui: &mut egui::Ui, w: &mut Hub) {
    let ctx = ui.ctx().clone();
    if let Some((job, import)) = w.files.job.clone() {
        let value = job.lock().ok().and_then(|mut v| v.take());
        if let Some(value) = value {
            w.files.job = None;
            match value {
                Ok(data) if data.starts_with(b"CDED") && !import => {
                    if let Some(text) = data.get(4..).and_then(|v| std::str::from_utf8(v).ok()) {
                        ctx.data_mut(|d| d.insert_temp(Id::new("studio-binary"), text.to_owned()));
                    }
                }
                Ok(data) if data.starts_with(b"CDPT") && !import => {
                    if let Ok(points) =
                        serde_json::from_slice::<Vec<[f64; 2]>>(data.get(4..).unwrap_or_default())
                    {
                        ctx.data_mut(|d| d.insert_temp(Id::new("studio-coordinates"), points));
                    }
                }
                Ok(data) if data.starts_with(b"CDOK") && !import => {
                    w.notice = format!(
                        "{} {}",
                        tr("fs.installed"),
                        String::from_utf8_lossy(data.get(4..).unwrap_or_default())
                    )
                }
                Ok(data) if data.starts_with(b"CDP1") && !import => {
                    studio::receive(&ctx, data.get(4..).unwrap_or_default())
                }
                Ok(data) if import => load(w, Arc::new(data), 0),
                Ok(data) => save(app, data),
                Err(e) => w.notice = format!("{}  {e}", tr("type.requires")),
            }
        }
    }
    let input = ctx.data_mut(|d| {
        let v = d.get_temp::<Result<Arc<Vec<u8>>, String>>(pending_id());
        d.remove::<Result<Arc<Vec<u8>>, String>>(pending_id());
        v
    });
    if let Some(data) = input {
        match data {
            Ok(bytes) if matches!(bytes.get(..4), Some(b"wOFF") | Some(b"wOF2")) => {
                start(w, &ctx, bytes, json!({}), true)
            }
            Ok(bytes) => load(w, bytes, 0),
            Err(e) => w.notice = e,
        }
    }
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(w.files.job.is_none(), crate::ui::btn_icons::Ib::new("type.open"))
            .clicked()
        {
            let context = ctx.clone();
            crate::files::Dialog::new()
                .add_filter(
                    "OpenType / Web",
                    &["ttf", "otf", "ttc", "otc", "woff", "woff2"],
                )
                .pick_file(app, move |_, path| {
                    let data = if std::fs::metadata(&path).is_ok_and(|m| m.len() > LIMIT as u64) {
                        Err("64 MiB".to_owned())
                    } else {
                        crate::files::read(&path)
                            .map_err(|e| e.to_string())
                            .and_then(|b| {
                                if b.len() > LIMIT {
                                    Err("64 MiB".into())
                                } else {
                                    Ok(Arc::new(b))
                                }
                            })
                    };
                    context.data_mut(|d| d.insert_temp(pending_id(), data));
                    context.request_repaint();
                });
        }
        if w.files.imported {
            let count = ttf_parser::fonts_in_collection(&w.src.bytes).unwrap_or(1);
            if count > 1 {
                let mut face = w.files.face;
                ui.label(tr("type.face"));
                if ui
                    .add(egui::DragValue::new(&mut face).range(1..=count as usize))
                    .changed()
                {
                    let bytes = w.src.bytes.clone();
                    load(w, bytes, face.saturating_sub(1) as u32);
                }
            }
            ui.label(tr("type.local"));
        }
        if w.files.job.is_some() {
            ui.spinner();
        }
    });
    if w.tab != 3 {
        return;
    }
    ui.label(tr("type.export_hint"));
    ui.horizontal_wrapped(|ui| {
        for (i, label) in ["TTF / OTF", "WOFF", "WOFF2"].iter().enumerate() {
            ui.selectable_value(&mut w.files.format, i, *label);
        }
    });
    ui.horizontal(|ui| {
        ui.label(tr("type.new_name"));
        ui.add(
            egui::TextEdit::singleline(&mut w.files.family)
                .char_limit(40)
                .hint_text(tr("type.keep")),
        );
    });
    ui.horizontal_wrapped(|ui| {
        if !w.sample.axes.is_empty() {
            ui.checkbox(&mut w.files.freeze, tr("type.freeze"));
        }
        ui.checkbox(&mut w.files.subset, tr("type.subset"));
        ui.checkbox(&mut w.files.unhint, tr("type.unhint"));
    });
    ui.weak(tr("type.rights"));
    if ui
        .add_enabled(w.files.job.is_none(), crate::ui::btn_icons::Ib::new("type.export"))
        .clicked()
    {
        let src = w.src.clone();
        if !w.files.subset
            && !w.files.unhint
            && !w.files.freeze
            && w.files.format == 0
            && w.files.family.trim().is_empty()
            && ttf_parser::fonts_in_collection(&src.bytes).is_none()
        {
            save(app, src.bytes.as_ref().clone());
        } else {
            let axes: std::collections::BTreeMap<_, _> = w
                .sample
                .axes
                .iter()
                .map(|(tag, _, _, _, v)| (tag.to_string(), *v))
                .collect();
            let opts = json!({"format":FORMATS[w.files.format],"index":src.index,"freeze":w.files.freeze,"axes":axes,"subset":w.files.subset.then_some(&w.sample.text),"family":w.files.family,"unhint":w.files.unhint});
            start(w, &ctx, src.bytes.clone(), opts, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_face_is_local_and_invalid_input_keeps_last_good_source() {
        let mut w = Hub::new(FALLBACK, 0).unwrap();
        let bytes = w.src.bytes.clone();
        load(&mut w, bytes.clone(), 0);
        assert!(w.files.imported);
        load(&mut w, Arc::new(vec![0; 12]), 0);
        assert_eq!(w.src.bytes, bytes);
        assert!(decode(bytes, 1).is_none());
    }
    #[test]
    #[ignore = "Optional desktop integration with Python FontTools"]
    fn typography_fonttools() {
        let s = Source::load(FALLBACK).unwrap();
        let web = convert(
            &s.bytes,
            &json!({"format":"woff","subset":"Ab","family":"CD Demo"}),
        )
        .unwrap();
        assert_eq!(web.get(..4), Some(&b"wOFF"[..]));
        let data = convert(&web, &json!({})).unwrap();
        let face = decode(Arc::new(data), 0).unwrap();
        assert_eq!(face.name, "CD Demo");
        let f = Face::parse(&face.bytes, 0).unwrap();
        assert!(f.glyph_index('A').is_some() && f.glyph_index('Z').is_none());
    }

    #[test]
    #[ignore = "Optional variable font file"]
    fn typography_variable() {
        let Ok(file) = std::env::var("TYPE_TEST_VARIABLE") else {
            return;
        };
        let src = decode(Arc::new(std::fs::read(file).unwrap()), 0).unwrap();
        let mut sample = Sample {
            text: "Hamburg".into(),
            axes: src.axes(),
            ..Default::default()
        };
        let old = compose(&src, &sample).unwrap();
        let axis = sample
            .axes
            .iter_mut()
            .find(|a| a.0.to_string() == "wght")
            .unwrap();
        axis.4 = 760.;
        let new = compose(&src, &sample).unwrap();
        assert_ne!(old.path, new.path);
        let frozen = convert(&src.bytes, &json!({"freeze":true,"axes":{"wght":760}})).unwrap();
        let f = Face::parse(&frozen, 0).unwrap();
        assert_eq!(f.weight().to_number(), 760);
        assert_eq!(f.variation_axes().len(), 0);
    }
}
