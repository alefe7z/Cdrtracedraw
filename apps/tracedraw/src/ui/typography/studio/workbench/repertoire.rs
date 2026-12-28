// Assigned graphic characters, Unicode 15.0.0.
const SETS: &[(&str, &[(u32, u32)])] = &[
    (
        "rep.s0",
        &[(0x21, 0x7E), (0xA1, 0xAC), (0xAE, 0x24F), (0x1E00, 0x1EFF)],
    ),
    (
        "rep.s1",
        &[(0x2010, 0x2027), (0x2030, 0x205E), (0x2B0, 0x36F)],
    ),
    (
        "rep.s2",
        &[
            (0xBC, 0xBE),
            (0x2070, 0x2071),
            (0x2074, 0x208E),
            (0x2090, 0x209C),
            (0x2150, 0x218B),
        ],
    ),
    (
        "rep.s3",
        &[(0x24, 0x24), (0xA2, 0xA5), (0x192, 0x192), (0x20A0, 0x20C0)],
    ),
    (
        "rep.s4",
        &[
            (0x2B, 0x2B),
            (0x3C, 0x3E),
            (0xB1, 0xB1),
            (0xD7, 0xD7),
            (0xF7, 0xF7),
            (0x2200, 0x22FF),
        ],
    ),
    (
        "rep.s5",
        &[(0xFB00, 0xFB06), (0xC6, 0xC6), (0xE6, 0xE6), (0x152, 0x153)],
    ),
    ("rep.s6", &[(0x2190, 0x21FF), (0x25A0, 0x27BF)]),
    (
        "rep.s7",
        &[
            (0x370, 0x377),
            (0x37A, 0x37F),
            (0x384, 0x38A),
            (0x38C, 0x38C),
            (0x38E, 0x3A1),
            (0x3A3, 0x3FF),
            (0x1F00, 0x1F15),
            (0x1F18, 0x1F1D),
            (0x1F20, 0x1F45),
            (0x1F48, 0x1F4D),
            (0x1F50, 0x1F57),
            (0x1F59, 0x1F59),
            (0x1F5B, 0x1F5B),
            (0x1F5D, 0x1F5D),
            (0x1F5F, 0x1F7D),
            (0x1F80, 0x1FB4),
            (0x1FB6, 0x1FC4),
            (0x1FC6, 0x1FD3),
            (0x1FD6, 0x1FDB),
            (0x1FDD, 0x1FEF),
            (0x1FF2, 0x1FF4),
            (0x1FF6, 0x1FFE),
        ],
    ),
    ("rep.s8", &[(0x400, 0x52F)]),
    (
        "rep.s9",
        &[
            (0x606, 0x61B),
            (0x61D, 0x6DC),
            (0x6DE, 0x6FF),
            (0x750, 0x77F),
            (0x870, 0x88E),
            (0x898, 0x8E1),
            (0x8E3, 0x8FF),
        ],
    ),
    (
        "rep.s10",
        &[
            (0xFB50, 0xFBC2),
            (0xFBD3, 0xFD8F),
            (0xFD92, 0xFDC7),
            (0xFDCF, 0xFDCF),
            (0xFDF0, 0xFDFF),
            (0xFE70, 0xFE74),
            (0xFE76, 0xFEFC),
        ],
    ),
    ("rep.s11", &[(0x591, 0x5C7), (0x5D0, 0x5EA), (0x5EF, 0x5F4)]),
    (
        "rep.s12",
        &[
            (0x3041, 0x3096),
            (0x3099, 0x30FF),
            (0x31F0, 0x31FF),
            (0xFF61, 0xFF9F),
        ],
    ),
    ("rep.s13", &[(0x4E00, 0x9FFF)]),
    ("rep.s14", &[(0x3400, 0x4DBF)]),
    ("rep.s15", &[(0x20000, 0x2A6DF)]),
    ("rep.s16", &[(0x3001, 0x303F), (0xFF01, 0xFF60)]),
    (
        "rep.s17",
        &[(0x1100, 0x11FF), (0x3131, 0x318E), (0xAC00, 0xD7A3)],
    ),
    ("rep.s18", &[(0x900, 0x97F)]),
    (
        "rep.s19",
        &[
            (0x980, 0x983),
            (0x985, 0x98C),
            (0x98F, 0x990),
            (0x993, 0x9A8),
            (0x9AA, 0x9B0),
            (0x9B2, 0x9B2),
            (0x9B6, 0x9B9),
            (0x9BC, 0x9C4),
            (0x9C7, 0x9C8),
            (0x9CB, 0x9CE),
            (0x9D7, 0x9D7),
            (0x9DC, 0x9DD),
            (0x9DF, 0x9E3),
            (0x9E6, 0x9FE),
        ],
    ),
    (
        "rep.s20",
        &[
            (0xB82, 0xB83),
            (0xB85, 0xB8A),
            (0xB8E, 0xB90),
            (0xB92, 0xB95),
            (0xB99, 0xB9A),
            (0xB9C, 0xB9C),
            (0xB9E, 0xB9F),
            (0xBA3, 0xBA4),
            (0xBA8, 0xBAA),
            (0xBAE, 0xBB9),
            (0xBBE, 0xBC2),
            (0xBC6, 0xBC8),
            (0xBCA, 0xBCD),
            (0xBD0, 0xBD0),
            (0xBD7, 0xBD7),
            (0xBE6, 0xBFA),
        ],
    ),
    ("rep.s21", &[(0xE01, 0xE3A), (0xE3F, 0xE5B)]),
    (
        "rep.s22",
        &[
            (0xF00, 0xF47),
            (0xF49, 0xF6C),
            (0xF71, 0xF97),
            (0xF99, 0xFBC),
            (0xFBE, 0xFCC),
            (0xFCE, 0xFDA),
        ],
    ),
    ("rep.s23", &[(0x1000, 0x109F)]),
    (
        "rep.s24",
        &[(0x1780, 0x17DD), (0x17E0, 0x17E9), (0x17F0, 0x17F9)],
    ),
    ("rep.s25", &[(0x13000, 0x1342E)]),
    ("rep.s26", &[(0xE000, 0xF8FF)]),
];
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Default)]
pub(super) struct View {
    pub(super) active: bool,
    set: usize,
    missing: bool,
    custom: String,
    manual: bool,
    local: Option<(usize, Option<Arc<Source>>)>,
    source: Option<Arc<Source>>,
    refs: BTreeMap<char, Option<(Glyph, TextureHandle)>>,
    failed: bool,
}
#[cfg(test)]
impl Desk {
    pub(in crate::ui::typography::studio) fn specimen(&mut self, set: usize) {
        self.rep.set = set;
        self.rep.active = true;
    }
}

fn custom(text: &str) -> Vec<char> {
    let mut seen = BTreeSet::new();
    text.split_whitespace()
        .flat_map(|word| {
            if let Some(hex) = word.strip_prefix("U+").or_else(|| word.strip_prefix("u+")) {
                u32::from_str_radix(hex, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .into_iter()
                    .collect::<Vec<_>>()
            } else {
                word.chars().collect()
            }
        })
        .filter(|c| !c.is_control() && !c.is_whitespace() && seen.insert(*c))
        .collect()
}
fn chars(view: &View) -> Vec<char> {
    if let Some((_, ranges)) = SETS.get(view.set) {
        ranges
            .iter()
            .flat_map(|&(a, b)| a..=b)
            .filter_map(char::from_u32)
            .collect()
    } else {
        custom(&view.custom)
    }
}
// Never add outlines automatically. Resolve a local reference once per set.
fn candidates(set: usize) -> &'static [&'static str] {
    match set {
        9 | 10 => &[
            "Noto Sans Arabic",
            "Noto Naskh Arabic",
            "Traditional Arabic",
            "Arial",
        ],
        11 => &["Noto Sans Hebrew", "Arial"],
        12 | 13 | 16 => &[
            "Noto Sans CJK JP",
            "Noto Sans JP",
            "Yu Gothic",
            "Meiryo",
            "Hiragino Sans",
            "Noto Sans CJK SC",
            "Microsoft YaHei",
        ],
        14 | 15 => &[
            "Noto Sans CJK SC",
            "Microsoft YaHei",
            "MingLiU-ExtB",
            "SimSun-ExtB",
        ],
        17 => &["Noto Sans CJK KR", "Malgun Gothic", "Apple SD Gothic Neo"],
        18 => &["Noto Sans Devanagari", "Mangal", "Kohinoor Devanagari"],
        19 => &["Noto Sans Bengali", "Vrinda"],
        20 => &["Noto Sans Tamil", "Latha"],
        21 => &["Noto Sans Thai", "Tahoma"],
        22 => &["Noto Serif Tibetan", "Microsoft Himalaya"],
        23 => &["Noto Sans Myanmar", "Myanmar Text"],
        24 => &["Noto Sans Khmer", "Khmer UI"],
        25 => &["Noto Sans Egyptian Hieroglyphs", "Segoe UI Historic"],
        _ => &[],
    }
}
pub(super) fn reference(view: &mut View, hub: &Arc<Source>) -> Arc<Source> {
    if !view.active || view.manual || candidates(view.set).is_empty() {
        return hub.clone();
    }
    if view.local.as_ref().is_none_or(|(set, _)| *set != view.set) {
        let found = candidates(view.set)
            .iter()
            .find_map(|name| Source::load(name))
            .map(Arc::new);
        view.local = Some((view.set, found));
    }
    view.local
        .as_ref()
        .and_then(|(_, s)| s.clone())
        .unwrap_or_else(|| hub.clone())
}
pub(super) fn toolbar(ui: &mut egui::Ui, desk: &mut Desk, src: &Arc<Source>) {
    let v = &mut desk.rep;
    ui.separator();
    if !candidates(v.set).is_empty() {
        ui.checkbox(&mut v.manual, tr("rep.manual"));
    }
    ui.checkbox(&mut v.missing, tr("rep.missing"));
    if v.set == SETS.len() {
        ui.add(
            egui::TextEdit::singleline(&mut v.custom)
                .desired_width(240.)
                .char_limit(4096)
                .hint_text(tr("rep.paste")),
        );
    }
    ui.spacing_mut().slider_width = 76.;
    ui.add(
        egui::Slider::new(&mut desk.size, 68.0..=132.)
            .show_value(false)
            .text("Zoom"),
    );
    ui.label(format!("{} · {}", tr("rep.source"), src.name));
    ui.weak(tr("rep.legend"));
}
pub(super) fn list(ui: &mut egui::Ui, desk: &mut Desk, h: f32) {
    header(ui, &tr("rep.set"));
    egui::ScrollArea::vertical()
        .id_salt("rep-tree")
        .max_height(h - 24.)
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - 10.).max(120.));
            ui.spacing_mut().interact_size.y = 25.;
            for (i, label) in std::iter::once((SETS.len(), "rep.custom"))
                .chain(SETS.iter().enumerate().map(|(i, d)| (i, d.0)))
            {
                if ui
                    .selectable_value(&mut desk.rep.set, i, tr(label))
                    .clicked()
                {
                    desk.rep.failed = false;
                }
            }
        });
}
fn outline(face: &Face<'_>, c: char) -> Option<Glyph> {
    let id = face.glyph_index(c)?;
    if id.0 == 0 {
        return None;
    }
    let mut pen = Pen {
        path: BezPath::new(),
        x: 0.,
        y: 0.,
    };
    face.outline_glyph(id, &mut pen)?;
    let k = 1000. / f64::from(face.units_per_em());
    let mut g = glyph(Affine::scale_non_uniform(k, -k) * pen.path)?;
    let [x, y, w, h] = g.bounds;
    g.height = (h.round() as i32).clamp(1, 4000);
    g.baseline = ((-y - h).round() as i32).clamp(-2000, 2000);
    g.left = (x.round() as i32).clamp(-2000, 2000);
    g.right =
        ((f64::from(face.glyph_hor_advance(id)?) * k - x - w).round() as i32).clamp(-2000, 2000);
    Some(g)
}
fn insert(p: &mut Project, c: char, g: Glyph) -> bool {
    if p.glyphs.contains_key(&c) || p.glyphs.len() >= 8192 {
        return false;
    }
    p.glyphs.insert(c, g);
    if !serde_json::to_vec(p).is_ok_and(|bytes| bytes.len() <= LIMIT) {
        p.glyphs.remove(&c);
        return false;
    }
    true
}
pub(super) fn missing(
    ui: &mut egui::Ui,
    p: &mut Project,
    letters: &str,
    desk: &mut Desk,
    src: &Arc<Source>,
) {
    let Ok(c) = letters.parse::<char>() else {
        return;
    };
    if p.glyphs.contains_key(&c) || c.is_control() || c.is_whitespace() {
        return;
    }
    header(ui, &format!("U+{:04X}", c as u32));
    ui.label(tr("rep.hint"));
    let g = Face::parse(&src.bytes, src.index)
        .ok()
        .and_then(|f| outline(&f, c));
    if ui
        .add_enabled(g.is_some(), egui::Button::new(tr("rep.copy")))
        .clicked()
    {
        desk.rep.failed = !g.is_some_and(|g| insert(p, c, g));
        desk.edit = !desk.rep.failed;
    }
    if desk.rep.failed {
        ui.colored_label(C::DARK_RED, tr("rep.error"));
    }
}
pub(super) fn sheet(
    ui: &mut egui::Ui,
    p: &Project,
    letters: &mut String,
    desk: &mut Desk,
    cache: &mut BTreeMap<char, (Arc<str>, TextureHandle)>,
    h: f32,
    src: &Arc<Source>,
) {
    let v = &mut desk.rep;
    if !v.source.as_ref().is_some_and(|old| Arc::ptr_eq(old, src)) {
        v.refs.clear();
        v.source = Some(src.clone());
    }
    let mut keys = chars(v);
    let total = keys.len();
    let done = keys.iter().filter(|c| p.glyphs.contains_key(*c)).count();
    if v.missing {
        keys.retain(|c| !p.glyphs.contains_key(c));
    }
    let label = SETS.get(v.set).map_or("rep.custom", |d| d.0);
    header(
        ui,
        &format!(
            "{}    ·    {done} / {total} {}",
            tr(label),
            tr("desk.glyph_count")
        ),
    );
    let width = (ui.available_width() - 16.).max(100.);
    let cols = (width / (desk.size * 0.59)).floor().max(1.) as usize;
    let cell = width / cols as f32;
    let row = cell * 1.08;
    let mut visible = BTreeSet::new();
    let face = Face::parse(&src.bytes, src.index).ok();
    if keys.is_empty() {
        ui.label(if total == 0 {
            tr("rep.paste")
        } else {
            tr("desk.no_results")
        });
    }
    egui::ScrollArea::vertical()
        .id_salt(("rep", v.set, v.missing, &v.custom))
        .max_height(h - 24.)
        .auto_shrink([false, false])
        .show_rows(ui, row, keys.len().div_ceil(cols), |ui, rows| {
            for line in keys.chunks(cols).skip(rows.start).take(rows.len()) {
                let (r, _) = ui.allocate_exact_size(vec2(width, row), Sense::hover());
                for (i, &c) in line.iter().enumerate() {
                    let rect =
                        Rect::from_min_size(r.min + vec2(cell * i as f32, 0.), vec2(cell, row));
                    let hit = ui.interact(rect, ui.id().with(("rep", c)), Sense::click());
                    let drawn = p.glyphs.get(&c);
                    if hit.clicked() || hit.double_clicked() {
                        *letters = c.to_string();
                        desk.pan = egui::Vec2::ZERO;
                        v.failed = false;
                        desk.edit = drawn.is_some() && (desk.edit || hit.double_clicked());
                    }
                    visible.insert(c);
                    let glyph = if let Some(g) = drawn {
                        if cache.get(&c).is_none_or(|(path, _)| path != &g.path) {
                            cache.remove(&c);
                            if let Some(tex) = miniature(ui.ctx(), g) {
                                cache.insert(c, (g.path.clone(), tex));
                            }
                        }
                        cache.get(&c).map(|(_, tex)| (g, tex))
                    } else {
                        v.refs
                            .entry(c)
                            .or_insert_with(|| {
                                let g = outline(face.as_ref()?, c)?;
                                let tex = miniature(ui.ctx(), &g)?;
                                Some((g, tex))
                            })
                            .as_ref()
                            .map(|(g, t)| (g, t))
                    };
                    let painter = ui.painter();
                    let selected = letters.parse::<char>() == Ok(c);
                    if let Some((g, tex)) = glyph {
                        let units = cell * 0.00078;
                        let height = g.height as f32 * units;
                        let width = height * (g.bounds[2] / g.bounds[3]) as f32;
                        let size = (height / 0.8).max(width / 0.9).min(cell * 0.96);
                        let cy = rect.top() + row * 0.72 - height * 0.5 - g.baseline as f32 * units;
                        let center = pos2(
                            rect.center().x,
                            cy.clamp(rect.top() + size * 0.45, rect.bottom() - size * 0.45),
                        );
                        painter.image(
                            tex.id(),
                            Rect::from_center_size(center, vec2(size, size * 0.9)),
                            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                            C::WHITE,
                        );
                        if drawn.is_none() {
                            painter.rect_filled(rect, 0., C::from_white_alpha(151));
                        }
                    } else {
                        let font = FontId::proportional(cell * 0.53);
                        if ui.ctx().fonts_mut(|f| f.has_glyph(&font, c)) {
                            painter.text(rect.center(), Align2::CENTER_CENTER, c, font, C::GRAY);
                        } else {
                            painter.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                format!("{:04X}", c as u32),
                                FontId::monospace(12.),
                                C::GRAY,
                            );
                        }
                    }
                    if selected || hit.hovered() {
                        painter.rect_filled(rect, 2., C::from_rgba_unmultiplied(31, 131, 245, 24));
                        painter.rect_stroke(
                            rect,
                            2.,
                            Stroke::new(if selected { 2. } else { 1. }, BLUE),
                            StrokeKind::Inside,
                        );
                    }
                    hit.on_hover_text(format!(
                        "U+{:04X} · {}",
                        c as u32,
                        tr(if drawn.is_some() {
                            "desk.double"
                        } else {
                            "rep.hint"
                        })
                    ));
                }
            }
        });
    cache.retain(|c, _| visible.contains(c));
    v.refs.retain(|c, _| visible.contains(c));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typography_repertoire() {
        let mut v = View::default();
        for (i, c) in [
            (0, 'Ç'),
            (2, '½'),
            (5, 'ﬁ'),
            (6, '✿'),
            (9, 'ع'),
            (9, 'پ'),
            (12, 'あ'),
            (13, '漢'),
            (15, '𠀀'),
            (17, '한'),
            (18, 'क'),
            (25, '𓀀'),
        ] {
            v.set = i;
            assert!(chars(&v).contains(&c), "{c}");
        }
        assert_eq!(
            custom("A漢 A U+13000 U+D800 U+110000"),
            vec!['A', '漢', '𓀀']
        );
        for i in 0..SETS.len() {
            v.set = i;
            let k = chars(&v);
            assert_eq!(k.len(), k.iter().collect::<BTreeSet<_>>().len());
        }
    }
    #[test]
    fn typography_repertoire_system_outlines() {
        if std::env::var_os("CD_TEST_SCRIPT_FONTS").is_none() {
            return;
        }
        let hub = Arc::new(Source::load(FALLBACK).unwrap());
        let mut view = View {
            active: true,
            ..Default::default()
        };
        let mut p = Project::default();
        for (set, c) in [
            (9, 'ع'),
            (12, 'あ'),
            (13, '漢'),
            (17, '한'),
            (18, 'क'),
            (25, '𓀀'),
        ] {
            view.set = set;
            let src = reference(&mut view, &hub);
            let face = Face::parse(&src.bytes, src.index).unwrap();
            let g = outline(&face, c).unwrap_or_else(|| panic!("{} {c}", src.name));
            assert!(insert(&mut p, c, g));
        }
        let saved = read(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(saved.glyphs.len(), 6);
        view.manual = true;
        assert!(Arc::ptr_eq(&hub, &reference(&mut view, &hub)));
    }
    #[test]
    fn typography_repertoire_copy() {
        let src = Source::load(FALLBACK).unwrap();
        let face = Face::parse(&src.bytes, src.index).unwrap();
        let mut p = Project::default();
        let g = outline(&face, 'R').unwrap();
        assert!(insert(&mut p, 'R', g.clone()));
        assert!(!insert(&mut p, 'R', g));
        assert_eq!(
            read(&serde_json::to_vec(&p).unwrap()).unwrap().glyphs.len(),
            1
        );
    }
}
