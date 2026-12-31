//! A virtualized glyph overview. Only visible outlines are rasterized.
use super::*;
mod repertoire;
use egui::{Align2, Color32 as C, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
const BLUE: C = C::from_rgb(19, 93, 172);
const TINT: C = C::from_rgb(211, 231, 255);
const INK: C = C::from_rgb(34, 48, 65);
const LINE: C = C::from_rgb(185, 196, 208);
const STRIP: C = C::from_rgb(227, 233, 240);
const LABELS: [&str; 8] = [
    "lab.glyphs",
    "desk.upper",
    "desk.lower",
    "desk.numbers",
    "desk.signs",
    "desk.other",
    "desk.colors",
    "desk.changes",
];

#[derive(Clone)]
pub(super) struct Desk {
    rep: repertoire::View,
    pub(super) anchor: usize,
    live: live::Preview,
    rules: rules::Editor,
    group: usize,
    query: String,
    size: f32,
    pub(super) edit: bool,
    pub(super) zoom: f32,
    pub(super) pan: egui::Vec2,
    text: String,
    scale: f32,
    proof: Option<(String, f32, i32, Vec<(char, Glyph, i32)>, TextureHandle)>,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            rep: Default::default(),
            live: Default::default(),
            rules: Default::default(),
            anchor: 0,
            group: 0,
            query: String::new(),
            size: 88.,
            edit: false,
            zoom: 1.,
            pan: egui::Vec2::ZERO,
            text: "Hamburgefonts 012345".into(),
            scale: 64.,
            proof: None,
        }
    }
}
fn category(c: char) -> usize {
    if c.is_uppercase() {
        1
    } else if c.is_lowercase() {
        2
    } else if c.is_numeric() {
        3
    } else if c.is_ascii_punctuation() {
        4
    } else {
        5
    }
}
fn matches_query(c: char, q: &str) -> bool {
    if let Some(hex) = q.strip_prefix("U+").or_else(|| q.strip_prefix("u+")) {
        u32::from_str_radix(hex, 16) == Ok(c as u32)
    } else {
        q.is_empty() || q.contains(c)
    }
}
fn header(ui: &mut egui::Ui, title: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.), Sense::hover());
    ui.painter().rect_filled(r, 0., STRIP);
    ui.painter().text(
        r.left_center() + vec2(8., 0.),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.),
        INK,
    );
}
fn tree(ui: &mut egui::Ui, desk: &mut Desk, counts: &[usize; 8], height: f32) {
    ui.set_min_height(height);
    header(ui, &tr("desk.collections"));
    for (i, label) in LABELS.iter().enumerate() {
        if i == 6 {
            ui.add_space(10.);
            header(ui, &tr("desk.attributes"));
        }
        let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::click());
        if response.clicked() {
            desk.group = i;
        }
        let selected = desk.group == i;
        if selected || response.hovered() {
            ui.painter()
                .rect_filled(r, 0., if selected { TINT } else { STRIP });
        }
        let start = r.left_center() + vec2(if i == 0 || i >= 6 { 9. } else { 19. }, 0.);
        let color = if i < 6 {
            C::from_rgb(223, 163, 51)
        } else {
            BLUE
        };
        ui.painter().rect_filled(
            Rect::from_min_size(start - vec2(0., 6.), vec2(6., 5.)),
            1.,
            color,
        );
        ui.painter().rect_filled(
            Rect::from_min_size(start - vec2(0., 4.), vec2(13., 9.)),
            1.,
            color,
        );
        ui.painter().text(
            start + vec2(19., 0.),
            Align2::LEFT_CENTER,
            tr(label),
            FontId::proportional(12.),
            INK,
        );
        ui.painter().text(
            r.right_center() - vec2(7., 0.),
            Align2::RIGHT_CENTER,
            counts.get(i).copied().unwrap_or(0),
            FontId::proportional(11.),
            BLUE,
        );
    }
}
fn overview(
    ui: &mut egui::Ui,
    p: &Project,
    letters: &mut String,
    desk: &mut Desk,
    keys: &[char],
    cache: &mut BTreeMap<char, (Arc<str>, TextureHandle)>,
    height: f32,
) {
    let width = ui.available_width();
    let cols = (((width - 16.) / desk.size).floor() as usize).max(1);
    let cell = ((width - 16.) / cols as f32).floor();
    let h = cell * 0.84 + 22.;
    egui::ScrollArea::vertical()
        .id_salt(("studio-cells", desk.group, &desk.query))
        .auto_shrink([false, false])
        .max_height(height)
        .show_rows(ui, h, keys.len().div_ceil(cols), |ui, range| {
            if keys.is_empty() {
                ui.add_space(24.);
                ui.vertical_centered(|ui| {
                    ui.label(if p.glyphs.is_empty() {
                        tr("fs.hint")
                    } else {
                        tr("desk.no_results")
                    });
                });
            }
            let mut visible = std::collections::BTreeSet::new();
            for row in keys.chunks(cols).skip(range.start).take(range.len()) {
                let (strip, _) =
                    ui.allocate_exact_size(vec2(cell * cols as f32, h), Sense::hover());
                for (n, &c) in row.iter().enumerate() {
                    let Some(g) = p.glyphs.get(&c) else { continue };
                    let rect =
                        Rect::from_min_size(strip.min + vec2(cell * n as f32, 0.), vec2(cell, h));
                    let hit = ui.interact(rect, ui.id().with(("cell", c)), Sense::click());
                    if hit.clicked() || hit.double_clicked() {
                        *letters = c.to_string();
                        desk.pan = egui::Vec2::ZERO;
                    }
                    if hit.double_clicked() {
                        desk.edit = true;
                    }
                    let active = letters.as_str() == c.to_string();
                    visible.insert(c);
                    if cache.get(&c).is_none_or(|(d, _)| d != &g.path) {
                        cache.remove(&c);
                        if let Some(tex) = miniature(ui.ctx(), g) {
                            cache.insert(c, (g.path.clone(), tex));
                        }
                    }
                    let painter = ui.painter();
                    painter.rect_filled(rect, 0., C::WHITE);
                    let title = Rect::from_min_size(rect.min, vec2(cell, 19.));
                    painter.rect_filled(
                        title,
                        0.,
                        if active {
                            BLUE
                        } else if hit.hovered() {
                            TINT
                        } else {
                            C::from_rgb(239, 243, 247)
                        },
                    );
                    painter.text(
                        title.center(),
                        Align2::CENTER_CENTER,
                        format!("{c}   {:04X}", c as u32),
                        FontId::proportional(11.),
                        if active { C::WHITE } else { INK },
                    );
                    if let Some((_, tex)) = cache.get(&c) {
                        let size = cell * 0.78;
                        painter.image(
                            tex.id(),
                            Rect::from_center_size(
                                rect.center() + vec2(0., 9.),
                                vec2(size, size * 0.9),
                            ),
                            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                            C::WHITE,
                        );
                    }
                    if active {
                        painter.rect_filled(rect, 0., C::from_rgba_unmultiplied(31, 131, 245, 26));
                    }
                    painter.rect_stroke(
                        rect,
                        0.,
                        Stroke::new(
                            if active { 2. } else { 0.5 },
                            if active { BLUE } else { LINE },
                        ),
                        StrokeKind::Inside,
                    );
                    hit.on_hover_text(format!("U+{:04X} · {}", c as u32, tr("desk.double")));
                }
            }
            cache.retain(|c, _| visible.contains(c));
        });
}
fn inspector(
    ui: &mut egui::Ui,
    p: &mut Project,
    letters: &str,
    desk: &mut Desk,
    masters: [Option<&Project>; 3],
    weight: &mut i32,
    width: &mut i32,
    dual: bool,
) {
    header(ui, &tr("desk.properties"));
    ui.add_space(5.);
    ui.spacing_mut().item_spacing = vec2(5., 4.);
    if let Ok(c) = letters.parse::<char>() {
        if let Some(g) = p.glyphs.get_mut(&c) {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!(" {c}")).size(23.).color(BLUE));
                ui.label(format!("U+{:04X}", c as u32));
                if ui.button(tr("desk.edit")).clicked() {
                    desk.edit = true;
                }
            });
            egui::Grid::new("glyph-props")
                .min_col_width(65.)
                .show(ui, |ui| {
                    for (key, v, min, max) in [
                        ("fs.height", &mut g.height, 1, 4000),
                        ("fs.base", &mut g.baseline, -2000, 2000),
                        ("fs.left", &mut g.left, -2000, 2000),
                        ("fs.right", &mut g.right, -2000, 2000),
                    ] {
                        ui.label(tr(key));
                        ui.add(egui::DragValue::new(v).range(min..=max));
                        ui.end_row();
                    }
                    ui.label(tr("desk.advance"));
                    ui.label(format!("{:.0}", board::advance(g)));
                    ui.end_row();
                });
            if let Ok(path) = BezPath::from_svg(&g.path) {
                let contours = path
                    .elements()
                    .iter()
                    .filter(|el| matches!(el, kurbo::PathEl::ClosePath))
                    .count();
                ui.small(format!(
                    "{} {} · {} {}",
                    contours,
                    tr("desk.contours"),
                    path.elements().len() - contours,
                    tr("desk.nodes")
                ));
            }
        }
    } else {
        ui.label(tr("desk.select"));
    }
    header(ui, &tr("desk.masters"));
    for (name, pin) in [
        ("400 × 100", Some(&*p)),
        ("900 × 100", masters[0]),
        ("400 × 75", masters[1]),
        ("900 × 75", masters[2]),
    ] {
        if let Some(font) = pin {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(12., 14.), Sense::hover());
                ui.painter().circle_filled(r.center(), 4., BLUE);
                ui.label(name);
                ui.weak(format!("{} {}", font.glyphs.len(), tr("desk.glyph_count")));
            });
        }
    }
    if masters[0].is_some() {
        ui.spacing_mut().slider_width = 86.;
        ui.add(egui::Slider::new(weight, 400..=900).text("wght"));
        if dual {
            ui.add(egui::Slider::new(width, 75..=100).text("wdth"));
        }
    }
}
pub(super) fn show(
    src: &Arc<Source>,
    ui: &mut egui::Ui,
    p: &mut Project,
    letters: &mut String,
    desk: &mut Desk,
    cache: &mut BTreeMap<char, (Arc<str>, TextureHandle)>,
    history: &[(char, Arc<Project>)],
    master: Option<&Project>,
    narrow: &[Option<Arc<Project>>; 2],
    weight: &mut i32,
    width: &mut i32,
    dual: bool,
) {
    let reference = repertoire::reference(&mut desk.rep, src);
    let src = &reference;
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut desk.rep.active, false, tr("desk.grid"));
        ui.selectable_value(&mut desk.rep.active, true, tr("rep.set"));
        ui.toggle_value(&mut desk.rules.open, tr("rules.title"));
        if desk.rep.active {
            repertoire::toolbar(ui, desk, src);
        }
    });
    if desk.rules.open {
        desk.rules
            .show(ui, p, letters, &mut desk.text, &mut desk.live);
    }
    let changed: std::collections::BTreeSet<_> = history.iter().map(|(c, _)| *c).collect();
    let mut counts = [0; 8];
    let mut keys = vec![];
    for &c in p.glyphs.keys() {
        counts[0] += 1;
        let cat = category(c);
        if let Some(n) = counts.get_mut(cat) {
            *n += 1;
        }
        let color = p.colors.contains_key(&c);
        let edited = changed.contains(&c);
        counts[6] += usize::from(color);
        counts[7] += usize::from(edited);
        if (desk.group == 0
            || desk.group == cat
            || (desk.group == 6 && color)
            || (desk.group == 7 && edited))
            && matches_query(c, &desk.query)
        {
            keys.push(c);
        }
    }
    ui.horizontal_wrapped(|ui| {
        if desk.rep.active {
            return;
        }
        ui.strong(&p.family);
        ui.separator();
        ui.label(format!(
            "{} / {} {}",
            keys.len(),
            p.glyphs.len(),
            tr("desk.glyph_count")
        ));
        ui.add(
            egui::TextEdit::singleline(&mut desk.query)
                .desired_width(130.)
                .hint_text(tr("desk.search"))
                .char_limit(32),
        );
        if ui.small_button("×").clicked() {
            desk.query.clear();
            desk.group = 0;
        }
        ui.spacing_mut().slider_width = 78.;
        ui.add(
            egui::Slider::new(&mut desk.size, 68.0..=132.)
                .show_value(false)
                .text(tr("desk.grid")),
        );
        if ui
            .add_enabled(
                letters
                    .parse::<char>()
                    .is_ok_and(|c| p.glyphs.contains_key(&c)),
                egui::Button::new(tr("desk.open")),
            )
            .clicked()
        {
            desk.edit = true;
        }
    });
    let reserve = if desk.rules.open { 580. } else { 425. };
    let h = (ui.ctx().content_rect().height() - reserve).clamp(250., 512.);
    let w = ui.available_width();
    let left = if w >= 900. { 178. } else { 151. };
    let right = if w >= 900. { 211. } else { 185. };
    let middle = (w - left - right - 6.).max(180.);
    egui::Frame::new()
        .fill(LINE)
        .inner_margin(1.)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(1., 0.);
            ui.horizontal_top(|ui| {
                for (i, col) in [left, middle, right].into_iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(vec2(col, h), Sense::hover());
                    ui.painter().rect_filled(rect, 0., C::WHITE);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                            ui.spacing_mut().item_spacing = vec2(0., 0.);
                            ui.style_mut().visuals = egui::Visuals::light();
                            match i {
                                0 if desk.rep.active => repertoire::list(ui, desk, h),
                                1 if desk.rep.active => {
                                    repertoire::sheet(ui, p, letters, desk, cache, h, src)
                                }
                                0 => {
                                    egui::ScrollArea::vertical()
                                        .id_salt("tree")
                                        .show(ui, |ui| tree(ui, desk, &counts, h));
                                }
                                1 => overview(ui, p, letters, desk, &keys, cache, h),
                                _ => {
                                    egui::ScrollArea::vertical()
                                        .id_salt("props")
                                        .show(ui, |ui| {
                                            ui.set_width(right - 14.);
                                            if desk.rep.active {
                                                repertoire::missing(ui, p, letters, desk, src);
                                            }
                                            inspector(
                                                ui,
                                                p,
                                                letters,
                                                desk,
                                                [
                                                    master,
                                                    narrow[0].as_deref(),
                                                    narrow[1].as_deref(),
                                                ],
                                                weight,
                                                width,
                                                dual,
                                            );
                                        });
                                }
                            }
                        },
                    );
                }
            });
        });
    ui.horizontal_wrapped(|ui| {
        ui.strong(tr("desk.preview"));
        ui.checkbox(&mut desk.live.enabled, "OpenType");
        if desk.live.enabled {
            desk.live.styles(ui, p);
        }
        ui.add(
            egui::DragValue::new(&mut desk.scale)
                .range(18.0..=100.)
                .suffix(" px"),
        );
        ui.add(
            egui::TextEdit::singleline(&mut desk.text)
                .desired_width((w - 440.).max(120.))
                .char_limit(128),
        );
    });
    if !desk.live.show(ui, p, &desk.text, desk.scale) {
        board::strip(ui, p, &desk.text, desk.scale, &mut desk.proof);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typography_categories_and_search() {
        assert_eq!(category('Á'), 1);
        assert_eq!(category('ç'), 2);
        assert_eq!(category('5'), 3);
        assert!(matches_query('A', "U+0041"));
        assert!(!matches_query('B', "U+0041"));
        assert!(!matches_query('0', "U+0041"));
        assert!(matches_query('A', "u+0041"));
    }
}

#[cfg(test)]
impl Desk {
    pub(super) fn rules_example(&mut self, p: &mut Project) {
        self.rules.example(p);
        self.live.example(p);
        self.text = "AE   AETHER   ae   aeon".into();
    }
    pub(super) fn anchor_example(&mut self, p: &Project) {
        self.anchor = 1;
        self.text = "R Ŕ   RÉGUA   ŔŔ".into();
        self.live.example(p);
    }
    pub(super) fn sample() -> Self {
        Self {
            group: 1,
            text: "Design Studio 2026".into(),
            ..Default::default()
        }
    }
}
