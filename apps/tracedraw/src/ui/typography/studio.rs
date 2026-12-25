//! Independent font drafts. Geometry is copied, never linked to mutable document IDs.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Glyph {
    #[serde(serialize_with = "emit_path", deserialize_with = "parse_path")]
    path: Arc<str>,
    bounds: [f64; 4],
    height: i32,
    baseline: i32,
    left: i32,
    right: i32,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Project {
    family: String,
    author: String,
    license: String,
    kern: String,
    liga: String,
    glyphs: BTreeMap<char, Glyph>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            family: "CD Studio".into(),
            author: String::new(),
            license: String::new(),
            kern: String::new(),
            liga: String::new(),
            glyphs: BTreeMap::new(),
        }
    }
}
const LIMIT: usize = 8 * 1024 * 1024;
fn emit_path<S: serde::Serializer>(value: &Arc<str>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(value)
}
fn parse_path<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Arc<str>, D::Error> {
    String::deserialize(d).map(Into::into)
}
fn glyph(p: BezPath) -> Option<Glyph> {
    let b = p.bounding_box();
    let mut open = false;
    for el in p.elements() {
        match el {
            kurbo::PathEl::MoveTo(_) if !open => open = true,
            kurbo::PathEl::ClosePath if open => open = false,
            kurbo::PathEl::MoveTo(_) | kurbo::PathEl::ClosePath => return None,
            _ if !open => return None,
            _ => {}
        }
    }
    if open
        || !p.is_finite()
        || !(0.000001..=1e6).contains(&b.height())
        || !(0.000001..=1e6).contains(&b.width())
    {
        return None;
    }
    Some(Glyph {
        path: p.to_svg().into(),
        bounds: [b.x0, b.y0, b.width(), b.height()],
        height: 700,
        baseline: 0,
        left: 50,
        right: 50,
    })
}
fn supported(s: &Shape) -> bool {
    match &s.kind {
        ShapeKind::Group { children } => children.iter().all(supported),
        ShapeKind::Rect { .. }
        | ShapeKind::Ellipse { .. }
        | ShapeKind::Polygon { .. }
        | ShapeKind::Path { closed: true, .. } => true,
        _ => false,
    }
}
fn assign(p: &mut Project, letters: &str, mut paths: Vec<BezPath>) -> Option<()> {
    if letters.is_empty() || letters.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    if letters.chars().count() == 1 {
        let mut merged = BezPath::new();
        for path in paths {
            merged.extend(path)
        }
        paths = vec![merged];
    }
    if paths.len() != letters.chars().count() {
        return None;
    }
    paths.sort_by(|a, b| a.bounding_box().x0.total_cmp(&b.bounding_box().x0));
    let mut batch = BTreeMap::new();
    for (c, path) in letters.chars().zip(paths) {
        let mut g = glyph(path)?;
        if let Some(old) = p.glyphs.get(&c) {
            g = Glyph {
                path: g.path,
                bounds: g.bounds,
                ..old.clone()
            }
        }
        if batch.insert(c, g).is_some() {
            return None;
        }
    }
    if batch
        .values()
        .chain(p.glyphs.values())
        .map(|g| g.path.len())
        .sum::<usize>()
        > LIMIT
    {
        return None;
    }
    p.glyphs.extend(batch);
    Some(())
}
fn read(bytes: &[u8]) -> Option<Project> {
    if bytes.len() > LIMIT {
        return None;
    }
    let mut p: Project = serde_json::from_slice(bytes).ok()?;
    for (c, g) in &mut p.glyphs {
        if c.is_control()
            || c.is_whitespace()
            || !(1..=4000).contains(&g.height)
            || g.baseline.unsigned_abs() > 2000
            || g.left.unsigned_abs() > 2000
            || g.right.unsigned_abs() > 2000
        {
            return None;
        }
        let clean = glyph(BezPath::from_svg(&g.path).ok()?)?;
        g.path = clean.path;
        g.bounds = clean.bounds;
    }
    Some(p)
}
#[derive(Default, Clone)]
struct State {
    project: Arc<Project>,
    letters: String,
    format: usize,
    undo: Vec<Arc<Project>>,
    redo: Vec<Arc<Project>>,
    error: bool,
    preview: Option<(Arc<str>, TextureHandle)>,
}
fn field(ui: &mut egui::Ui, k: &str, v: &mut String) {
    ui.label(tr(k));
    ui.add(
        egui::TextEdit::singleline(v)
            .desired_width(160.)
            .char_limit(512),
    );
}
pub(super) fn panel(app: &mut App, ui: &mut egui::Ui, w: &mut Hub) {
    let id = Id::new("font-studio-draft");
    let ctx = ui.ctx().clone();
    let mut s = ctx
        .data_mut(|d| d.remove_temp::<State>(id))
        .unwrap_or_default();
    let mut before = s.project.clone();
    if let Some(result) = ctx.data_mut(|d| d.remove_temp::<Option<Project>>(id.with("open"))) {
        if let Some(p) = result {
            s.project = Arc::new(p);
            s.error = false
        } else {
            s.error = true
        }
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("fs.new")).clicked() {
            s.project = Arc::default();
            s.letters.clear()
        }
        if ui.button(tr("fs.load")).clicked() {
            let context = ctx.clone();
            crate::files::Dialog::new()
                .add_filter("CD Font", &["cdfont"])
                .pick_file(app, move |_, path| {
                    let p = std::fs::metadata(&path)
                        .ok()
                        .filter(|m| m.len() <= LIMIT as u64)
                        .and_then(|_| crate::files::read(&path).ok())
                        .and_then(|b| read(&b));
                    context.data_mut(|d| d.insert_temp(id.with("open"), p));
                    context.request_repaint();
                });
        }
        if ui.button(tr("fs.save")).clicked() {
            if let Some(data) = serde_json::to_vec(s.project.as_ref())
                .ok()
                .filter(|v| v.len() <= LIMIT)
            {
                crate::files::Dialog::new()
                    .add_filter("CD Font", &["cdfont"])
                    .set_file_name("Studio.cdfont")
                    .save_bytes(app, data);
            } else {
                s.error = true
            }
        }
        if ui
            .add_enabled(!s.undo.is_empty(), egui::Button::new("↶"))
            .clicked()
        {
            if let Some(p) = s.undo.pop() {
                s.redo.push(s.project.clone());
                s.project = p;
                before = s.project.clone()
            }
        }
        if ui
            .add_enabled(!s.redo.is_empty(), egui::Button::new("↷"))
            .clicked()
        {
            if let Some(p) = s.redo.pop() {
                s.undo.push(s.project.clone());
                s.project = p;
                before = s.project.clone()
            }
        }
    });
    ui.separator();
    let p = Arc::make_mut(&mut s.project);
    ui.horizontal_wrapped(|ui| {
        field(ui, "type.family", &mut p.family);
        field(ui, "fs.author", &mut p.author);
    });
    ui.horizontal(|ui| {
        field(ui, "fs.license", &mut p.license);
    });
    ui.label(tr("fs.hint"));
    ui.horizontal(|ui| {
        field(ui, "fs.chars", &mut s.letters);
        if ui
            .add_enabled(
                app.has_document() && !app.selection.is_empty(),
                egui::Button::new(tr("fs.assign")),
            )
            .clicked()
        {
            let paths = app
                .selection
                .iter()
                .map(|&id| {
                    app.doc()
                        .shape_on_page(id)
                        .filter(supported)
                        .map(|a| a.page_path())
                })
                .collect::<Option<Vec<_>>>();
            s.error = paths.and_then(|v| assign(p, &s.letters, v)).is_none();
        }
        ui.label(format!("{}  /  1000 UPM", p.glyphs.len()));
    });
    if s.error {
        ui.colored_label(ui.visuals().error_fg_color, tr("fs.error"));
    }
    egui::ScrollArea::vertical()
        .id_salt("studio-grid")
        .max_height(82.)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for c in p.glyphs.keys() {
                    if ui
                        .selectable_label(
                            s.letters == c.to_string(),
                            egui::RichText::new(c.to_string()).size(20.),
                        )
                        .on_hover_text(format!("U+{:04X}", *c as u32))
                        .clicked()
                    {
                        s.letters = c.to_string()
                    }
                }
            });
        });
    if let Some(c) = s
        .letters
        .parse::<char>()
        .ok()
        .filter(|c| p.glyphs.contains_key(c))
    {
        if let Some(g) = p.glyphs.get_mut(&c) {
            ui.horizontal_wrapped(|ui| {
                for (k, v, min) in [
                    ("fs.height", &mut g.height, 1),
                    ("fs.base", &mut g.baseline, -2000),
                    ("fs.left", &mut g.left, -2000),
                    ("fs.right", &mut g.right, -2000),
                ] {
                    ui.label(tr(k));
                    ui.add(egui::DragValue::new(v).range(min..=if min == 1 { 4000 } else { 2000 }));
                }
            });
            if let Ok(path) = BezPath::from_svg(&g.path) {
                let mut proof = Proof {
                    path,
                    width: 1.,
                    details: vec![],
                    missing: String::new(),
                    empty: 0,
                    metrics: String::new(),
                    tables: String::new(),
                };
                if s.preview.as_ref().is_none_or(|(key, _)| key != &g.path) {
                    proof.path = Affine::scale_non_uniform(1., -1.) * proof.path;
                    s.preview = proof.texture(&ctx).map(|tex| (g.path.clone(), tex));
                    proof.path = Affine::scale_non_uniform(1., -1.) * proof.path;
                }
                if let Some((_, tex)) = &s.preview {
                    ui.image((tex.id(), egui::vec2(455., 101.5)));
                }
                ui.horizontal(|ui| {
                    if ui.button(tr("fs.edit")).clicked() {
                        proof.insert(app, &c.to_string());
                    }
                    if ui.button(tr("fs.remove")).clicked() {
                        p.glyphs.remove(&c);
                    }
                });
            }
        }
    }
    ui.horizontal(|ui| {
        field(ui, "fs.kern", &mut p.kern);
        field(ui, "fs.liga", &mut p.liga);
    });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        let formats = ["ttf", "otf", "woff", "woff2", "sfd"];
        for (i, k) in ["TTF", "OTF", "WOFF", "WOFF2", "FontForge SFD"]
            .iter()
            .enumerate()
        {
            ui.selectable_value(&mut s.format, i, *k);
        }
        for preview in [true, false] {
            if ui
                .add_enabled(
                    !p.glyphs.is_empty() && w.files.job.is_none(),
                    egui::Button::new(tr(if preview { "fs.preview" } else { "type.export" })),
                )
                .clicked()
            {
                let fmt = if preview {
                    "ttf"
                } else {
                    formats.get(s.format).copied().unwrap_or("ttf")
                };
                let job = serde_json::json!({"project":p,"format":fmt});
                if let Ok(bytes) = serde_json::to_vec(&job) {
                    if preview {
                        w.sample.text = p.glyphs.keys().take(256).collect();
                        w.tab = 0;
                    }
                    files::start(
                        w,
                        &ctx,
                        Arc::new(bytes),
                        serde_json::json!({"studio":true}),
                        preview,
                    );
                }
            }
        }
    });
    ui.weak(tr("fs.deps"));
    if before != s.project {
        s.undo.push(before);
        if s.undo.len() > 16 {
            s.undo.remove(0);
        }
        s.redo.clear();
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires desktop Python and FontTools"]
    fn typography_studio_bridge() {
        let mut p = Project::default();
        assign(&mut p, "A", vec![BezPath::from_svg("M0 0H2V3Z").unwrap()]).unwrap();
        let data = serde_json::to_vec(&serde_json::json!({"project":p,"format":"ttf"})).unwrap();
        let bytes = files::convert(&data, &serde_json::json!({"studio":true})).unwrap();
        assert!(Face::parse(&bytes, 0).unwrap().glyph_index('A').is_some());
    }
    #[test]
    fn typography_studio_batch() {
        let a = BezPath::from_svg("M0 0H2V1Z").unwrap();
        let b = BezPath::from_svg("M10 0H14V1Z").unwrap();
        let mut p = Project::default();
        assert!(assign(&mut p, "AB", vec![b.clone(), a.clone()]).is_some());
        assert_eq!(p.glyphs[&'A'].bounds[2], 2.);
        assert!(assign(&mut p, "AA", vec![b.clone(), a.clone()]).is_none());
        assert!(assign(&mut p, "X", vec![a, b]).is_some());
        assert!(assign(&mut p, "Q", vec![BezPath::from_svg("M0 0L1 1").unwrap()]).is_none());
        assert!(read(b"{}").is_none());
        assert!(read(&serde_json::to_vec(&p).unwrap()) == Some(p));
    }
}
