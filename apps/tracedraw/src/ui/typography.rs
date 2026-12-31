//! Offline type proofs. Only explicit actions modify the drawing.
mod files;
mod studio;
use crate::{
    app::{App, DockerTab},
    i18n::tr,
    ui::dialogs::Dialog,
};
use egui::{Context, Id, TextureHandle};
use kurbo::{Affine, BezPath, Shape as _};
use skrifa::prelude::{FontRef, LocationRef, MetadataProvider, Size};
use std::sync::Arc;
#[cfg(test)]
pub(crate) use studio::sample_draft;
use tracedraw_core::{Color, Command, Fill, Shape, ShapeKind};
use ttf_parser::{Face, GlyphId, Tag};

const TITLE: &str = "menu.type.hub";
const FALLBACK: &str = "Selawik";
const TABS: [&str; 5] = [
    "type.proof",
    "menu.type.inspect",
    "menu.type.audit",
    "menu.type.files",
    "type.studio",
];
const FEATURES: [&str; 6] = ["kern", "liga", "calt", "smcp", "onum", "tnum"];
#[derive(Clone, PartialEq)]
struct Sample {
    text: String,
    pt: f64,
    tracking: f64,
    flags: [bool; 6],
    axes: Vec<(Tag, f32, f32, f32, f32)>,
}
impl Default for Sample {
    fn default() -> Self {
        Self {
            text: "Design • Árvore 2026".into(),
            pt: 48.,
            tracking: 0.,
            flags: [true, true, true, false, false, false],
            axes: vec![],
        }
    }
}
struct Source {
    name: String,
    bytes: Arc<Vec<u8>>,
    index: u32,
}
impl Source {
    fn load(name: &str) -> Option<Self> {
        if name == FALLBACK {
            return Some(Self {
                name: name.into(),
                bytes: Arc::new(include_bytes!("../../assets/fonts/Selawik-Regular.ttf").to_vec()),
                index: 0,
            });
        }
        let (name, bytes, index) = tracedraw_text::fonts().first_face_data(&[name])?;
        Some(Self { name, bytes, index })
    }
    fn axes(&self) -> Vec<(Tag, f32, f32, f32, f32)> {
        let Ok(f) = Face::parse(&self.bytes, self.index) else {
            return vec![];
        };
        f.variation_axes()
            .into_iter()
            .filter(|a| !a.hidden && a.min_value < a.max_value)
            .map(|a| (a.tag, a.min_value, a.max_value, a.def_value, a.def_value))
            .collect()
    }
}
struct Pen {
    path: BezPath,
    x: f64,
    y: f64,
}
impl Pen {
    fn point(&self, x: f32, y: f32) -> (f64, f64) {
        (self.x + x as f64, self.y + y as f64)
    }
}
impl ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.point(x, y))
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.point(x, y))
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.path.quad_to(self.point(a, b), self.point(x, y))
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.path
            .curve_to(self.point(a, b), self.point(c, d), self.point(x, y))
    }
    fn close(&mut self) {
        self.path.close_path()
    }
}
struct Proof {
    path: BezPath,
    width: f64,
    details: Vec<String>,
    missing: String,
    empty: usize,
    metrics: String,
    tables: String,
}
fn compose(src: &Source, s: &Sample) -> Option<Proof> {
    compose_with_style(src,s,0)
}
fn compose_with_style(src:&Source,s:&Sample,style:u8)->Option<Proof>{
    let mut f = Face::parse(&src.bytes, src.index).ok()?;
    let units = f.units_per_em() as f64;
    let mm = s.pt * 25.4 / 72. / units;
    for &(tag, _, _, _, value) in &s.axes {
        f.set_variation(tag, value)?;
    }
    let hb = rustybuzz::Face::from_face(f.clone());
    let mut buf = rustybuzz::UnicodeBuffer::new();
    buf.push_str(&s.text);
    buf.guess_segment_properties();
    let mut feat: Vec<_> = FEATURES
        .iter()
        .zip(s.flags)
        .map(|(k, v)| rustybuzz::Feature::new(Tag::from_bytes_lossy(k.as_bytes()), v as u32, ..))
        .collect();
    if (1..=20).contains(&style){
        let tag=Tag::from_bytes_lossy(format!("ss{style:02}").as_bytes());
        feat.push(rustybuzz::Feature::new(tag,1,..));
    }
    let run = rustybuzz::shape(&hb, &feat, buf);
    let mut pen = Pen {
        path: BezPath::new(),
        x: 0.,
        y: 0.,
    };
    let mut width = 0.;
    let mut details = vec![];
    let mut missing = String::new();
    let mut empty = 0;
    for (i, (g, pos)) in run
        .glyph_infos()
        .iter()
        .zip(run.glyph_positions())
        .enumerate()
    {
        if i > 0 && run.glyph_infos().get(i - 1)?.cluster != g.cluster {
            width += s.tracking * units / 1000.;
        }
        pen.x = width + pos.x_offset as f64;
        pen.y = pos.y_offset as f64;
        let id = GlyphId(g.glyph_id as u16);
        let ch = s.text.get(g.cluster as usize..)?.chars().next()?;
        if id.0 == 0 && !missing.contains(ch) {
            missing.push(ch);
        }
        if f.outline_glyph(id, &mut pen).is_none() && !ch.is_whitespace() {
            empty += 1;
        }
        if pen.path.elements().len() > 250000 {
            return None;
        }
        width += pos.x_advance as f64;
        details.push(format!(
            "U+{:04X}   {}    GID {:5}    {:7.3} mm    {}",
            ch as u32,
            ch,
            id.0,
            pos.x_advance as f64 * mm,
            f.glyph_name(id).unwrap_or("")
        ));
    }
    let font = FontRef::from_index(&src.bytes, src.index).ok()?;
    let m = font.metrics(Size::unscaled(), LocationRef::new(&[]));
    let metrics = format!(
        "UPM {}   ·   {} {}   ·   ↑ {}   ↓ {}   ·   x {}   H {}",
        m.units_per_em,
        m.glyph_count,
        tr("type.glyphs"),
        m.ascent,
        m.descent,
        m.x_height.map_or("—".into(), |v| v.to_string()),
        m.cap_height.map_or("—".into(), |v| v.to_string())
    );
    let tables = [
        "glyf", "CFF ", "CFF2", "kern", "GPOS", "GSUB", "fvar", "gvar", "COLR", "CPAL", "SVG ",
        "CBDT",
    ]
    .into_iter()
    .filter(|k| {
        f.raw_face()
            .table(Tag::from_bytes_lossy(k.as_bytes()))
            .is_some()
    })
    .collect::<Vec<_>>()
    .join("   ");
    Some(Proof {
        path: Affine::scale(mm) * pen.path,
        width: width * mm,
        details,
        missing,
        empty,
        metrics,
        tables,
    })
}
impl Proof {
    fn valid(&self) -> bool {
        self.empty == 0
            && self.missing.is_empty()
            && !self.path.elements().is_empty()
            && self.path.is_finite()
    }
    fn texture(&self, ctx: &Context) -> Option<TextureHandle> {
        let b = self.path.bounding_box();
        let k = (1240. / b.width()).min(232. / b.height());
        if !k.is_finite() {
            return None;
        }
        let view = Affine::translate((650., 145.))
            * Affine::scale_non_uniform(k, -k)
            * Affine::translate(-b.center().to_vec2());
        let sk = tracedraw_render::to_sk_path_in(view, &self.path)?;
        let mut pix = tiny_skia::Pixmap::new(1300, 290)?;
        pix.fill(tiny_skia::Color::WHITE);
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(25, 32, 42, 255);
        pix.fill_path(
            &sk,
            &paint,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
        Some(ctx.load_texture(
            "type-proof",
            egui::ColorImage::from_rgba_premultiplied([1300, 290], pix.data()),
            Default::default(),
        ))
    }
    fn svg(&self) -> String {
        let b = self.path.bounding_box();
        let p = Affine::scale_non_uniform(1., -1.) * Affine::translate((-b.x0, -b.y1)) * &self.path;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="0 0 {} {}"><path d="{}"/></svg>"#,
            b.width(),
            b.height(),
            b.width(),
            b.height(),
            p.to_svg()
        )
    }
    fn insert(&self, app: &mut App, name: &str) -> bool {
        if !self.valid() || !app.has_document() || app.pixel_edit.is_some() {
            return false;
        }
        let Some(layer) = app.active_layer() else {
            return false;
        };
        let center = app.page_rect().center();
        let path = Affine::translate(center - self.path.bounding_box().center()) * &self.path;
        let id = app.engine.new_shape_id();
        let mut shape = Shape::new(id, ShapeKind::Path { path, closed: true });
        shape.fill = Fill::Solid(Color::rgb8(0, 0, 0));
        shape.stroke = None;
        shape.name = Some(name.into());
        app.run(Command::AddShape { layer, shape });
        if app.doc().shape(id).is_err() {
            return false;
        }
        app.select(vec![id]);
        true
    }
}
#[derive(Clone)]
struct Hub {
    files: files::Files,
    src: Arc<Source>,
    sample: Sample,
    filter: String,
    tab: usize,
    cache: Option<(Arc<Proof>, Option<TextureHandle>)>,
    notice: String,
}
impl Hub {
    fn new(name: &str, tab: usize) -> Option<Self> {
        let src = Source::load(name).or_else(|| Source::load(FALLBACK))?;
        Some(Self {
            files: Default::default(),
            sample: Sample {
                axes: src.axes(),
                ..Default::default()
            },
            src: Arc::new(src),
            filter: String::new(),
            tab,
            cache: None,
            notice: String::new(),
        })
    }
}
pub(super) fn menu(app: &mut App, ui: &mut egui::Ui) {
    use super::menus::{item, sep};
    for (i, k) in [TITLE, TABS[1], TABS[2], TABS[3], TABS[4]]
        .iter()
        .enumerate()
    {
        if item(ui, k, "", true) {
            let id = Id::new(TITLE);
            let w = ui
                .ctx()
                .data(|d| d.get_temp::<Hub>(id))
                .or_else(|| Hub::new(&app.text_font, i));
            if let Some(mut w) = w {
                w.tab = i;
                ui.ctx().data_mut(|d| d.insert_temp(id, w));
            }
        }
    }
    sep(ui);
    if item(ui, "menu.type.manage", "", app.has_document()) {
        app.dialog = Dialog::FontManager(Default::default());
    }
    for (k, tab) in [
        ("menu.type.compare", DockerTab::FontSampler),
        ("menu.type.characters", DockerTab::Glyphs),
        ("menu.type.text", DockerTab::Text),
    ] {
        if item(ui, k, "", app.has_document()) {
            app.show_dockers = true;
            app.docker_tab = tab;
        }
    }
}
pub(crate) fn show(app: &mut App, ctx: &Context) {
    let id = Id::new(TITLE);
    let Some(mut w) = ctx.data(|d| d.get_temp::<Hub>(id)) else {
        return;
    };
    let mut open = true;
    egui::Window::new(tr(TITLE))
        .id(id.with(("dialog", w.tab == 4)))
        .open(&mut open)
        .default_height(if w.tab == 4 { (ctx.content_rect().height()-86.).clamp(520.,965.) } else { 570. })
        .resizable(w.tab == 4)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.set_width(if w.tab == 4 {
                (ctx.content_rect().width()-74.).clamp(656.,1340.)
            } else {
                656.
            });
            let old = w.sample.clone();
            if w.tab != 4 {
            ui.horizontal(|ui| {
                ui.label(tr("type.family"));
                egui::ComboBox::from_id_salt("type-family")
                    .width(280.)
                    .selected_text(&w.src.name)
                    .show_ui(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut w.filter).hint_text(tr("type.search")),
                        );
                        let q = w.filter.to_lowercase();
                        let mut families = tracedraw_text::fonts().families();
                        families.push(FALLBACK.into());
                        families.sort();
                        families.dedup();
                        for name in families
                            .into_iter()
                            .filter(|s| s.to_lowercase().contains(&q))
                            .take(150)
                        {
                            if ui.selectable_label(name == w.src.name, &name).clicked() {
                                if let Some(src) = Source::load(&name) {
                                    w.sample.axes = src.axes();
                                    w.src = Arc::new(src);
                                    w.files = Default::default();
                                    w.cache = None;
                                    w.notice.clear();
                                    ui.close();
                                } else {
                                    w.notice = tr("type.unavailable");
                                }
                            }
                        }
                    });
                ui.add(
                    egui::DragValue::new(&mut w.sample.pt)
                        .range(1.0..=2000.)
                        .speed(0.5)
                        .suffix(" pt"),
                );
                ui.label(tr("type.spacing"));
                ui.add(
                    egui::DragValue::new(&mut w.sample.tracking)
                        .range(-500.0..=2000.)
                        .suffix(" ‰"),
                );
            });
            ui.add(
                egui::TextEdit::singleline(&mut w.sample.text)
                    .desired_width(650.)
                    .char_limit(256),
            );
            }
            ui.horizontal(|ui| {
                for (i, k) in TABS.iter().enumerate() {
                    ui.selectable_value(&mut w.tab, i, tr(k));
                }
            });
            files::controls(app, ui, &mut w);
            if w.tab == 4 {
                ui.add_enabled_ui(w.files.job.is_none(), |ui| studio::panel(app, ui, &mut w));
                ui.weak(&w.notice);
                return;
            }
            if w.tab == 0 {
                ui.horizontal_wrapped(|ui| {
                    for (flag, key) in w.sample.flags.iter_mut().zip(FEATURES) {
                        ui.checkbox(flag, key)
                            .on_hover_text(tr(&format!("type.{key}")));
                    }
                });
                for (tag, min, max, def, v) in &mut w.sample.axes {
                    ui.horizontal(|ui| {
                        ui.label(tag.to_string());
                        ui.add(egui::Slider::new(v, *min..=*max));
                        if ui.button(tr("type.reset")).clicked() {
                            *v = *def;
                        }
                    });
                }
            }
            if old != w.sample {
                w.cache = None;
                w.notice.clear();
            }
            if w.cache.is_none() && !w.sample.text.is_empty() {
                w.cache = compose(&w.src, &w.sample).map(|p| {
                    let tex = p.texture(ctx);
                    (Arc::new(p), tex)
                });
            }
            if let Some((proof, texture)) = &w.cache {
                if let Some(tex) = texture {
                    ui.image((tex.id(), egui::vec2(650., 145.)));
                }
                ui.label(format!(
                    "{}   {:.3} mm     ·     {} {}     ·     {} × {} mm",
                    tr("type.advance"),
                    proof.width,
                    proof.details.len(),
                    tr("type.glyphs"),
                    (proof.path.bounding_box().width() * 1000.).round() / 1000.,
                    (proof.path.bounding_box().height() * 1000.).round() / 1000.
                ));
                if !proof.missing.is_empty() {
                    ui.colored_label(
                        egui::Color32::from_rgb(235, 150, 60),
                        format!("{}  {}", tr("type.missing"), proof.missing),
                    );
                }
                if proof.empty > 0 {
                    ui.label(format!("{}  {}", tr("type.empty"), proof.empty));
                }
                match w.tab {
                    1 => {
                        ui.label(tr("type.cluster"));
                        egui::ScrollArea::vertical()
                            .max_height(145.)
                            .show(ui, |ui| {
                                for row in &proof.details {
                                    ui.monospace(row);
                                }
                            });
                    }
                    2 => {
                        ui.label(tr("type.base"));
                        ui.monospace(&proof.metrics);
                        ui.label(&proof.tables);
                        if proof.valid() {
                            ui.label(tr("type.ok"));
                        }
                    }
                    _ => {
                        ui.weak(tr("type.hint"));
                    }
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            proof.valid() && app.has_document() && app.pixel_edit.is_none(),
                            egui::Button::new(tr("type.insert")),
                        )
                        .clicked()
                    {
                        w.notice = tr(if proof.insert(app, &w.src.name) {
                            "type.created"
                        } else {
                            "type.unavailable"
                        });
                    }
                    if ui
                        .add_enabled(proof.valid(), egui::Button::new(tr("type.svg")))
                        .clicked()
                    {
                        ctx.copy_text(proof.svg());
                        w.notice = tr("type.copied");
                    }
                    if ui
                        .add_enabled(
                            !w.files.imported && app.has_document() && app.has_text_target(),
                            egui::Button::new(tr("type.apply")),
                        )
                        .clicked()
                    {
                        app.apply_text_font(&w.src.name);
                        w.notice = tr("type.applied");
                    }
                });
            } else {
                ui.label(tr("type.sample"));
            }
            ui.weak(&w.notice);
        });
    ctx.data_mut(|d| {
        if open {
            d.insert_temp(id, w);
        } else {
            d.remove::<Hub>(id);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proof_dimensions_and_svg() {
        let src = Source::load(FALLBACK).unwrap();
        let mut s = Sample {
            text: "AV".into(),
            ..Default::default()
        };
        let first = compose(&src, &s).unwrap();
        assert!(first.valid());
        assert!(first.svg().contains("<path d="));
        s.tracking = 100.;
        let wide = compose(&src, &s).unwrap();
        assert!((wide.width - first.width - s.pt * 25.4 / 720.).abs() < 1e-5);
        s.pt *= 2.;
        assert!((compose(&src, &s).unwrap().width - 2. * wide.width).abs() < 1e-5);
    }
    #[test]
    fn missing_glyph_blocks_output_and_bad_font_is_safe() {
        let mut src = Source::load(FALLBACK).unwrap();
        let s = Sample {
            text: "A\u{10ffff}".into(),
            ..Default::default()
        };
        let p = compose(&src, &s).unwrap();
        assert!(!p.valid());
        assert!(!p.missing.is_empty());
        src.bytes = Arc::new(vec![0, 1, 2]);
        assert!(compose(&src, &s).is_none());
    }
    #[test]
    fn art_is_an_independent_undoable_path() {
        let mut app = App::headless();
        let src = Source::load(FALLBACK).unwrap();
        let proof = compose(
            &src,
            &Sample {
                text: "Café 123".into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(proof.insert(&mut app, FALLBACK));
        let id = app.selection[0];
        let shape = app.doc().shape_on_page(id).unwrap();
        assert!(matches!(shape.kind, ShapeKind::Path { closed: true, .. }));
        assert!(shape.bounds().center().distance(app.page_rect().center()) < 0.001);
        app.undo();
        assert!(app.doc().shape(id).is_err());
        app.redo();
        assert!(app.doc().shape(id).is_ok());
    }
}
