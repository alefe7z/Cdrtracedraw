//! Independent font drafts. Geometry is copied, never linked to mutable document IDs.
mod board;
mod live;
mod rules;
mod workbench;
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Glyph {
    #[serde(default, skip_serializing_if="BTreeMap::is_empty")]
    anchors: BTreeMap<String,[i16;2]>,
    #[serde(serialize_with = "emit_path", deserialize_with = "parse_path")]
    path: Arc<str>,
    bounds: [f64; 4],
    height: i32,
    baseline: i32,
    left: i32,
    right: i32,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Version(
    String,
    #[serde(serialize_with = "emit_path", deserialize_with = "parse_path")] Arc<str>,
);
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Project {
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    substitutions:Vec<rules::Rule>,
    #[serde(default)]
    auto_layout: bool,
    #[serde(default)]
    features: String,
    #[serde(default)]
    layers: String,
    #[serde(default)]
    tables: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    copyright: String,
    #[serde(default)]
    vendor: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    license_url: String,
    family: String,
    author: String,
    license: String,
    #[serde(default)]
    versions: Vec<Version>,
    #[serde(default)]
    classes: String,
    #[serde(default)]
    alternates: String,
    #[serde(default)]
    hints: String,
    kern: String,
    liga: String,
    #[serde(default)]
    colors: BTreeMap<char, String>,
    glyphs: BTreeMap<char, Glyph>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            substitutions:Vec::new(),
            auto_layout: false,
            features: String::new(),
            layers: String::new(),
            tables: String::new(),
            description: String::new(),
            copyright: String::new(),
            vendor: String::new(),
            url: String::new(),
            license_url: String::new(),
            family: "CD Studio".into(),
            author: String::new(),
            license: String::new(),
            classes: String::new(),
            alternates: String::new(),
            hints: String::new(),
            versions: Vec::new(),
            kern: String::new(),
            liga: String::new(),
            colors: BTreeMap::new(),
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
        anchors: BTreeMap::new(),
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
    if p.glyphs.len() + batch.keys().filter(|c| !p.glyphs.contains_key(*c)).count() > 8192 { return None; }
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
    if !rules::readable(&p) || p.versions.len() > 12 || p.glyphs.len() > 8192 {
        return None;
    }
    for (c, g) in &mut p.glyphs {
        if g.anchors.keys().any(|key| !live::valid_key(*c,key)) || c.is_control()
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
    master: Option<Arc<Project>>,
    input: String,
    output: String,
    label: String,
    reference: Option<(Arc<Source>, Sample)>,
    faces: Vec<(String, TextureHandle)>,
    confirm: bool,
    weight: i32,
    narrow: [Option<Arc<Project>>; 2],
    import_master: u16,
    hint_target: Option<(char, Glyph)>,
    coords: Vec<[f64; 2]>,
    vertical: bool,
    preserve_axes: bool,
    interpolate: bool,
    bundle: bool,
    revisions: Vec<(char, Arc<Project>)>,
    drag_origin: Option<Arc<Project>>,
    binary: BinaryEditor,
    master_back: Vec<(usize, Arc<Project>)>,
    dpi: u32,
    sizes: Vec<(String, TextureHandle)>,
    desk: workbench::Desk,
    thumbs: BTreeMap<char, (Arc<str>, TextureHandle)>,
    error: bool,
    width: i32,
    dual: bool,
    nodes: bool,
    paragraph: String,
    pair: String,
    photo: bool,
    favorites: std::collections::BTreeSet<String>,
    filter: String,
}
// Restore only glyph-local data. Leave family-wide OpenType rules and versions intact.
fn restore_letters(p: &mut Project, snap: &Project, letters: &str) -> bool {
    let keys: std::collections::BTreeSet<_> = letters.chars().collect();
    if keys.is_empty() || !keys.iter().all(|c| snap.glyphs.contains_key(c)) {
        return false;
    }
    let mut next = p.clone();
    for &c in &keys {
        if let Some(g) = snap.glyphs.get(&c) {
            next.glyphs.insert(c, g.clone());
        }
        next.colors.remove(&c);
        if let Some(color) = snap.colors.get(&c) {
            next.colors.insert(c, color.clone());
        }
    }
    let matches = |rule: &&str| {
        rule.split_once('=').is_some_and(|(k, _)| {
            k.chars().count() == 1 && k.starts_with(|c| keys.contains(&c))
        })
    };
    next.hints = p.hints.split_whitespace().filter(|r| !matches(r))
        .chain(snap.hints.split_whitespace().filter(matches))
        .collect::<Vec<_>>().join(" ");
    if next.glyphs.len() > 8192 || !serde_json::to_vec(&next).is_ok_and(|b| b.len() <= LIMIT) {
        return false;
    }
    *p = next;
    true
}

// Render physical pixel samples without the fit-to-window scaling of the large proof.
fn raster_sample(proof: &Proof, pt: u32, dpi: u32) -> Option<tiny_skia::Pixmap> {
    if !(72..=300).contains(&dpi) || !(6..=72).contains(&pt)
        || !proof.path.is_finite() || proof.path.elements().is_empty() {
        return None;
    }
    let b = proof.path.bounding_box();
    let k = f64::from(pt * dpi) / 25.4;
    let width = (b.width() * k).ceil() as u32;
    let height = (b.height() * k).ceil() as u32;
    let mut pix = tiny_skia::Pixmap::new(width.min(2048) + 8, height.min(512) + 8)?;
    let view = Affine::translate((4., 4.)) * Affine::scale_non_uniform(k, -k)
        * Affine::translate((-b.x0, -b.y1));
    let path = tracedraw_render::to_sk_path_in(view, &proof.path)?;
    pix.fill(tiny_skia::Color::WHITE);
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(25, 32, 42, 255);
    pix.fill_path(&path, &paint, tiny_skia::FillRule::Winding,
        tiny_skia::Transform::identity(), None);
    Some(pix)
}

const WORKSPACE_LIMIT: usize = 6 * LIMIT;

#[derive(Default, Clone)]
struct SavedStudio {
    base: Project,
    revisions: Vec<(char, Arc<Project>)>,
    pins: Option<[Option<Arc<Project>>; 3]>,
    dual: bool,
}

fn save_studio(s: &State) -> Option<Vec<u8>> {
    let mut json = serde_json::to_value(s.project.as_ref()).ok()?;
    if serde_json::to_vec(&json).ok()?.len() > LIMIT { return None; }
    let mut history = Vec::new();
    let mut remaining = LIMIT;
    for (c, snapshot) in s.revisions.iter().rev().take(128) {
        let row = serde_json::to_value((c,snapshot.as_ref())).ok()?;
        let len = serde_json::to_vec(&row).ok()?.len();
        if len > remaining { break; }
        remaining -= len;
        history.push(row);
    }
    history.reverse();
    let obj = json.as_object_mut()?;
    obj.insert("glyph_history".into(), serde_json::Value::Array(history));
    if s.bundle {
        let pins = [s.master.as_deref(),s.narrow[0].as_deref(),s.narrow[1].as_deref()];
        for pin in pins.into_iter().flatten() {
            if serde_json::to_vec(pin).ok()?.len() > LIMIT { return None; }
        }
        obj.insert("studio_masters".into(),serde_json::to_value(pins).ok()?);
        obj.insert("studio_dual".into(),s.dual.into());
    }
    serde_json::to_vec(&json).ok().filter(|data| data.len() <= WORKSPACE_LIMIT)
}

fn load_studio(data: &[u8]) -> Option<SavedStudio> {
    if data.len() > WORKSPACE_LIMIT { return None; }
    let mut json: serde_json::Value = serde_json::from_slice(data).ok()?;
    let obj = json.as_object_mut()?;
    let mut result = SavedStudio::default();
    if let Some(history) = obj.remove("glyph_history") {
        let rows = history.as_array()?;
        if rows.len() > 128 { return None; }
        let mut remaining = LIMIT;
        for row in rows {
            remaining = remaining.checked_sub(serde_json::to_vec(row).ok()?.len())?;
            let pair = row.as_array()?;
            let c = pair.first()?.as_str()?.parse::<char>().ok()?;
            let snap = read(&serde_json::to_vec(pair.get(1)?).ok()?)?;
            if snap.glyphs.len()!=1 || !snap.glyphs.contains_key(&c) || !snap.versions.is_empty() {
                return None;
            }
            result.revisions.push((c,Arc::new(snap)));
        }
    }
    if let Some(pins) = obj.remove("studio_masters") {
        let items = pins.as_array()?;
        if items.len()!=3 {return None;}
        let mut slots = [None,None,None];
        for (slot,item) in slots.iter_mut().zip(items) {
            if !item.is_null() {
                *slot = Some(Arc::new(read(&serde_json::to_vec(item).ok()?)?));
            }
        }
        result.pins = Some(slots);
        result.dual = obj.remove("studio_dual").and_then(|x| x.as_bool()).unwrap_or(false);
    }
    result.base = read(&serde_json::to_vec(&json).ok()?)?;
    Some(result)
}

fn open_studio(s: &mut State, saved: SavedStudio) {
    s.desk=workbench::Desk::default();
    s.project = Arc::new(saved.base);
    s.revisions = saved.revisions;
    s.drag_origin = None;
    s.undo.clear();
    s.redo.clear();
    s.master_back.clear();
    s.hint_target = None;
    s.coords.clear();
    s.confirm = false;
    s.error = false;
    s.bundle = saved.pins.is_some();
    if let Some([master,thin,heavy]) = saved.pins {
        s.master = master;
        s.narrow = [thin,heavy];
        s.dual = saved.dual;
    }
}

fn record_changes(history: &mut Vec<(char, Arc<Project>)>, old: &Project, new: &Project) {
    for (&c, glyph) in &old.glyphs {
        if new.glyphs.get(&c) == Some(glyph) && old.colors.get(&c) == new.colors.get(&c)
            && old.hints == new.hints { continue; }
        let rules = |p: &Project| p.hints.split_whitespace()
            .filter(|v| v.split_once('=').is_some_and(|(k,_)| k == c.to_string()))
            .collect::<Vec<_>>().join(" ");
        let hints = rules(old);
        if new.glyphs.get(&c) == Some(glyph) && old.colors.get(&c) == new.colors.get(&c)
            && hints == rules(new) { continue; }
        let mut snap = Project { hints, ..Default::default() };
        snap.glyphs.insert(c,glyph.clone());
        if let Some(color) = old.colors.get(&c) { snap.colors.insert(c,color.clone()); }
        history.push((c,Arc::new(snap)));
        if history.len()>128 { history.remove(0); }
    }
}

#[derive(Clone, Default)]
struct BinaryEditor {
    tag: String,
    mode: usize,
    pending: Option<(Arc<Source>, String, String, bool)>,
    text: String,
    ready: bool,
}
impl BinaryEditor {
    fn ui(&mut self, ui: &mut egui::Ui, w: &mut Hub, letters: &str) {
        let ctx=ui.ctx().clone();
        if let Some(text)=ctx.data_mut(|d|d.remove_temp::<String>(Id::new("studio-binary"))) {
            self.text=text;
            self.ready=true;
        }
        ui.collapsing(tr("adv.binary"), |ui| {
            ui.weak(tr("adv.warning"));
            ui.horizontal_wrapped(|ui| {
                for (i,label) in [tr("adv.hex"),tr("adv.glyph"),"prep".into(),"fpgm".into()].into_iter().enumerate() {
                    ui.selectable_value(&mut self.mode,i,label);
                }
                if self.mode==0 {
                    ui.add(egui::TextEdit::singleline(&mut self.tag).char_limit(4).desired_width(70.).hint_text("OS/2"));
                }
            });
            let tag=match self.mode {
                1=>"glyph",2=>"prep",3=>"fpgm",_=>self.tag.as_str()
            };
            let chars=if self.mode==1 {letters} else {""};
            let valid=if self.mode==1 {chars.chars().count()==1} else {tag.len()==4 && tag.is_ascii()};
            if ui.add_enabled(valid && w.files.job.is_none(),egui::Button::new(tr("adv.read"))).clicked() {
                self.ready=false;
                self.pending=Some((w.src.clone(),tag.into(),chars.into(),self.mode!=0));
                files::start(w,&ctx,w.src.bytes.clone(),serde_json::json!({
                    "studio":true,"source":"expert","index":w.src.index,"tag":tag,"chars":chars,"assembly":self.mode!=0
                }),false);
            }
            let Some((src,key,target,assembly))=&self.pending else {return;};
            if !self.ready || !Arc::ptr_eq(src,&w.src) || key!=tag || target!=chars || *assembly!=(self.mode!=0) {return;}
            ui.label(format!("{} · {key} {target}",src.name));
            egui::ScrollArea::both().id_salt("binary-edit").max_height(224.).show(ui,|ui|{
                ui.add(egui::TextEdit::multiline(&mut self.text).code_editor().desired_width(600.)
                    .char_limit(1048576).desired_rows(8));
            });
            if ui.add_enabled(w.files.job.is_none() && self.text.len()<=1048576,egui::Button::new(tr("adv.copy"))).clicked() {
                let mut payload=(self.text.len() as u32).to_be_bytes().to_vec();
                payload.extend_from_slice(self.text.as_bytes());
                payload.extend_from_slice(&src.bytes);
                files::start(w,&ctx,Arc::new(payload),serde_json::json!({
                    "studio":true,"source":"expert","index":src.index,"tag":key,"chars":target,"assembly":assembly,"write":true
                }),false);
            }
        });
    }
}

fn field(ui: &mut egui::Ui, k: &str, v: &mut String) {
    ui.label(tr(k));
    ui.add(
        egui::TextEdit::singleline(v)
            .desired_width(160.)
            .char_limit(512),
    );
}
pub(super) fn receive(ctx: &Context, bytes: &[u8]) {
    ctx.data_mut(|d| d.insert_temp(Id::new("font-studio-draft").with("open"), read(bytes)));
}
fn miniature(ctx: &Context, g: &Glyph) -> Option<TextureHandle> {
    let path = BezPath::from_svg(&g.path).ok()?;
    let b = path.bounding_box();
    let scale = (72. / b.width()).min(64. / b.height());
    let view = Affine::translate((40., 36.))
        * Affine::scale(scale)
        * Affine::translate(-b.center().to_vec2());
    let sk = tracedraw_render::to_sk_path_in(view, &path)?;
    let mut pix = tiny_skia::Pixmap::new(80, 72)?;
    pix.fill(tiny_skia::Color::WHITE);
    pix.fill_path(
        &sk,
        &tiny_skia::Paint::default(),
        tiny_skia::FillRule::Winding,
        tiny_skia::Transform::identity(),
        None,
    );
    Some(ctx.load_texture(
        "glyph",
        egui::ColorImage::from_rgba_premultiplied([80, 72], pix.data()),
        Default::default(),
    ))
}
fn tool(ui: &mut egui::Ui, action: crate::ui::icons::Action, key: &str, enabled: bool) -> bool {
    let title = tr(key);
    let label = format!("     {title}");
    let response = ui.add_enabled(enabled, egui::Button::new(label).min_size(egui::vec2(0.,24.)));
    let rect = egui::Rect::from_center_size(response.rect.left_center()+egui::vec2(10.,0.),egui::vec2(15.,15.));
    crate::ui::icons::draw_action(ui.painter(),rect,action,if enabled{ui.visuals().text_color()}else{ui.visuals().weak_text_color()});
    response.clicked()
}

fn install_controls(
    ui: &mut egui::Ui,
    confirmed: &mut bool,
    ready: bool,
) -> (egui::Response, egui::Response) {
    ui.horizontal_wrapped(|ui| {
        let check = ui.checkbox(confirmed, tr("fs.confirm"));
        let install = ui.add_enabled(
            *confirmed && ready,
            egui::Button::new(tr("fs.install")),
        );
        if install.clicked() {
            *confirmed = false;
        }
        (check, install)
    }).inner
}

pub(super) fn panel(app: &mut App, ui: &mut egui::Ui, w: &mut Hub) {
    let id = Id::new("font-studio-draft");
    let ctx = ui.ctx().clone();
    let mut s = ctx
        .data_mut(|d| d.remove_temp::<State>(id))
        .unwrap_or_default();
    s.import_master = s.import_master.max(1);
    if let Some(coords) =
        ctx.data_mut(|d| d.remove_temp::<Vec<[f64; 2]>>(Id::new("studio-coordinates")))
    {
        s.coords = coords;
    }
    s.weight = s.weight.clamp(400, 900);
    s.width = s.width.clamp(75, 100);
    let mut before = s.project.clone();
    if let Some(result) = ctx.data_mut(|d| d.remove_temp::<Option<SavedStudio>>(id.with("file"))) {
        if let Some(saved) = result {
            open_studio(&mut s, saved);
            before = s.project.clone();
        } else {
            s.error = true;
        }
    }
    if let Some(result) = ctx.data_mut(|d| d.remove_temp::<Option<Project>>(id.with("open"))) {
        if let Some(p) = result {
            s.project = Arc::new(p);
            s.error = false
        } else {
            s.error = true
        }
    }
    ui.horizontal_wrapped(|ui| {
        use crate::ui::icons::Action;
        if tool(ui,Action::New,"fs.new",true) {
            open_studio(&mut s, SavedStudio::default());
            before = s.project.clone();
            s.letters.clear()
        }
        if tool(ui,Action::Open,"fs.load",true) {
            let context = ctx.clone();
            crate::files::Dialog::new()
                .add_filter("CD Font", &["cdfont"])
                .pick_file(app, move |_, path| {
                    let p = std::fs::metadata(&path)
                        .ok()
                        .filter(|m| m.len() <= WORKSPACE_LIMIT as u64)
                        .and_then(|_| crate::files::read(&path).ok())
                        .and_then(|b| load_studio(&b));
                    context.data_mut(|d| d.insert_temp(id.with("file"), p));
                    context.request_repaint();
                });
        }
        if s.master.is_some() || s.narrow.iter().any(Option::is_some) {
            ui.checkbox(&mut s.bundle,tr("adv.bundle"));
        }
        if tool(ui,Action::Save,"fs.save",true) {
            if let Some(data) = save_studio(&s) {
                crate::files::Dialog::new()
                    .add_filter("CD Font", &["cdfont"])
                    .set_file_name("Studio.cdfont")
                    .save_bytes(app, data);
            } else {
                s.error = true
            }
        }
        if tool(ui,Action::Undo,"dialog.lab_undo",!s.undo.is_empty()) {
            if let Some(p) = s.undo.pop() {
                s.redo.push(s.project.clone());
                s.project = p;
                before = s.project.clone()
            }
        }
        if tool(ui,Action::Redo,"dialog.lab_redo",!s.redo.is_empty()) {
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
        field(ui, "fs.license", &mut p.license);
        ui.checkbox(&mut s.nodes, tr("lab.nodes"));
    });
    ui.horizontal_wrapped(|ui| {
        field(ui, "fs.chars", &mut s.letters);
        if ui
            .add_enabled(
                app.has_document() && !app.selection.is_empty(),
                egui::Button::new(tr("fs.assign")),
            ).on_hover_text(tr("fs.hint"))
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
        if tool(ui,crate::ui::icons::Action::Import,"fs.extract",w.files.job.is_none()){
            let axes:BTreeMap<_,_>=w.sample.axes.iter().map(|(tag,_,_,_,v)|(tag.to_string(),*v)).collect();
            files::start(w,&ctx,w.src.bytes.clone(),serde_json::json!({"studio":true,"source":"sfnt","index":w.src.index,"axes":axes,"chars":s.letters}),false);
        }
        ui.label(format!("{}  /  1000 UPM", p.glyphs.len()));
    });
    if s.error {
        ui.colored_label(ui.visuals().error_fg_color, tr("fs.error"));
    }
    let was_editing=s.desk.edit;
    workbench::show(&w.src,ui,p,&mut s.letters,&mut s.desk,&mut s.thumbs,&s.revisions,s.master.as_deref(),&s.narrow,&mut s.weight,&mut s.width,s.dual);
    ui.separator();
    ui.collapsing(tr("fs.tools"), |ui|{
        ui.label(tr("fs.scope"));
        ui.horizontal_wrapped(|ui|{
            if ui.button(tr("fs.extract")).clicked(){
                let axes:BTreeMap<_,_>=w.sample.axes.iter().map(|(tag,_,_,_,v)|(tag.to_string(),*v)).collect();
                files::start(w,&ctx,w.src.bytes.clone(),serde_json::json!({"studio":true,"source":"sfnt","index":w.src.index,"axes":axes,"chars":s.letters}),false);
            }
            ui.label(tr("pro.master"));ui.add(egui::DragValue::new(&mut s.import_master).range(1..=1024));ui.checkbox(&mut s.photo,tr("lab.photo")); if ui.button(tr("fs.other")).clicked(){
                let context=ctx.clone();
                crate::files::Dialog::new().add_filter("Source",&["sfd","ufoz","glyphs","png","jpg","jpeg"]).pick_file(app,move|_,path|{
                    let fmt=path.extension().and_then(|x|x.to_str()).unwrap_or_default().to_ascii_lowercase();
                    let data=std::fs::metadata(&path).ok().filter(|m|m.len()<=LIMIT as u64).and_then(|_|crate::files::read(&path).ok());
                    context.data_mut(|d|d.insert_temp(id.with("source"),(fmt,data)));
                    context.request_repaint();
                });
            }
            if let Some((fmt,data))=ctx.data_mut(|d|d.remove_temp::<(String,Option<Vec<u8>>)>(id.with("source"))){
                if let Some(raw)=data{let fmt=if matches!(fmt.as_str(),"jpg"|"jpeg") || (fmt=="png"&&s.photo){"photo".to_owned()}else{fmt};
                    files::start(w,&ctx,Arc::new(raw),serde_json::json!({"studio":true,"source":fmt,"master_index":s.import_master-1,"chars":s.letters}),false);
                }else{s.error=true}
            }
            if ui.button(tr("fs.pin")).clicked(){s.master_back.clear();s.master=Some(Arc::new(p.clone()));}
            if let Some(master)=&s.master{
                ui.label(format!("900 · {} ({})",master.family,master.glyphs.len()));
                ui.add(egui::Slider::new(&mut s.weight,400..=900).text("wght"));
                ui.checkbox(&mut s.dual,"wdth");
                if s.dual{
                    ui.add(egui::Slider::new(&mut s.width,75..=100).text("wdth"));
                    for (slot,weight) in s.narrow.iter_mut().zip([400,900]){
                        if ui.button(format!("{} {weight} × 75",tr("pro.freeze"))).clicked(){s.master_back.clear();*slot=Some(Arc::new(p.clone()));}
                        if let Some(font)=slot{ ui.label(&font.family); }
                    }
                    if ui.button(tr("pro.synthetic")).clicked(){s.master_back.clear();s.narrow=[None,None];}
                }
            }
        });
        ui.horizontal_wrapped(|ui|{
            for action in ["spacing","kern","pairs","accents","marks","repair","bold","light","italic","condensed"]{
                if ui.add_enabled(!p.glyphs.is_empty()&&w.files.job.is_none(),egui::Button::new(tr(&format!("fs.auto_{action}")))).clicked(){
                    let job=serde_json::json!({"project":p,"format":"ttf","action":action,"chars":s.letters});
                    if let Ok(bytes)=serde_json::to_vec(&job){
                        files::start(w,&ctx,Arc::new(bytes),serde_json::json!({"studio":true}),false);
                    }
                }
            }
        });
        if let Some(master)=&s.master{
            ui.label(tr("fs.compare"));
            ui.horizontal_wrapped(|ui|{
                for c in s.letters.chars().take(5){
                    for project in [&*p,master.as_ref()]{
                        if let Some(t)=project.glyphs.get(&c).and_then(|g|miniature(&ctx,g)){ui.image((t.id(),egui::vec2(48.,43.)));}
                    }
                    ui.separator();
                }
            });
        }
    });
    if let Ok(c) = s.letters.parse::<char>() {
        ui.collapsing(format!("{} · {c}", tr("adv.history")), |ui| {
            ui.weak(tr("adv.session"));
            for (n, (_, snap)) in s.revisions.iter().rev().filter(|(key, _)| *key == c).enumerate() {
                ui.push_id(n, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(g) = snap.glyphs.get(&c) {
                            if let Some(t) = miniature(&ctx, g) {
                                ui.image((t.id(), egui::vec2(48.,43.)));
                            }
                            ui.label(format!("#{} · {} / {} / {}", n+1, g.left, g.height, g.right));
                        }
                        if ui.button(tr("fs.restore")).clicked() {
                            s.error = !restore_letters(p, snap, &s.letters);
                        }
                    });
                });
            }
        });
        if s.master.is_some() {
            ui.collapsing(tr("adv.masters"), |ui| {
                let [thin, heavy] = &mut s.narrow;
                let mut slots = [&mut s.master, thin, heavy];
                if ui.add_enabled(!s.master_back.is_empty(), egui::Button::new(tr("adv.undo"))).clicked() {
                    if let Some((i, previous)) = s.master_back.pop() {
                        if let Some(slot) = slots.get_mut(i) {
                            **slot = Some(previous);
                        }
                    }
                }
                for (i, slot) in slots.iter_mut().enumerate() {
                    let Some(font) = slot.as_mut() else { continue };
                    if !font.glyphs.contains_key(&c) { continue; }
                    ui.push_id(("master", i), |ui| {
                        let label = match i { 0 => "900 × 100", 1 => "400 × 75", _ => "900 × 75" };
                        ui.strong(format!("{label} · {c}"));
                        let Some(mut edited) = font.glyphs.get(&c).cloned() else { return };
                        {
                            let g = &mut edited;
                            ui.horizontal_wrapped(|ui| {
                                for (key, value, min, max) in [
                                    ("fs.height", &mut g.height, 1, 4000),
                                    ("fs.base", &mut g.baseline, -2000, 2000),
                                    ("fs.left", &mut g.left, -2000, 2000),
                                    ("fs.right", &mut g.right, -2000, 2000),
                                ] {
                                    ui.label(tr(key));
                                    ui.add(egui::DragValue::new(value).range(min..=max));
                                }
                            });
                            board::edit(ui, c, g, s.nodes);
                        }
                        if font.glyphs.get(&c) != Some(&edited) {
                            s.master_back.push((i,font.clone()));
                            Arc::make_mut(font).glyphs.insert(c,edited);
                            if s.master_back.len()>16 {s.master_back.remove(0);}
                        }
                        if ui.button(format!("{} {label}", tr("fs.save"))).clicked() {
                            if let Ok(data) = serde_json::to_vec(font.as_ref()) {
                                if data.len() <= LIMIT {
                                    crate::files::Dialog::new().add_filter("CD Font", &["cdfont"])
                                        .set_file_name(format!("Master-{i}.cdfont")).save_bytes(app,data);
                                } else {s.error=true;}
                            }
                        }
                    });
                }
            });
        }
    }
    if s.desk.edit && !was_editing { s.nodes=true; }
    if s.desk.edit {
        let mut open = true;
        egui::Window::new(format!("{}  ·  {}    {}",p.family,s.letters,tr("lab.board")))
            .id(id.with("glyph-editor"))
            .default_size(egui::vec2(660., 540.))
            .min_size(egui::vec2(650., 525.).min((ctx.content_rect().size() - egui::vec2(36., 64.)).max(egui::Vec2::ZERO)))
            .open(&mut open)
            .default_pos(ctx.content_rect().center()-egui::vec2(327.,294.))
            .resizable(false)
            .hscroll(true)
            .vscroll(true)
            .show(&ctx,|ui|{
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.nodes,tr("lab.nodes"));
                    ui.add(egui::Slider::new(&mut s.desk.zoom,0.5..=3.0).text("Zoom"));
                    if ui.button("1:1").clicked(){s.desk.zoom=1.;s.desk.pan=egui::Vec2::ZERO;}
                });
            if let Some(c) = s
                .letters
                .parse::<char>()
                .ok()
                .filter(|c| p.glyphs.contains_key(c))
            {
                let layout=rules::layout(p,c);
                if let Some(g) = p.glyphs.get_mut(&c) {
                    ui.horizontal_wrapped(|ui| {
                        for (k, v, min) in [
                            ("fs.height", &mut g.height, 1),
                            ("fs.base", &mut g.baseline, -2000),
                            ("fs.left", &mut g.left, -2000),
                            ("fs.right", &mut g.right, -2000),
                        ] {
                            ui.label(tr(k));
                            ui.add(
                                egui::DragValue::new(v)
                                    .range(min..=if min == 1 { 4000 } else { 2000 }),
                            );
                        }
                    });
                    if let Ok(path) = BezPath::from_svg(&g.path) {
                        let proof = Proof {
                            path,
                            width: 1.,
                            details: vec![],
                            missing: String::new(),
                            empty: 0,
                            metrics: String::new(),
                            tables: String::new(),
                        };
                        let selected=live::controls(ui,c,g,&mut s.desk.anchor,&mut p.auto_layout,layout);
                        board::detail(ui, c, g, s.nodes, s.desk.zoom, &mut s.desk.pan,selected);
                        ui.horizontal(|ui| {
                            if ui.button(tr("fs.edit")).clicked() {
                                proof.insert(app, &c.to_string());
                            }
                            let mut rgb = p
                                .colors
                                .get(&c)
                                .and_then(|v| u32::from_str_radix(v, 16).ok())
                                .map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8])
                                .unwrap_or([0, 110, 202]);
                            if ui.color_edit_button_srgb(&mut rgb).changed()
                                || ui.button("+ COLR").clicked()
                            {
                                let [r, g, b] = rgb;
                                p.colors.insert(c, format!("{r:02x}{g:02x}{b:02x}"));
                            }
                            if ui.button("− COLR").clicked() {
                                p.colors.remove(&c);
                            }
                            if ui.button(tr("fs.remove")).clicked() {
                                p.colors.remove(&c);
                                p.glyphs.remove(&c);
                            }
                        });
                    }
                }
            }
            });
        s.desk.edit=open;
    }
            ui.horizontal(|ui| {
                field(ui, "fs.kern", &mut p.kern);
                field(ui, "fs.liga", &mut p.liga);
            });
            ui.collapsing(tr("lab.proof"), |ui| {
                board::proof(ui, p, &mut s.paragraph, &mut s.pair)
            });
            ui.collapsing(tr("lab.palette"), |ui| {
                ui.label(tr("lab.layers"));
                ui.text_edit_multiline(&mut p.layers);
            });

    s.binary.ui(ui, w, &s.letters);
    ui.collapsing(tr("pro.tables"), |ui| {
        ui.label(tr("pro.fields"));
        ui.add(
            egui::TextEdit::multiline(&mut p.tables)
                .desired_rows(3)
                .desired_width(630.),
        );
        if ui.button(tr("pro.xml")).clicked() {
            files::start(
                w,
                &ctx,
                w.src.bytes.clone(),
                serde_json::json!({"studio":true,"source":"ttx","index":w.src.index}),
                false,
            );
        }
    });
    ui.collapsing(tr("lab.metadata"), |ui| {
        ui.horizontal_wrapped(|ui| {
            field(ui, "lab.desc", &mut p.description);
            field(ui, "lab.vendor", &mut p.vendor);
            field(ui, "lab.copyright", &mut p.copyright);
            field(ui, "lab.url", &mut p.url);
            field(ui, "lab.license", &mut p.license_url);
        });
    });
    ui.collapsing(tr("lab.fonts"), |ui| {
        field(ui, "type.search", &mut s.filter);
        let mut families = tracedraw_text::fonts().families();
        families.push(FALLBACK.into());
        families.sort();
        families.dedup();
        families.sort_by_key(|k| !s.favorites.contains(k));
        let q = s.filter.to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("font-list")
            .max_height(130.)
            .show(ui, |ui| {
                for name in families
                    .into_iter()
                    .filter(|n| n.to_lowercase().contains(&q))
                {
                    ui.horizontal(|ui| {
                        let mut star = s.favorites.contains(&name);
                        if ui.checkbox(&mut star, tr("lab.favorite")).changed() {
                            if star {
                                s.favorites.insert(name.clone());
                            } else {
                                s.favorites.remove(&name);
                            }
                        }
                        if ui.selectable_label(w.src.name == name, &name).clicked() {
                            if let Some(src) = Source::load(&name) {
                                w.sample.axes = src.axes();
                                w.src = Arc::new(src);
                                w.cache = None;
                                w.files = Default::default();
                            }
                        }
                    });
                }
            });
    });
    ui.collapsing(tr("pro.hint"), |ui| {
        ui.label(tr("pro.hint_help"));
        if let Ok(c) = s.letters.parse::<char>() {
            if let Some(g) = p.glyphs.get(&c) {
                ui.horizontal(|ui| {
                    if ui.button(tr("pro.points")).clicked() {
                        let job =
                            serde_json::json!({"project":p,"format":"points","chars":s.letters});
                        if let Ok(bytes) = serde_json::to_vec(&job) {
                            s.hint_target = Some((c, g.clone()));
                            s.coords.clear();
                            files::start(
                                w,
                                &ctx,
                                Arc::new(bytes),
                                serde_json::json!({"studio":true}),
                                false,
                            );
                        }
                    }
                    ui.selectable_value(&mut s.vertical, false, "X");
                    ui.selectable_value(&mut s.vertical, true, "Y");
                    ui.label(format!("{} pts", s.coords.len()));
                });
                if s.hint_target
                    .as_ref()
                    .is_some_and(|(key, old)| *key == c && old == g)
                    && !s.coords.is_empty()
                {
                    board::hint_grid(ui, c, g, &s.coords, &mut p.hints, s.vertical);
                }
            }
        }
    });
    ui.collapsing(tr("fs.features"), |ui| {
        ui.checkbox(&mut p.auto_layout, tr("adv.layout"));
        ui.collapsing(tr("adv.fea"), |ui| {
            ui.weak(tr("adv.fea_help"));
            ui.add(egui::TextEdit::multiline(&mut p.features).code_editor()
                .desired_rows(6).desired_width(600.).char_limit(65536));
        });
        ui.horizontal_wrapped(|ui| {
            field(ui, "fs.classes", &mut p.classes);
            field(ui, "fs.alt", &mut p.alternates);
            field(ui, "fs.hints", &mut p.hints);
        });
        ui.label(tr("fs.rule"));
        ui.horizontal_wrapped(|ui| {
            field(ui, "fs.input", &mut s.input);
            field(ui, "fs.output", &mut s.output);
            let available = s
                .input
                .chars()
                .chain(s.output.chars())
                .all(|c| c == '\u{200d}' || p.glyphs.contains_key(&c));
            if ui.button("+ ZWJ").clicked() {
                s.input.push('\u{200d}');
            }
            let n = s.input.chars().count();
            let m = s.output.chars().count();
            if ui
                .add_enabled(
                    available && (2..=12).contains(&n) && m == 1,
                    egui::Button::new("+ liga"),
                )
                .clicked()
            {
                p.liga.push_str(&format!(" {}={}", s.input, s.output));
            }
            if ui
                .add_enabled(available && n == 1 && m > 0, egui::Button::new("+ salt"))
                .clicked()
            {
                p.alternates.push_str(&format!(" {}={}", s.input, s.output));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, text) in [&s.input, &s.output].iter().enumerate() {
                if i == 1 {
                    ui.label("→");
                }
                for c in text.chars().take(12) {
                    if let Some(tex) = p.glyphs.get(&c).and_then(|g| miniature(&ctx, g)) {
                        ui.image((tex.id(), egui::vec2(32., 29.)));
                    }
                }
            }
        });
    });
    ui.collapsing(tr("fs.versions"), |ui| {
        ui.horizontal_wrapped(|ui| {
            field(ui, "fs.version", &mut s.label);
            if ui
                .add_enabled(
                    !s.label.trim().is_empty() && p.versions.len() < 12,
                    egui::Button::new(tr("fs.snapshot")),
                )
                .clicked()
            {
                let mut snap = p.clone();
                snap.versions.clear();
                if let Ok(json) = serde_json::to_string(&snap) {
                    p.versions.push(Version(s.label.clone(), json.into()));
                    if serde_json::to_vec(&p).map_or(true, |bytes| bytes.len() > LIMIT) {
                        p.versions.pop();
                        s.error = true;
                    }
                }
            }
        });
        let mut restore = None;
        let mut remove = None;
        for (i, Version(name, _)) in p.versions.iter().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.label(name);
                    if ui.button(tr("fs.restore")).clicked() {
                        restore = Some((i, false));
                    }
                    if ui.add_enabled(!s.letters.is_empty(), egui::Button::new(tr("pro.restore_letters")))
                        .on_hover_text(&s.letters).clicked() {
                        restore = Some((i, true));
                    }
                    if ui.button("×").clicked() {
                        remove = Some(i);
                    }
                });
            });
        }
        if let Some((i, partial)) = restore {
            if let Some(mut snap) = p
                .versions
                .get(i)
                .and_then(|Version(_, v)| read(v.as_bytes()))
            {
                if partial {
                    s.error = !restore_letters(p, &snap, &s.letters);
                } else {
                    snap.versions = std::mem::take(&mut p.versions);
                    *p = snap;
                }
            } else {
                s.error = true
            }
        }
        if let Some(i) = remove {
            p.versions.remove(i);
        }
    });
    ui.collapsing(tr("pro.sizes"), |ui| {
        if s.dpi == 0 {
            s.dpi = 96;
        }
        ui.horizontal_wrapped(|ui| {
            for dpi in [72, 96, 144, 300] {
                if ui.selectable_value(&mut s.dpi, dpi, format!("{dpi} dpi")).changed() {
                    s.sizes.clear();
                }
            }
            if ui.button(tr("pro.render")).clicked() {
                s.sizes.clear();
                let mut sample = w.sample.clone();
                sample.pt = 1.;
                sample.text = sample.text.chars().take(64).collect();
                if let Some(proof) = compose(&w.src, &sample) {
                    for pt in [8, 10, 12, 16, 24, 36, 48, 72] {
                        if let Some(pix) = raster_sample(&proof, pt, s.dpi) {
                            let size = [pix.width() as usize, pix.height() as usize];
                            let image = egui::ColorImage::from_rgba_premultiplied(size, pix.data());
                            let tex = ctx.load_texture("studio-proof", image, egui::TextureOptions::NEAREST);
                            s.sizes.push((format!("{} · {pt} pt · {} dpi", w.src.name, s.dpi), tex));
                        }
                    }
                }
                s.error = s.sizes.is_empty();
            }
        });
        ui.weak(tr("pro.raster_note"));
        egui::ScrollArea::horizontal().id_salt("studio-pixel-proof").show(ui, |ui| {
            ui.vertical(|ui| {
                for (label, tex) in &s.sizes {
                    ui.label(label);
                    ui.image((tex.id(), tex.size_vec2() / ctx.pixels_per_point()));
                }
            });
        });
    });
    ui.collapsing(tr("fs.faces"),|ui|{
        ui.horizontal_wrapped(|ui|{
            if ui.button(tr("fs.pinface")).clicked(){s.reference=Some((w.src.clone(),w.sample.clone()));}
            if ui.button(tr("fs.showfaces")).clicked(){
                s.faces.clear();
                if let Some((src,old))=&s.reference{
                    let mut sample=w.sample.clone();
                    sample.axes=old.axes.clone();
                    for (face,proof) in [(src,&sample),(&w.src,&w.sample)]{
                        if let Some(result)=compose(face,proof){
                            if let Some(tex)=result.texture(&ctx){
                                s.faces.push((format!("{} · {:.3} mm  {}",face.name,result.width,result.missing),tex));
                            }
                        }
                    }
                }
            }
        });
        for (name,tex) in &s.faces{
            ui.label(name);
            ui.image((tex.id(),egui::vec2(455.,101.5)));
        }
        ui.label(tr("fs.patch_note"));
        if !w.sample.axes.is_empty() {
            ui.checkbox(&mut s.preserve_axes, tr("pro.preserve_axes"));
            if s.preserve_axes {
                if s.master.is_some() {
                    ui.checkbox(&mut s.interpolate, tr("adv.interpolate"));
                }
                ui.weak(tr(if s.interpolate && s.master.is_some() {"adv.range"} else {"pro.axes_note"}));
            }
        }
        if ui.add_enabled(w.files.job.is_none()&&(!s.letters.is_empty()||!p.tables.is_empty())&&s.letters.chars().all(|c|p.glyphs.contains_key(&c)),egui::Button::new(tr("fs.patch"))).clicked(){
            let axes:BTreeMap<_,_>=w.sample.axes.iter().map(|(tag,_,_,_,value)|(tag.to_string(),*value)).collect();
            let mut masters = Vec::new();
            if s.interpolate && s.preserve_axes && !w.sample.axes.is_empty() && s.master.is_some() {
                masters.push(s.master.as_deref());
                if s.dual && s.narrow.iter().any(Option::is_some) {
                    masters.extend(s.narrow.iter().map(|m| m.as_deref()));
                }
            }
            let job=serde_json::json!({"project":p,"format":"patch","patch_masters":masters,"keep_axes":s.preserve_axes && !w.sample.axes.is_empty(),"axes":axes,"chars":s.letters,"index":w.src.index});
            if let Ok(bytes)=serde_json::to_vec(&job){
                let mut payload=(bytes.len() as u32).to_be_bytes().to_vec();
                payload.extend(bytes);
                payload.extend_from_slice(&w.src.bytes);
                files::start(w,&ctx,Arc::new(payload),serde_json::json!({"studio":true,"patch":true}),false);
            }
        }
    });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        let formats = [
            "ttf", "otf", "woff", "woff2", "sfd", "hint", "color", "variable", "instance","layers","svg","audit",
        ];
        for (i, k) in [
            "TTF",
            "OTF",
            "WOFF",
            "WOFF2",
            "FontForge SFD",
            "TTF AutoHint",
            "TTF COLR",
            "TTF Variable",
            "TTF wght / wdth","COLR +","SVG","FontBakery JSON",
        ]
        .iter()
        .enumerate()
        {
            ui.selectable_value(&mut s.format, i, *k);
        }
        for preview in [true, false] {
            if ui
                .add_enabled(
                    !p.glyphs.is_empty()
                        && w.files.job.is_none()
                        && (preview || !matches!(s.format,7|8) || s.master.is_some()),
                    egui::Button::new(tr(if preview { "fs.preview" } else { "type.export" })),
                )
                .clicked()
            {
                let fmt = if preview {
                    "ttf"
                } else {
                    formats.get(s.format).copied().unwrap_or("ttf")
                };
                let master = if matches!(fmt, "variable" | "instance") {
                    s.master.as_deref()
                } else {
                    None
                };
                let job =
                    serde_json::json!({"project":p,"format":fmt,"master":master,"weight":s.weight,"width":s.dual.then_some(s.width),"narrow":if master.is_some()&&s.dual&&s.narrow.iter().any(Option::is_some){Some(s.narrow.each_ref().map(|v|v.as_deref()))}else{None}});
                if let Ok(bytes) = serde_json::to_vec(&job) {
                    if preview {
                        w.sample.text = p.glyphs.keys().take(256).collect();
                        w.tab = 0;
                    }
                    files::start(
                        w,
                        &ctx,
                        Arc::new(bytes),
                        serde_json::json!({"studio":true,"temporary":matches!(fmt,"sfd"|"hint"|"audit")}),
                        preview,
                    );
                }
            }
        }
    });
    if before.as_ref() != p {
        ctx.request_repaint();
        s.confirm = false;
    }
    let ready = !p.glyphs.is_empty() && w.files.job.is_none();
    if install_controls(ui, &mut s.confirm, ready).1.clicked() {
        if let Ok(data) = serde_json::to_vec(&serde_json::json!({"project":p,"format":"ttf"})) {
            files::start(
                w,
                &ctx,
                Arc::new(data),
                serde_json::json!({"studio":true,"confirmed_install":true}),
                false,
            );
        }
    }
    ui.weak(tr("fs.deps"));
    if before != s.project && before.family == s.project.family {
        s.drag_origin.get_or_insert_with(|| before.clone());
    }
    if !ctx.input(|i| i.pointer.any_down()) {
        if let Some(old) = s.drag_origin.take() {
            record_changes(&mut s.revisions, &old, &s.project);
        }
    }
    if before != s.project {
        s.confirm = false;
        s.undo.push(before);
        if s.undo.len() > 16 {
            s.undo.remove(0);
        }
        s.redo.clear();
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
}
#[cfg(test)]
pub(crate) fn sample_draft(ctx: &Context, editor: bool, specimen: Option<usize>, anchors:bool, rules:bool) {
    let src = Source::load(FALLBACK).unwrap();
    let face = Face::parse(&src.bytes,src.index).unwrap();
    let ratio = 1000./f64::from(face.units_per_em());
    let mut p = Project { family: src.name.clone(), ..Default::default() };
    let extra=if rules {"ÆæÁÇÉÃÓáéçóã"}else if anchors {"ÁÇÉÃÓáéçóã\u{301}"}else{"ÁÇÉÃÓáéçóã"};
    for c in ('!'..='~').chain(extra.chars()) {
        let Some(id)=face.glyph_index(c) else {continue};
        let mut pen = Pen {path:BezPath::new(),x:0.,y:0.};
        if face.outline_glyph(id,&mut pen).is_none(){continue}
        if let Some(mut g)=glyph(Affine::scale_non_uniform(ratio,-ratio)*pen.path){
            let [x,y,w,h]=g.bounds;
            g.height=h.round() as i32;
            g.baseline=(-y-h).round() as i32;
            g.left=x.round() as i32;
            g.right=(f64::from(face.glyph_hor_advance(id).unwrap_or(0))*ratio-x-w).round() as i32;
            p.glyphs.insert(c,g);
        }
    }
    let mut desk=workbench::Desk::sample();
    desk.edit=editor || anchors;
    if rules {desk.rules_example(&mut p); }
    if anchors {
        p.auto_layout=true;
        p.glyphs.get_mut(&'R').unwrap().anchors.insert("above".into(),[300,760]);
        desk.anchor_example(&p);
    }
    if let Some(set)=specimen { desk.specimen(set); }
    ctx.data_mut(|d| {
        d.insert_temp(Id::new("font-studio-draft"), State {
            project: Arc::new(p),
            letters: if rules {"Æ".into()}else{ match specimen { Some(9)=>"ع", Some(13)=>"漢",Some(25)=>"𓀀",_=>"R" }.into()},
            nodes: true,
            desk,
            ..Default::default()
        });
    });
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
    #[ignore = "Desktop Python"]
    fn typography_import_and_generate() {
        let face = Source::load(FALLBACK).unwrap();
        let out = files::convert(
            &face.bytes,
            &serde_json::json!({"studio":true,"source":"sfnt","index":0,"chars":"ABÇ"}),
        )
        .unwrap();
        let project = read(&out[4..]).unwrap();
        assert_eq!(project.glyphs.len(), 3);
        let bytes = serde_json::to_vec(
            &serde_json::json!({"project":project,"format":"ttf","action":"accents","chars":"Á"}),
        )
        .unwrap();
        let out = files::convert(&bytes, &serde_json::json!({"studio":true})).unwrap();
        assert!(read(&out[4..]).unwrap().glyphs.contains_key(&'Á'));
    }
    #[test]
    fn typography_install_requires_one_confirmation_per_click() {
        let ctx = crate::theme::ui_context();
        let mut confirmed = false;
        let mut frame = |ready, click: Option<egui::Pos2>| {
            let mut events = Vec::new();
            if let Some(pos) = click {
                events.push(egui::Event::PointerMoved(pos));
                for pressed in [true, false] {
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    });
                }
            }
            let mut result = None;
            let mut output = ctx.run_ui(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900., 200.))),
                events,
                ..Default::default()
            }, |ui| {
                let (check, button) = install_controls(ui, &mut confirmed, ready);
                result = Some((check.rect.center(), button.rect.center(), button.enabled(), button.clicked()));
            });
            output.textures_delta.clear();
            result.unwrap()
        };
        let (check,button,enabled,_) = frame(true,None);
        assert!(!enabled);
        assert!(!frame(true,Some(button)).3);
        frame(true,Some(check));
        assert!(frame(true,None).2);
        assert!(!frame(false,None).2);
        assert!(!frame(false,Some(button)).3);
        assert!(frame(true,None).2);
        assert!(frame(true,Some(button)).3);
        assert!(!frame(true,None).2);
        assert!(!frame(true,Some(button)).3);
    }

    #[test]
    fn typography_workspace_round_trip() {
        let mut p = Project::default();
        assign(&mut p,"A",vec![BezPath::from_svg("M0 0H2V1Z").unwrap()]).unwrap();
        let mut state = State { bundle:true, dual:true, master:Some(Arc::new(p.clone())),
            narrow:[Some(Arc::new(p.clone())),Some(Arc::new(p.clone()))], ..Default::default() };
        record_changes(&mut state.revisions,&p,&state.project);
        let bytes = save_studio(&state).unwrap();
        let mut reopened = State::default();
        reopened.undo.push(Arc::new(p.clone()));
        open_studio(&mut reopened,load_studio(&bytes).unwrap());
        assert!(reopened.undo.is_empty() && reopened.dual && reopened.bundle);
        assert!(reopened.master == state.master && reopened.narrow == state.narrow);
        assert!(reopened.revisions == state.revisions);
        assert!(load_studio(&serde_json::to_vec(&p).unwrap()).unwrap().pins.is_none());
        let mut broken: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        broken["glyph_history"][0][0] = "Z".into();
        assert!(load_studio(&serde_json::to_vec(&broken).unwrap()).is_none());
    }
    #[test]
    fn typography_glyph_revisions() {
        let mut p = Project::default();
        assign(&mut p,"A",vec![BezPath::from_svg("M0 0H2V1Z").unwrap()]).unwrap();
        let mut changed = p.clone();
        changed.glyphs.clear();
        let mut history = Vec::new();
        record_changes(&mut history,&p,&changed);
        assert_eq!(history.len(),1);
        assert!(restore_letters(&mut changed,&history[0].1,"A"));
        assert!(changed == p);
    }
    #[test]
    fn typography_pixel_proof() {
        let src = Source::load(FALLBACK).unwrap();
        let sample = Sample { text: "H".into(), pt: 1., ..Default::default() };
        let proof = compose(&src, &sample).unwrap();
        let small = raster_sample(&proof, 12, 72).unwrap();
        let large = raster_sample(&proof, 12, 144).unwrap();
        assert!(small.data().iter().any(|&x| x < 200));
        assert!(large.height() > small.height());
        assert!(raster_sample(&proof, 12, 0).is_none());
    }
    #[test]
    fn typography_restore_subset() {
        let mut p = Project::default();
        let a = BezPath::from_svg("M0 0H2V1Z").unwrap();
        let b = BezPath::from_svg("M10 0H14V1Z").unwrap();
        assign(&mut p, "AB", vec![a, b]).unwrap();
        p.hints = "A=x0 B=y1".into();
        let snap = p.clone();
        p.glyphs.clear();
        p.colors.insert('A', "123456".into());
        p.hints = "A=y1 B=x0".into();
        let before = p.clone();
        assert!(!restore_letters(&mut p, &snap, "AZ"));
        assert!(p == before);
        assert!(restore_letters(&mut p, &snap, "AA"));
        assert!(p.glyphs.get(&'A') == snap.glyphs.get(&'A'));
        assert!(!p.glyphs.contains_key(&'B'));
        assert!(p.colors.is_empty());
        assert_eq!(p.hints, "B=x0 A=x0");
    }
    #[test]
    fn typography_versions() {
        let mut p = Project::default();
        let snap = serde_json::to_string(&p).unwrap();
        p.versions.push(Version("v1".into(), snap.into()));
        assert!(read(&serde_json::to_vec(&p).unwrap()) == Some(p));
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
