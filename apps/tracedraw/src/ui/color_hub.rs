//! The Colour hub (Colours menu): a panel for colour harmonies, after
//! the owner's references. Three ways at the top (RGB, RYB, Image); a row
//! of harmony rules; an RGB disc or an RYB ring with a mark for each
//! colour of the harmony (the hollow one is the base, dragged to turn
//! the harmony; a click on the wheel puts the base there), with a
//! swap button and an eyedropper over it; a slider (brightness in RGB,
//! darker to lighter in RYB); the colours with their codes; Edit and
//! Save. In Image the colours are taken from a picture, a mark on it for
//! each, dragged to sample another spot. Saved harmonies are listed under
//! Palettes (compact rows or cards), and the colours last given to
//! objects under History.
//!
//! A click on a colour gives it to the fill of the selected objects (or
//! takes it as the brush colour, as a palette click does), a right-click
//! to their outline.

use crate::app::App;
use crate::i18n::{tr, trf};
use egui::{pos2, vec2, Color32, Pos2, Rect, Sense, Stroke, Ui};
use serde::{Deserialize, Serialize};
use tracedraw_core::{Color, Fill};

/// How many colours History keeps.
pub const HISTORY: usize = 16;

/// A harmony kept with Save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HubPalette {
    pub name: String,
    pub colors: Vec<Color>,
}

/// The wheel the harmony is laid on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Rgb,
    Ryb,
    Image,
}

/// A harmony rule: where its colours sit round the wheel from the base
/// (degrees, the way the hues run), or tints along the base's radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    pub key: &'static str,
    pub offsets: &'static [f64],
    /// Tints: the colours lie on the base's radius toward the middle.
    pub shades: bool,
    /// Drawn as a polygon in its button (else marks round the ring).
    pub polygon: bool,
}

/// The rules in the order of the row.
pub const RULES: [Rule; 13] = [
    Rule {
        key: "color_hub.rule_complementary",
        offsets: &[0.0, 180.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_analogous2",
        offsets: &[0.0, -30.0],
        shades: false,
        polygon: false,
    },
    Rule {
        key: "color_hub.rule_analogous3",
        offsets: &[0.0, -30.0, 30.0],
        shades: false,
        polygon: false,
    },
    Rule {
        key: "color_hub.rule_analogous4",
        offsets: &[0.0, -30.0, -60.0, 30.0],
        shades: false,
        polygon: false,
    },
    Rule {
        key: "color_hub.rule_split_narrow",
        offsets: &[0.0, 160.0, 200.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_split",
        offsets: &[0.0, 150.0, 210.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_triad",
        offsets: &[0.0, 120.0, 240.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_double_split",
        offsets: &[0.0, 150.0, 210.0, 60.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_square",
        offsets: &[0.0, 90.0, 180.0, 270.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_rectangle",
        offsets: &[0.0, 60.0, 180.0, 240.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_pentagon",
        offsets: &[0.0, 72.0, 144.0, 216.0, 288.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_hexagon",
        offsets: &[0.0, 60.0, 120.0, 180.0, 240.0, 300.0],
        shades: false,
        polygon: true,
    },
    Rule {
        key: "color_hub.rule_shades",
        offsets: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        shades: true,
        polygon: false,
    },
];

/// A picture the Image way takes its colours from: a small copy to
/// sample and the texture shown.
#[derive(Clone)]
pub struct HubImage {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<[u8; 3]>,
    /// Made the first time the picture is shown.
    pub texture: Option<egui::TextureHandle>,
}

impl std::fmt::Debug for HubImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HubImage({}x{})", self.w, self.h)
    }
}

/// The panel's state.
#[derive(Debug, Clone)]
pub struct HubState {
    pub mode: Mode,
    pub rule: usize,
    /// The base's hue (degrees, RGB: HSB hue; RYB: the place on the ring
    /// from red, clockwise) and its distance from the middle (RGB, 0..1).
    pub hue: f64,
    pub radius: f64,
    /// RGB: brightness, 0..1.
    pub value: f64,
    /// RYB: -1 darker .. 1 lighter.
    pub light: f64,
    /// The colour picked below the wheel (for Edit).
    pub chosen: usize,
    /// Colours changed with Edit, by place; cleared when the harmony moves.
    pub edits: Vec<Option<Color>>,
    pub editing: bool,
    pub live_updates: bool,
    pending_history: Option<(u64, Color)>,
    /// The mark a drag holds.
    pub drag: Option<usize>,
    /// The eyedropper was pressed: the next sampled colour is the base.
    pub sampling: Option<Option<Color>>,
    pub image: Option<HubImage>,
    /// The marks on the picture, 0..1 across and down.
    pub image_marks: Vec<(f32, f32)>,
    /// Where the panel is this frame (`None` while hidden): pictures
    /// dragged from the drawing or files from outside are let go there.
    pub drop_rect: Option<egui::Rect>,
    pub show_palettes: bool,
    pub cards: bool,
}

impl Default for HubState {
    fn default() -> Self {
        // A yellow base, as in the references (#FFE317).
        HubState {
            mode: Mode::Rgb,
            rule: 0,
            hue: 53.0,
            radius: 0.91,
            value: 1.0,
            light: 0.0,
            chosen: 0,
            edits: Vec::new(),
            editing: false,
            live_updates: false,
            pending_history: None,
            drag: None,
            sampling: None,
            image: None,
            image_marks: Vec::new(),
            drop_rect: None,
            show_palettes: false,
            cards: false,
        }
    }
}

/// The RYB ring's colours, every 30 degrees clockwise from red (on the
/// left of the ring): red, orange, yellow (at the top), green, blue (at
/// the right and below), violet (at the bottom), magenta.
const RYB: [[u8; 3]; 12] = [
    [0xEB, 0x16, 0x00],
    [0xE9, 0x49, 0x02],
    [0xE9, 0x8D, 0x03],
    [0xEB, 0xD0, 0x00],
    [0xBB, 0xD6, 0x15],
    [0x6A, 0xB7, 0x34],
    [0x3C, 0x8E, 0xAF],
    [0x1A, 0x5C, 0xE0],
    [0x01, 0x3F, 0xEA],
    [0x58, 0x00, 0xEB],
    [0x9C, 0x0A, 0xB8],
    [0xC8, 0x10, 0x5E],
];

/// The RYB colour at `deg` round the ring.
pub fn ryb_color(deg: f64) -> [f32; 3] {
    let d = deg.rem_euclid(360.0) / 30.0;
    let i = d.floor() as usize % 12;
    let t = (d - d.floor()) as f32;
    let (a, b) = (RYB[i], RYB[(i + 1) % 12]);
    let mix = |k: usize| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t) / 255.0;
    [mix(0), mix(1), mix(2)]
}

fn rgb(c: [f32; 3]) -> Color {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgb8(ch(c[0]), ch(c[1]), ch(c[2]))
}

fn c32(c: Color) -> Color32 {
    let [r, g, b] = c.to_rgb8();
    Color32::from_rgb(r, g, b)
}

/// A colour's code as the references show it (#FFE317).
pub fn code(c: Color) -> String {
    c.to_hex().to_uppercase()
}

impl HubState {
    pub fn rule(&self) -> &'static Rule {
        &RULES[self.rule.min(RULES.len() - 1)]
    }

    /// The marks of the harmony: hue and distance from the middle.
    pub fn marks(&self) -> Vec<(f64, f64)> {
        let r = self.rule();
        let n = r.offsets.len();
        if r.shades {
            return (0..n)
                .map(|i| (self.hue, self.radius * (1.0 - i as f64 / n as f64)))
                .collect();
        }
        r.offsets
            .iter()
            .map(|o| ((self.hue + o).rem_euclid(360.0), self.radius))
            .collect()
    }

    /// The colour of a mark at hue `h` and distance `r`.
    pub fn mark_color(&self, h: f64, r: f64) -> Color {
        match self.mode {
            Mode::Ryb => {
                let c = ryb_color(h);
                // Tints toward white for the shades rule (r < 1 there).
                let tint = if self.rule().shades {
                    (1.0 - r / self.radius.max(1e-6)) as f32
                } else {
                    0.0
                };
                let l = self.light as f32;
                let mut out = [0.0; 3];
                for k in 0..3 {
                    let v = c[k] + (1.0 - c[k]) * tint;
                    out[k] = if l >= 0.0 {
                        v + (1.0 - v) * l * 0.8
                    } else {
                        v * (1.0 + l * 0.8)
                    };
                }
                rgb(out)
            }
            _ => Color::from_hsb(h, r, self.value),
        }
    }

    /// The colours of the harmony, Edit's changes in.
    pub fn colors(&self) -> Vec<Color> {
        if self.mode == Mode::Image {
            return self.image_colors();
        }
        self.marks()
            .iter()
            .enumerate()
            .map(|(i, (h, r))| {
                self.edits
                    .get(i)
                    .copied()
                    .flatten()
                    .unwrap_or_else(|| self.mark_color(*h, *r))
            })
            .collect()
    }

    /// The colours under the picture's marks (a 5 by 5 average each).
    pub fn image_colors(&self) -> Vec<Color> {
        let Some(img) = &self.image else {
            return Vec::new();
        };
        self.image_marks
            .iter()
            .enumerate()
            .map(|(i, (x, y))| {
                if let Some(Some(c)) = self.edits.get(i) {
                    return *c;
                }
                sample(img, *x, *y)
            })
            .collect()
    }

    /// The harmony moved: Edit's changes no longer fit it.
    fn moved(&mut self) {
        self.edits.clear();
    }

    /// Take `c` as the base (the eyedropper, a colour of History).
    pub fn set_base(&mut self, c: Color) {
        let (h, s, v) = c.to_hsb();
        match self.mode {
            Mode::Ryb => {
                // The nearest place on the ring.
                let [r, g, b] = c.to_rgb8();
                let mut best = (f32::INFINITY, 0.0);
                for d in 0..360 {
                    let q = ryb_color(d as f64);
                    let e = (q[0] * 255.0 - r as f32).powi(2)
                        + (q[1] * 255.0 - g as f32).powi(2)
                        + (q[2] * 255.0 - b as f32).powi(2);
                    if e < best.0 {
                        best = (e, d as f64);
                    }
                }
                self.hue = best.1;
            }
            _ => {
                self.hue = h;
                self.radius = s.clamp(0.0, 1.0);
                self.value = v.clamp(0.0, 1.0);
            }
        }
        self.moved();
    }
}

/// The colour of a picture at (`x`, `y`), 0..1 across and down.
fn sample(img: &HubImage, x: f32, y: f32) -> Color {
    let cx = (x.clamp(0.0, 1.0) * (img.w - 1) as f32).round() as isize;
    let cy = (y.clamp(0.0, 1.0) * (img.h - 1) as f32).round() as isize;
    let (mut s, mut n) = ([0u32; 3], 0u32);
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (px, py) = (cx + dx, cy + dy);
            if px < 0 || py < 0 || px >= img.w as isize || py >= img.h as isize {
                continue;
            }
            let p = img.pixels[py as usize * img.w + px as usize];
            for k in 0..3 {
                s[k] += p[k] as u32;
            }
            n += 1;
        }
    }
    let n = n.max(1);
    Color::rgb8((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8)
}

/// The main colours of a picture, at most `k`, the most covering first.
/// The colours are counted in bins (32 steps a channel); bins of a
/// sliver of the picture (anti-aliased edges, noise) are left out. The
/// first colour is the most common; each next one is the colour farthest
/// from those taken, weighted by how much it covers, so a big patch of
/// one colour does not take two places and a small but distinct patch
/// (a yellow among beige, red and blue) is not lost. The groups are then
/// settled by a few rounds of k-means over the bins.
pub fn main_colors(px: &[[f32; 3]], k: usize) -> Vec<[f32; 3]> {
    use std::collections::HashMap;
    let mut bins: HashMap<u32, (f64, [f64; 3])> = HashMap::new();
    for p in px {
        let key = ((p[0] as u32 >> 3) << 10) | ((p[1] as u32 >> 3) << 5) | (p[2] as u32 >> 3);
        let e = bins.entry(key).or_insert((0.0, [0.0; 3]));
        e.0 += 1.0;
        for c in 0..3 {
            e.1[c] += p[c] as f64;
        }
    }
    let total = px.len().max(1) as f64;
    let least = (total * 0.004).max(1.0);
    let mut cand: Vec<(f64, [f64; 3])> = bins
        .into_values()
        .filter(|(n, _)| *n >= least)
        .map(|(n, s)| (n, [s[0] / n, s[1] / n, s[2] / n]))
        .collect();
    if cand.is_empty() {
        return Vec::new();
    }
    cand.sort_by(|a, b| b.0.total_cmp(&a.0));
    let d2 = |a: &[f64; 3], b: &[f64; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>();
    let mut centres: Vec<[f64; 3]> = vec![cand[0].1];
    // A colour between two taken ones (on the line from one to the other,
    // away from both ends) is where they meet, a soft edge, not a colour
    // of its own.
    let between = |c: &[f64; 3], centres: &[[f64; 3]]| {
        centres.iter().enumerate().any(|(i, a)| {
            centres[i + 1..].iter().any(|b| {
                let ab: Vec<f64> = (0..3).map(|k| b[k] - a[k]).collect();
                let len2: f64 = ab.iter().map(|v| v * v).sum();
                if len2 < 1.0 {
                    return false;
                }
                let t = (0..3).map(|k| (c[k] - a[k]) * ab[k]).sum::<f64>() / len2;
                let off: f64 = (0..3).map(|k| (c[k] - (a[k] + t * ab[k])).powi(2)).sum();
                (0.08..=0.92).contains(&t) && off < 18.0 * 18.0
            })
        })
    };
    while centres.len() < k {
        let next = cand
            .iter()
            .filter(|(_, c)| !between(c, &centres))
            .map(|(n, c)| {
                let far = centres.iter().map(|q| d2(c, q)).fold(f64::INFINITY, f64::min);
                (far * n.sqrt(), *c, far)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        // Nothing left that differs (closer than about 24 levels).
        match next {
            Some((_, c, far)) if far > 24.0 * 24.0 => centres.push(c),
            _ => break,
        }
    }
    for _ in 0..8 {
        let mut sum = vec![(0.0f64, [0.0f64; 3]); centres.len()];
        for (n, c) in &cand {
            let j = (0..centres.len())
                .min_by(|a, b| d2(c, &centres[*a]).total_cmp(&d2(c, &centres[*b])))
                .unwrap_or(0);
            sum[j].0 += n;
            for k in 0..3 {
                sum[j].1[k] += c[k] * n;
            }
        }
        for (j, (n, s)) in sum.iter().enumerate() {
            if *n > 0.0 {
                centres[j] = [s[0] / n, s[1] / n, s[2] / n];
            }
        }
    }
    centres
        .into_iter()
        .map(|c| [c[0] as f32, c[1] as f32, c[2] as f32])
        .collect()
}

/// Where the main colours of `pixels` are: up to `k` places (0..1), one
/// for each colour [`main_colors`] finds, on a pixel of that colour inside
/// a patch of it.
pub fn main_color_places(w: usize, h: usize, pixels: &[[u8; 3]], k: usize) -> Vec<(f32, f32)> {
    if w == 0 || h == 0 || pixels.len() < w * h || k == 0 {
        return Vec::new();
    }
    let px: Vec<[f32; 3]> = pixels
        .iter()
        .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
        .collect();
    let centres = main_colors(&px, k);
    // For each group, of the pixels close to its colour, the one nearest
    // the middle of where they lie (so a mark sits inside a patch of the
    // colour, not on its edge).
    centres
        .iter()
        .map(|c| {
            let d = |p: &[f32; 3]| {
                (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)
            };
            let least = px.iter().map(d).fold(f32::INFINITY, f32::min);
            let near_enough = least + 24.0 * 24.0;
            let (mut sx, mut sy, mut n) = (0.0f64, 0.0f64, 0.0f64);
            for (i, p) in px.iter().enumerate() {
                if d(p) <= near_enough {
                    sx += (i % w) as f64;
                    sy += (i / w) as f64;
                    n += 1.0;
                }
            }
            let (mx, my) = (sx / n.max(1.0), sy / n.max(1.0));
            let mut best = (f64::INFINITY, 0usize);
            for (i, p) in px.iter().enumerate() {
                if d(p) <= near_enough {
                    let e = ((i % w) as f64 - mx).powi(2) + ((i / w) as f64 - my).powi(2);
                    if e < best.0 {
                        best = (e, i);
                    }
                }
            }
            let (x, y) = (best.1 % w, best.1 / w);
            (
                x as f32 / (w - 1).max(1) as f32,
                y as f32 / (h - 1).max(1) as f32,
            )
        })
        .collect()
}

// --- Look -----------------------------------------------------------

/// The panel's own shades, after the references (dark in both themes'
/// panels, which are the reference's).
fn dark() -> Color32 {
    if crate::theme::theme().is_dark() {
        Color32::from_rgb(0x1E, 0x1E, 0x1E)
    } else {
        Color32::from_rgb(0xE4, 0xE4, 0xE4)
    }
}
fn mid() -> Color32 {
    if crate::theme::theme().is_dark() {
        Color32::from_rgb(0x30, 0x30, 0x30)
    } else {
        Color32::from_rgb(0xF2, 0xF2, 0xF2)
    }
}
fn ink() -> Color32 {
    crate::theme::Tokens::text()
}
fn dim() -> Color32 {
    crate::theme::Tokens::text_dim()
}

/// The panel.
pub fn color_hub(app: &mut App, ui: &mut Ui) {
    crate::ui::color_docker::proof_notice(app, ui);
    take_sampled(app);
    // Pictures of the drawing dragged here, or picture files from
    // outside, are let go anywhere on the panel (the owner's request); a
    // frame shows it while they are over it.
    let area = ui.max_rect().intersect(ui.clip_rect());
    app.color_hub.drop_rect = Some(area);
    let files_over = ui.ctx().input(|i| !i.raw.hovered_files.is_empty())
        && app.pointer_screen.is_some_and(|p| area.contains(p));
    if (app.transforming() && app.color_hub_drop_target()) || files_over {
        ui.painter().rect_stroke(
            area.shrink(1.0),
            3.0,
            Stroke::new(2.0, crate::theme::Tokens::SELECTION),
            egui::StrokeKind::Inside,
        );
    }
    let w = ui.available_width().min(460.0);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let seg_w = (w - 40.0).max(150.0);
        segmented(app, ui, seg_w);
        // Palettes: a grid of four squares, drawn (no bundled font has
        // the sign).
        let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
        let on = app.color_hub.show_palettes;
        if on || resp.hovered() {
            ui.painter().rect_filled(r, 4.0, mid());
        }
        let col = if on || resp.hovered() { ink() } else { dim() };
        for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let c = r.center() + vec2(dx * 3.5, dy * 3.5);
            ui.painter().rect_stroke(
                Rect::from_center_size(c, vec2(5.5, 5.5)),
                1.0,
                Stroke::new(1.2, col),
                egui::StrokeKind::Inside,
            );
        }
        if resp.on_hover_text(tr("color_hub.palettes")).clicked() {
            app.color_hub.show_palettes = !app.color_hub.show_palettes;
        }
    });
    ui.add_space(8.0);
    if app.color_hub.show_palettes {
        palettes(app, ui, w);
        return;
    }
    if app.color_hub.mode != Mode::Image {
        rules_row(app, ui, w);
        ui.add_space(6.0);
        wheel(app, ui, w);
    } else {
        image_area(app, ui, w);
    }
    ui.add_space(6.0);
    slider(app, ui, w);
    if !ui.input(|i| i.pointer.any_down()) {
        finish_history(app);
    }
    ui.add_space(10.0);
    swatches(app, ui, w);
    ui.add_space(10.0);
    if app.color_hub.mode != Mode::Image {
        ui.checkbox(
            &mut app.color_hub.live_updates,
            tr("color_hub.live_updates"),
        )
        .on_hover_text(tr("color_hub.live_updates_tip"));
        if ui
            .add_enabled(
                can_apply(app),
                egui::Button::new(tr("color_hub.apply_changes")).min_size(vec2(w, 24.0)),
            )
            .on_hover_text(tr("color_hub.apply_changes_tip"))
            .on_disabled_hover_text(tr("color_hub.apply_changes_tip"))
            .clicked()
        {
            apply_chosen(app, false);
        }
        ui.add_space(6.0);
    }
    edit_save(app, ui, w);
    if app.color_hub.editing {
        editor(app, ui);
    }
    ui.add_space(10.0);
    history(app, ui, w);
}

/// The eyedropper's colour, once sampled, becomes the base.
fn take_sampled(app: &mut App) {
    if let Some(before) = app.color_hub.sampling {
        if let Some(c) = app.eyedropper_color.filter(|c| Some(*c) != before) {
            app.color_hub.set_base(c);
            app.color_hub.sampling = None;
            app.set_tool(crate::tools::Tool::Pick);
        }
    }
}

/// RGB | RYB | IMAGE: a pill, the chosen part darker.
fn segmented(app: &mut App, ui: &mut Ui, w: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    let p = ui.painter();
    p.rect(
        rect,
        15.0,
        mid(),
        Stroke::new(1.0, dark()),
        egui::StrokeKind::Inside,
    );
    let parts = [
        (Mode::Rgb, "RGB".to_string()),
        (Mode::Ryb, "RYB".to_string()),
        (Mode::Image, tr("color_hub.image").to_uppercase()),
    ];
    let pw = rect.width() / 3.0;
    for (i, (m, label)) in parts.into_iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(rect.left() + pw * i as f32, rect.top()),
            vec2(pw, rect.height()),
        );
        let resp = ui
            .interact(r, ui.id().with(("hub_mode", i)), Sense::click())
            .on_hover_text(tr("color_hub.mode_tip"));
        let on = app.color_hub.mode == m;
        if on {
            let cr = egui::CornerRadius {
                nw: if i == 0 { 15 } else { 0 },
                sw: if i == 0 { 15 } else { 0 },
                ne: if i == 2 { 15 } else { 0 },
                se: if i == 2 { 15 } else { 0 },
            };
            ui.painter().rect_filled(r.shrink(1.0), cr, dark());
        }
        if i > 0 {
            ui.painter().line_segment(
                [
                    pos2(r.left(), r.top() + 1.0),
                    pos2(r.left(), r.bottom() - 1.0),
                ],
                Stroke::new(1.0, dark()),
            );
        }
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(13.0),
            if on { ink() } else { dim() },
        );
        if resp.clicked() && !on {
            // The base colour stays when the wheel changes.
            let base = app.color_hub.colors().first().copied();
            app.color_hub.mode = m;
            if let (Some(c), true) = (base, m != Mode::Image) {
                app.color_hub.set_base(c);
            }
            app.color_hub.edits.clear();
            app.color_hub.chosen = 0;
        }
    }
}

/// The harmony rules, one round button each.
fn rules_row(app: &mut App, ui: &mut Ui, w: f32) {
    let n = RULES.len() as f32;
    let size = ((w - 4.0) / n).clamp(20.0, 34.0);
    egui::ScrollArea::horizontal()
        .id_salt("hub_rules")
        .max_width(w)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (i, r) in RULES.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
                    let on = app.color_hub.rule == i;
                    rule_pic(ui.painter(), rect, r, on, resp.hovered());
                    if resp.on_hover_text(tr(r.key)).clicked() && !on {
                        app.color_hub.rule = i;
                        app.color_hub.moved();
                        app.color_hub.chosen = 0;
                    }
                }
            });
        });
}

/// A rule's button: a ring of dashes, the rule's places lit on it, joined
/// as a polygon; the chosen one white in a circle.
fn rule_pic(p: &egui::Painter, rect: Rect, rule: &Rule, on: bool, hover: bool) {
    let c = rect.center();
    let r = rect.width() * 0.34;
    let lit = if on {
        ink()
    } else if hover {
        ink().gamma_multiply(0.8)
    } else {
        dim()
    };
    let faint = dim().gamma_multiply(0.45);
    if on {
        p.circle_stroke(c, rect.width() * 0.46, Stroke::new(1.3, ink()));
    }
    // The base at the top, the hues running clockwise on the button.
    let at = |deg: f64, rr: f32| {
        let a = (-90.0 + deg).to_radians() as f32;
        c + vec2(a.cos(), a.sin()) * rr
    };
    for k in 0..12 {
        let a0 = k as f64 * 30.0 + 4.0;
        let a1 = a0 + 22.0;
        p.line_segment([at(a0, r), at(a1, r)], Stroke::new(2.0, faint));
    }
    if rule.shades {
        for i in 0..5 {
            p.circle_filled(at(0.0, r * (1.0 - i as f32 * 0.22)), 1.6, lit);
        }
        return;
    }
    let pts: Vec<Pos2> = rule.offsets.iter().map(|o| at(*o, r)).collect();
    for o in rule.offsets {
        p.line_segment([at(o - 11.0, r), at(o + 11.0, r)], Stroke::new(3.0, lit));
    }
    if rule.polygon {
        if pts.len() == 2 {
            p.line_segment([pts[0], pts[1]], Stroke::new(1.2, lit));
        } else {
            // Round the ring in the order of the places.
            let mut sorted: Vec<(f64, Pos2)> = rule
                .offsets
                .iter()
                .map(|o| (o.rem_euclid(360.0), at(*o, r)))
                .collect();
            sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut line: Vec<Pos2> = sorted.iter().map(|s| s.1).collect();
            line.push(line[0]);
            p.add(egui::Shape::line(line, Stroke::new(1.2, lit)));
        }
    }
}

/// The wheel: the RGB disc or the RYB ring, its marks, the swap button
/// and the eyedropper.
fn wheel(app: &mut App, ui: &mut Ui, w: f32) {
    let side = (w - 16.0).clamp(160.0, 320.0);
    let (outer, _) = ui.allocate_exact_size(vec2(w, side + 8.0), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), vec2(side, side));
    let c = rect.center();
    let big = side / 2.0;
    let ryb = app.color_hub.mode == Mode::Ryb;
    // The ring's middle line in RYB; the marks of the disc sit at their
    // distance from the middle.
    let ring_w = big * 0.17;
    let ring_r = big - ring_w / 2.0;
    let tex = wheel_texture(ui.ctx(), ryb);
    ui.painter().image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        if ryb {
            Color32::WHITE
        } else {
            Color32::from_gray((app.color_hub.value.clamp(0.0, 1.0) * 255.0).round() as u8)
        },
    );
    // Hue to the screen: RGB counterclockwise from red on the right; RYB
    // clockwise from red on the left.
    let place = |h: f64, r: f64| -> Pos2 {
        if ryb {
            let a = (180.0 - h).to_radians() as f32;
            c + vec2(a.cos(), -a.sin()) * ring_r
        } else {
            let a = h.to_radians() as f32;
            c + vec2(a.cos(), -a.sin()) * (r as f32 * big)
        }
    };
    let from_screen = |p: Pos2| -> (f64, f64) {
        let d = p - c;
        let a = (-d.y).atan2(d.x).to_degrees() as f64;
        if ryb {
            ((180.0 - a).rem_euclid(360.0), 1.0)
        } else {
            (
                a.rem_euclid(360.0),
                ((d.length() / big) as f64).clamp(0.0, 1.0),
            )
        }
    };
    let resp = ui
        .interact(rect, ui.id().with("hub_wheel"), Sense::click_and_drag())
        .on_hover_text(tr("color_hub.wheel_tip"));
    let marks = app.color_hub.marks();
    let pts: Vec<Pos2> = marks.iter().map(|(h, r)| place(*h, *r)).collect();
    if resp.drag_started() || resp.clicked() {
        let at = ui
            .input(|i| i.pointer.press_origin())
            .or_else(|| resp.interact_pointer_pos())
            .unwrap_or(c);
        let hit = pts
            .iter()
            .enumerate()
            .map(|(i, q)| (i, (*q - at).length()))
            .filter(|(_, d)| *d <= 14.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        app.color_hub.drag = Some(hit.unwrap_or(0));
        app.color_hub.chosen = hit.unwrap_or(0);
    }
    if let (Some(i), Some(at)) = (app.color_hub.drag, resp.interact_pointer_pos()) {
        if resp.dragged() || resp.clicked() || resp.drag_started() {
            let (h, r) = from_screen(at);
            let st = &mut app.color_hub;
            let rule = st.rule();
            let off = if rule.shades {
                0.0
            } else {
                rule.offsets.get(i).copied().unwrap_or(0.0)
            };
            let hue = (h - off).rem_euclid(360.0);
            if (hue - st.hue).abs() > 1e-9 || (!ryb && (r - st.radius).abs() > 1e-9) {
                st.hue = hue;
                if !ryb {
                    // A tint's mark gives the base's distance back.
                    let n = rule.offsets.len() as f64;
                    let k = if rule.shades { 1.0 - i as f64 / n } else { 1.0 };
                    st.radius = (r / k.max(0.05)).clamp(0.0, 1.0);
                }
                st.moved();
                apply_chosen(app, true);
            }
        }
    }
    if resp.drag_stopped() || (!resp.dragged() && !resp.drag_started()) {
        app.color_hub.drag = None;
    }
    // The marks: the base hollow, the others filled in a darker shade of
    // their colour.
    let colors = app.color_hub.colors();
    let marks = app.color_hub.marks();
    let p = ui.painter();
    for (i, (h, r)) in marks.iter().enumerate().rev() {
        let q = place(*h, *r);
        let col = colors.get(i).copied().unwrap_or(Color::BLACK);
        if i == 0 {
            p.circle_stroke(q, 9.5, Stroke::new(2.0, Color32::from_gray(245)));
            p.circle_stroke(q, 11.0, Stroke::new(0.8, Color32::from_black_alpha(90)));
        } else {
            let [cr, cg, cb] = col.to_rgb8();
            let darker = Color32::from_rgb(
                (cr as f32 * 0.55) as u8,
                (cg as f32 * 0.55) as u8,
                (cb as f32 * 0.55) as u8,
            );
            p.circle_filled(q, 9.0, darker);
            p.circle_stroke(q, 9.0, Stroke::new(1.0, Color32::from_black_alpha(80)));
        }
    }
    // Swap (top left) and the eyedropper (top right).
    let btn = |ui: &mut Ui, at: Pos2, label: &str, tip: &str| {
        let r = Rect::from_center_size(at, vec2(22.0, 22.0));
        let resp = ui.interact(
            r,
            ui.id().with(("hub_btn", label.to_string())),
            Sense::click(),
        );
        let col = if resp.hovered() { ink() } else { dim() };
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(15.0),
            col,
        );
        resp.on_hover_text(tip.to_string()).clicked()
    };
    let corner = 10.0;
    if btn(
        ui,
        pos2(outer.left() + corner + 6.0, outer.top() + 12.0),
        "\u{2194}",
        &tr("color_hub.swap"),
    ) {
        app.color_hub.hue = (app.color_hub.hue + 180.0).rem_euclid(360.0);
        app.color_hub.moved();
        apply_chosen(app, true);
    }
    let er = Rect::from_center_size(
        pos2(outer.right() - corner - 6.0, outer.top() + 12.0),
        vec2(22.0, 22.0),
    );
    let eresp = ui.interact(er, ui.id().with("hub_eyedropper"), Sense::click());
    crate::ui::icons::draw(
        ui.painter(),
        er.shrink(2.0),
        crate::tools::Tool::ColorEyedropper,
        if eresp.hovered() || app.color_hub.sampling.is_some() {
            ink()
        } else {
            dim()
        },
    );
    if eresp.on_hover_text(tr("color_hub.eyedropper")).clicked() {
        app.color_hub.sampling = Some(app.eyedropper_color);
        app.docker_eyedropper();
        app.status = tr("color_hub.eyedropper_status");
    }
}

/// The disc (hue round, white in the middle) or the ring, drawn once.
fn wheel_texture(ctx: &egui::Context, ryb: bool) -> egui::TextureHandle {
    let id = egui::Id::new(("color_hub_wheel", ryb));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    const N: usize = 360;
    let mut img = egui::ColorImage::filled([N, N], Color32::TRANSPARENT);
    let c = (N as f32 - 1.0) / 2.0;
    let big = N as f32 / 2.0;
    let inner = big * (1.0 - 0.17);
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (x as f32 - c, y as f32 - c);
            let d = (dx * dx + dy * dy).sqrt();
            // One pixel of soft edge.
            let edge = (big - d).clamp(0.0, 1.0);
            if edge <= 0.0 {
                continue;
            }
            let a = (-dy).atan2(dx).to_degrees() as f64;
            let col = if ryb {
                let hole = (d - inner).clamp(0.0, 1.0);
                if hole <= 0.0 {
                    continue;
                }
                let h = (180.0 - a).rem_euclid(360.0);
                let q = ryb_color(h);
                // Faint lines between the twelve parts.
                let part = (h / 30.0).fract();
                let k = if !(0.012..=0.988).contains(&part) {
                    0.82
                } else {
                    1.0
                };
                let a8 = (edge * hole * 255.0) as u8;
                Color32::from_rgba_unmultiplied(
                    (q[0] * 255.0 * k) as u8,
                    (q[1] * 255.0 * k) as u8,
                    (q[2] * 255.0 * k) as u8,
                    a8,
                )
            } else {
                let s = (d / big).clamp(0.0, 1.0) as f64;
                let [r, g, b] = Color::from_hsb(a.rem_euclid(360.0), s, 1.0).to_rgb8();
                Color32::from_rgba_unmultiplied(r, g, b, (edge * 255.0) as u8)
            };
            img.pixels[y * N + x] = col;
        }
    }
    let t = ctx.load_texture(
        format!("color_hub_wheel_{ryb}"),
        img,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// The slider under the wheel: brightness from black to the base colour
/// (RGB), darker to lighter between two drops (RYB); hidden for Image.
fn slider(app: &mut App, ui: &mut Ui, w: f32) {
    if app.color_hub.mode == Mode::Image {
        return;
    }
    let ryb = app.color_hub.mode == Mode::Ryb;
    let (outer, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let pad = if ryb { 28.0 } else { 14.0 };
    let track = Rect::from_min_max(
        pos2(outer.left() + pad, outer.center().y - 1.5),
        pos2(outer.right() - pad, outer.center().y + 1.5),
    );
    let p = ui.painter();
    if ryb {
        p.rect_filled(track, 1.5, Color32::from_gray(225));
        p.rect_filled(
            Rect::from_min_max(track.min, pos2(track.center().x, track.max.y)),
            1.5,
            Color32::from_gray(20),
        );
        for (x, k) in [(outer.left() + 12.0, 0.6), (outer.right() - 12.0, 1.0)] {
            drop_pic(
                p,
                pos2(x, outer.center().y),
                if k < 1.0 { dim() } else { ink() },
            );
        }
    } else {
        let base = app
            .color_hub
            .mark_color(app.color_hub.hue, app.color_hub.radius);
        let (h, s, _) = base.to_hsb();
        let n = 32;
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            let r = Rect::from_min_max(
                pos2(track.left() + track.width() * t0, track.top()),
                pos2(track.left() + track.width() * t1 + 0.5, track.bottom()),
            );
            p.rect_filled(r, 0.0, c32(Color::from_hsb(h, s, t0 as f64)));
        }
    }
    let t = if ryb {
        (app.color_hub.light as f32 + 1.0) / 2.0
    } else {
        app.color_hub.value as f32
    };
    let knob = pos2(
        track.left() + track.width() * t.clamp(0.0, 1.0),
        track.center().y,
    );
    let resp = ui
        .interact(
            Rect::from_min_max(
                pos2(track.left() - 8.0, outer.top()),
                pos2(track.right() + 8.0, outer.bottom()),
            ),
            ui.id().with("hub_slider"),
            Sense::click_and_drag(),
        )
        .on_hover_text(tr("color_hub.slider_tip"));
    ui.painter()
        .circle_filled(knob, 8.0, Color32::from_gray(245));
    ui.painter()
        .circle_stroke(knob, 8.0, Stroke::new(0.8, Color32::from_black_alpha(80)));
    if let Some(at) = resp
        .interact_pointer_pos()
        .filter(|_| resp.dragged() || resp.clicked())
    {
        let t = ((at.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
        if ryb {
            app.color_hub.light = t * 2.0 - 1.0;
        } else {
            app.color_hub.value = t;
        }
        app.color_hub.moved();
        apply_chosen(app, true);
    }
}

/// A drop (the RYB slider's ends).
fn drop_pic(p: &egui::Painter, c: Pos2, col: Color32) {
    let pts = vec![
        c + vec2(0.0, -6.0),
        c + vec2(3.2, 0.5),
        c + vec2(2.4, 3.6),
        c + vec2(0.0, 4.6),
        c + vec2(-2.4, 3.6),
        c + vec2(-3.2, 0.5),
    ];
    p.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
}

/// The colours with their codes. A click gives one to the fill of the
/// selection (and picks it for Edit), a right-click to the outline.
fn swatches(app: &mut App, ui: &mut Ui, w: f32) {
    let colors = app.color_hub.colors();
    if colors.is_empty() {
        return;
    }
    let n = colors.len() as f32;
    let size = ((w - 16.0) / n - 8.0).clamp(22.0, 52.0);
    let gap = 7.0;
    let row_w = n * size + (n - 1.0) * gap;
    let (outer, _) = ui.allocate_exact_size(vec2(w, size + 20.0), Sense::hover());
    let left = outer.center().x - row_w / 2.0;
    for (i, c) in colors.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(left + i as f32 * (size + gap), outer.top()),
            vec2(size, size),
        );
        let resp = ui.interact(r, ui.id().with(("hub_swatch", i)), Sense::click());
        ui.painter().rect_filled(r, 6.0, c32(*c));
        if app.color_hub.chosen == i {
            ui.painter().rect_stroke(
                r.expand(2.0),
                7.0,
                Stroke::new(1.5, ink()),
                egui::StrokeKind::Outside,
            );
        }
        ui.painter().text(
            pos2(r.center().x, r.bottom() + 10.0),
            egui::Align2::CENTER_CENTER,
            code(*c),
            egui::FontId::proportional(if size < 34.0 { 8.0 } else { 10.0 }),
            dim(),
        );
        let resp = resp.on_hover_text(trf("color_hub.swatch_tip", &[("c", &code(*c))]));
        if resp.clicked() {
            app.color_hub.chosen = i;
            give(app, *c, false);
        }
        if resp.secondary_clicked() {
            app.color_hub.chosen = i;
            give(app, *c, true);
        }
        if resp.double_clicked() {
            app.color_hub.editing = true;
        }
    }
}

/// Give `c` to the selection's fill (or outline), and keep it in History.
fn give(app: &mut App, c: Color, outline: bool) {
    if outline {
        if !app.selection.is_empty() {
            app.apply_outline_color(Some(c));
        }
    } else if !app.selection.is_empty() || app.pixel_edit.is_some() {
        app.palette_fill(c);
    }
    remember(app, c);
}

fn can_apply(app: &App) -> bool {
    !app.selection.is_empty() && app.pixel_edit.is_none()
}

fn apply_chosen(app: &mut App, live: bool) {
    if !can_apply(app) || (live && !app.color_hub.live_updates) {
        return;
    }
    let Some(c) = app.color_hub.colors().get(app.color_hub.chosen).copied() else {
        return;
    };
    if live {
        // The frame loop ends the shared live fill on pointer release.
        app.apply_fill_live(Fill::Solid(c));
        app.color_hub.pending_history = app.live_fill.map(|(rev, _)| (rev, c));
    } else {
        app.apply_fill(Fill::Solid(c));
        remember(app, c);
    }
}

fn finish_history(app: &mut App) {
    if let Some((rev, c)) = app.color_hub.pending_history.take() {
        if rev == app.engine.revision() {
            remember(app, c);
        }
    }
}

fn remember(app: &mut App, c: Color) {
    let h = &mut app.settings.color_hub_history;
    h.retain(|x| *x != c);
    h.insert(0, c);
    h.truncate(HISTORY);
}

/// Edit and Save: round buttons whose outline runs through the colours.
fn edit_save(app: &mut App, ui: &mut Ui, w: f32) {
    let colors = app.color_hub.colors();
    let bw = ((w - 30.0) / 2.0).clamp(80.0, 170.0);
    let (outer, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    let left = outer.center().x - bw - 6.0;
    for (k, key) in ["color_hub.edit", "color_hub.save"].into_iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(left + k as f32 * (bw + 12.0), outer.top()),
            vec2(bw, 32.0),
        );
        let resp = ui.interact(r, ui.id().with(("hub_action", k)), Sense::click());
        ui.painter().rect_filled(
            r,
            16.0,
            if resp.hovered() {
                mid()
            } else {
                dark().gamma_multiply(0.6)
            },
        );
        gradient_outline(ui.painter(), r, &colors, k);
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            tr(key),
            egui::FontId::proportional(13.0),
            ink(),
        );
        if resp.on_hover_text(tr(&format!("{key}_tip"))).clicked() {
            if k == 0 {
                app.color_hub.editing = !app.color_hub.editing;
            } else {
                save_palette(app, colors.clone());
            }
        }
    }
}

/// The outline of a round button, its colour running from left to right
/// through `colors` (the second button starts further on).
fn gradient_outline(p: &egui::Painter, r: Rect, colors: &[Color], k: usize) {
    if colors.is_empty() {
        p.rect_stroke(r, 16.0, Stroke::new(1.2, dim()), egui::StrokeKind::Inside);
        return;
    }
    let rad = r.height() / 2.0;
    let mut pts: Vec<Pos2> = Vec::new();
    let arc = |c: Pos2, a0: f32, a1: f32, out: &mut Vec<Pos2>| {
        for i in 0..=16 {
            let a = (a0 + (a1 - a0) * i as f32 / 16.0).to_radians();
            out.push(c + vec2(a.cos(), a.sin()) * (rad - 0.75));
        }
    };
    let (lc, rc) = (
        pos2(r.left() + rad, r.center().y),
        pos2(r.right() - rad, r.center().y),
    );
    arc(rc, -90.0, 90.0, &mut pts);
    arc(lc, 90.0, 270.0, &mut pts);
    pts.push(pts[0]);
    let n = colors.len();
    let at = |x: f32| -> Color32 {
        let t = ((x - r.left()) / r.width()).clamp(0.0, 1.0) * 0.5 + 0.5 * k as f32;
        let f = t * (n.max(2) - 1) as f32;
        let i = (f.floor() as usize).min(n - 1);
        let j = (i + 1).min(n - 1);
        let (a, b) = (c32(colors[i % n]), c32(colors[j % n]));
        let u = f - f.floor();
        Color32::from_rgb(
            (a.r() as f32 + (b.r() as f32 - a.r() as f32) * u) as u8,
            (a.g() as f32 + (b.g() as f32 - a.g() as f32) * u) as u8,
            (a.b() as f32 + (b.b() as f32 - a.b() as f32) * u) as u8,
        )
    };
    for s in pts.windows(2) {
        p.line_segment([s[0], s[1]], Stroke::new(1.5, at((s[0].x + s[1].x) / 2.0)));
    }
}

/// Edit: the chosen colour in a picker and a code field.
fn editor(app: &mut App, ui: &mut Ui) {
    let colors = app.color_hub.colors();
    let i = app.color_hub.chosen.min(colors.len().saturating_sub(1));
    let Some(mut c) = colors.get(i).copied() else {
        return;
    };
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(trf("color_hub.editing", &[("n", &(i + 1).to_string())]));
        let before = c;
        crate::ui::color_picker::color_button(ui, &mut c);
        let id = ui.id().with(("hub_code", i));
        let mut text: String = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_else(|| code(c));
        if ui
            .add(egui::TextEdit::singleline(&mut text).desired_width(70.0))
            .changed()
        {
            if let Some(n) = Color::from_hex(&text) {
                c = n;
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(id, text));
        if c != before {
            ui.ctx().data_mut(|d| d.insert_temp(id, code(c)));
            let st = &mut app.color_hub;
            if st.edits.len() < colors.len() {
                st.edits.resize(colors.len(), None);
            }
            st.edits[i] = Some(c);
        }
        if ui.button(tr("color_hub.done")).clicked() {
            app.color_hub.editing = false;
        }
    });
}

/// Keep `colors` under Palettes.
fn save_palette(app: &mut App, colors: Vec<Color>) {
    if colors.is_empty() {
        return;
    }
    let n = app.settings.color_hub_palettes.len() + 1;
    let name = trf("color_hub.palette_name", &[("n", &n.to_string())]);
    app.settings.color_hub_palettes.push(HubPalette {
        name: name.clone(),
        colors,
    });
    app.settings.save();
    app.status = trf("color_hub.saved", &[("name", &name)]);
}

/// The colours last given, a click gives one again; Clear.
fn history(app: &mut App, ui: &mut Ui, w: f32) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr("color_hub.history"))
                .color(ink())
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !app.settings.color_hub_history.is_empty()
                && ui.small_button(tr("color_hub.clear")).clicked()
            {
                app.settings.color_hub_history.clear();
            }
        });
    });
    let colors = app.settings.color_hub_history.clone();
    if colors.is_empty() {
        ui.label(
            egui::RichText::new(tr("color_hub.history_empty"))
                .color(dim())
                .small(),
        );
        return;
    }
    strip(app, ui, w, &colors, "hub_history");
}

/// A row of colour cells across `w`; a click gives one to the fill, a
/// right-click to the outline.
fn strip(app: &mut App, ui: &mut Ui, w: f32, colors: &[Color], salt: &str) {
    let per = 8usize;
    let cell = (w / per as f32).floor().max(14.0);
    for (row, chunk) in colors.chunks(per).enumerate() {
        let (rect, _) =
            ui.allocate_exact_size(vec2(cell * chunk.len() as f32, cell * 0.8), Sense::hover());
        for (i, c) in chunk.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(rect.left() + i as f32 * cell, rect.top()),
                vec2(cell, rect.height()),
            );
            let resp = ui.interact(r, ui.id().with((salt, row, i)), Sense::click());
            ui.painter().rect_filled(r, 0.0, c32(*c));
            let resp = resp.on_hover_text(code(*c));
            if resp.clicked() {
                give(app, *c, false);
            }
            if resp.secondary_clicked() {
                give(app, *c, true);
            }
        }
    }
}

/// Image: a box to pick a picture, then the picture with a mark for each
/// colour, dragged to sample another spot.
fn image_area(app: &mut App, ui: &mut Ui, w: f32) {
    let h = (w * 0.62).clamp(140.0, 260.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
    let resp = resp.on_hover_text(tr("color_hub.image_tip"));
    let p = ui.painter();
    p.rect_filled(rect, 8.0, dark().gamma_multiply(0.9));
    if let Some(img) = app.color_hub.image.as_mut().filter(|i| i.texture.is_none()) {
        let raw: Vec<u8> = img.pixels.iter().flat_map(|p| *p).collect();
        let color = egui::ColorImage::from_rgb([img.w, img.h], &raw);
        img.texture = Some(ui.ctx().load_texture(
            "color_hub_image",
            color,
            egui::TextureOptions::LINEAR,
        ));
    }
    let Some(img) = app.color_hub.image.clone() else {
        p.text(
            rect.center() - vec2(0.0, 10.0),
            egui::Align2::CENTER_CENTER,
            "\u{1f5bc}",
            egui::FontId::proportional(18.0),
            ink(),
        );
        p.text(
            rect.center() + vec2(0.0, 14.0),
            egui::Align2::CENTER_CENTER,
            tr("color_hub.pick_image"),
            egui::FontId::proportional(12.0),
            ink(),
        );
        p.text(
            rect.center() + vec2(0.0, 32.0),
            egui::Align2::CENTER_CENTER,
            tr("color_hub.drop_hint"),
            egui::FontId::proportional(10.5),
            dim(),
        );
        if resp.clicked() {
            pick_image(app);
        }
        return;
    };
    // The picture fitted in the box.
    let scale = (rect.width() / img.w as f32).min(rect.height() / img.h as f32);
    let shown = Rect::from_center_size(
        rect.center(),
        vec2(img.w as f32 * scale, img.h as f32 * scale),
    );
    if let Some(t) = &img.texture {
        p.image(
            t.id(),
            shown,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    let to_screen = |m: (f32, f32)| {
        pos2(
            shown.left() + m.0 * shown.width(),
            shown.top() + m.1 * shown.height(),
        )
    };
    if resp.drag_started() {
        if let Some(at) = resp.interact_pointer_pos() {
            app.color_hub.drag = app
                .color_hub
                .image_marks
                .iter()
                .enumerate()
                .map(|(i, m)| (i, (to_screen(*m) - at).length()))
                .filter(|(_, d)| *d <= 14.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i);
        }
    }
    if let (Some(i), Some(at)) = (app.color_hub.drag, resp.interact_pointer_pos()) {
        if resp.dragged() {
            let m = (
                ((at.x - shown.left()) / shown.width()).clamp(0.0, 1.0),
                ((at.y - shown.top()) / shown.height()).clamp(0.0, 1.0),
            );
            if let Some(slot) = app.color_hub.image_marks.get_mut(i) {
                *slot = m;
                app.color_hub.chosen = i;
            }
            if let Some(e) = app.color_hub.edits.get_mut(i) {
                *e = None;
            }
        }
    }
    if resp.drag_stopped() {
        app.color_hub.drag = None;
    }
    let colors = app.color_hub.image_colors();
    for (i, m) in app.color_hub.image_marks.iter().enumerate() {
        let q = to_screen(*m);
        let col = colors.get(i).copied().unwrap_or(Color::BLACK);
        ui.painter().circle_filled(q, 8.0, c32(col));
        ui.painter()
            .circle_stroke(q, 9.0, Stroke::new(2.0, Color32::from_gray(245)));
    }
    ui.horizontal(|ui| {
        if ui.small_button(tr("color_hub.other_image")).clicked() {
            pick_image(app);
        }
        if ui.small_button(tr("color_hub.image_again")).clicked() {
            let marks = main_color_places(img.w, img.h, &img.pixels, 5);
            app.color_hub.image_marks = marks;
            app.color_hub.edits.clear();
        }
    });
}

/// Ask for a picture; its main colours are marked on it.
fn pick_image(app: &mut App) {
    crate::files::Dialog::new()
        .add_filter(
            tr("color_hub.images"),
            &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"],
        )
        .set_title(tr("color_hub.pick_image"))
        .pick_file(app, |app, path| app.color_hub_take_file(&path));
}

impl HubState {
    /// Take `img` as the Image way's picture: its main colours are
    /// marked on it, and the panel shows it.
    pub fn take_picture(&mut self, img: HubImage) {
        self.image_marks = main_color_places(img.w, img.h, &img.pixels, 5);
        self.image = Some(img);
        self.edits.clear();
        self.chosen = 0;
        self.mode = Mode::Image;
        self.show_palettes = false;
    }
}

impl App {
    /// A picture file for the Colour hub's Image way (chosen, or dropped
    /// on the panel).
    pub fn color_hub_take_file(&mut self, path: &std::path::Path) {
        match load_image(path) {
            Ok(img) => self.color_hub.take_picture(img),
            Err(e) => self.status = trf("color_hub.image_failed", &[("error", &e)]),
        }
    }

    /// Objects of the drawing with a picture among them dragged over the
    /// Colour hub: let go, the picture goes to its Image way and they
    /// stay where they were.
    pub fn color_hub_drop_target(&self) -> bool {
        self.has_document()
            && self
                .color_hub
                .drop_rect
                .zip(self.pointer_screen)
                .is_some_and(|(r, p)| r.contains(p))
            && self.color_hub_selection_picture().is_some()
    }

    /// The first picture among the selected objects (in groups and clip
    /// frames too), as its pixels.
    pub fn color_hub_selection_picture(&self) -> Option<image::RgbaImage> {
        fn find(shapes: &[tracedraw_core::Shape]) -> Option<Vec<u8>> {
            use tracedraw_core::ShapeKind;
            shapes.iter().find_map(|s| match &s.kind {
                ShapeKind::Bitmap { png, .. } => Some(png.to_vec()),
                ShapeKind::Group { children } => find(children),
                ShapeKind::ClipFrame { contents, .. } => find(contents),
                _ => None,
            })
        }
        let shapes: Vec<tracedraw_core::Shape> = self
            .selection
            .iter()
            .filter_map(|id| self.doc().find_shape(*id).cloned())
            .collect();
        crate::bitmap_fx::decode(&find(&shapes)?)
    }

    /// The selection's picture let go on the Colour hub.
    pub fn drop_selection_on_color_hub(&mut self) {
        if let Some(img) = self.color_hub_selection_picture() {
            self.color_hub
                .take_picture(hub_image(image::DynamicImage::ImageRgba8(img)));
        }
    }
}

/// A picture made small for sampling, its see-through parts over white.
pub fn hub_image(img: image::DynamicImage) -> HubImage {
    let small = img.thumbnail(320, 320).to_rgba8();
    let (w, h) = (small.width() as usize, small.height() as usize);
    let pixels: Vec<[u8; 3]> = small
        .pixels()
        .map(|p| {
            let a = p.0[3] as u32;
            let over = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
            [over(p.0[0]), over(p.0[1]), over(p.0[2])]
        })
        .collect();
    HubImage {
        w,
        h,
        pixels,
        texture: None,
    }
}

/// A picture, made small for sampling and for the texture.
pub fn load_image(path: &std::path::Path) -> Result<HubImage, String> {
    let bytes = crate::files::read(path).map_err(|e| e.to_string())?;
    let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
    Ok(hub_image(img))
}

/// Palettes: the harmonies kept with Save, as rows or cards.
fn palettes(app: &mut App, ui: &mut Ui, w: f32) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr("color_hub.palettes"))
                .color(ink())
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.selectable_value(&mut app.color_hub.cards, true, tr("color_hub.cards"));
            ui.selectable_value(&mut app.color_hub.cards, false, tr("color_hub.compact"));
        });
    });
    ui.add_space(6.0);
    if app.settings.color_hub_palettes.is_empty() {
        ui.label(egui::RichText::new(tr("color_hub.no_palettes")).color(dim()));
        return;
    }
    let mut remove = None;
    let list = app.settings.color_hub_palettes.clone();
    egui::ScrollArea::vertical()
        .id_salt("hub_palettes")
        .show(ui, |ui| {
            for (k, pal) in list.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&pal.name).color(ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("\u{2026}", |ui| {
                            if ui.button(tr("color_hub.to_document_palette")).clicked() {
                                for c in &pal.colors {
                                    app.add_to_document_palette(*c);
                                }
                                ui.close();
                            }
                            if ui.button(tr("color_hub.open_in_hub")).clicked() {
                                if let Some(c) = pal.colors.first() {
                                    app.color_hub.set_base(*c);
                                }
                                app.color_hub.show_palettes = false;
                                ui.close();
                            }
                            if ui.button(tr("color_hub.delete_palette")).clicked() {
                                remove = Some(k);
                                ui.close();
                            }
                        });
                    });
                });
                if app.color_hub.cards {
                    cards(app, ui, w, &pal.colors, k);
                } else {
                    strip(app, ui, w, &pal.colors, &format!("hub_pal_{k}"));
                }
                ui.add_space(8.0);
            }
        });
    if let Some(k) = remove {
        app.settings.color_hub_palettes.remove(k);
        app.settings.save();
    }
}

/// A palette as cards: three across, each colour with its code.
fn cards(app: &mut App, ui: &mut Ui, w: f32, colors: &[Color], k: usize) {
    let cw = ((w - 8.0) / 3.0).floor();
    for (row, chunk) in colors.chunks(3).enumerate() {
        let (rect, _) =
            ui.allocate_exact_size(vec2(cw * chunk.len() as f32, cw * 0.62), Sense::hover());
        for (i, c) in chunk.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(rect.left() + i as f32 * cw, rect.top()),
                vec2(cw, rect.height()),
            );
            let resp = ui.interact(r, ui.id().with(("hub_card", k, row, i)), Sense::click());
            ui.painter().rect_filled(r, 0.0, c32(*c));
            let (_, _, v) = c.to_hsb();
            let (cr, cg, cb) = {
                let [r, g, b] = c.to_rgb8();
                (r as f32, g as f32, b as f32)
            };
            let light = 0.3 * cr + 0.59 * cg + 0.11 * cb > 150.0 && v > 0.5;
            ui.painter().text(
                r.left_bottom() + vec2(5.0, -5.0),
                egui::Align2::LEFT_BOTTOM,
                code(*c),
                egui::FontId::proportional(10.0),
                if light {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                },
            );
            if resp.clicked() {
                give(app, *c, false);
            }
            if resp.secondary_clicked() {
                give(app, *c, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_updates_only_the_selection_and_groups_a_drag() {
        let mut app = App::headless();
        app.color_hub.live_updates = true;
        let empty = app.engine.undo_len();
        apply_chosen(&mut app, true);
        apply_chosen(&mut app, false);
        assert_eq!(app.engine.undo_len(), empty);
        assert!(app.color_hub.pending_history.is_none());

        let id = app
            .new_shape(tracedraw_core::ShapeKind::Rect {
                rect: tracedraw_core::geometry::Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .unwrap();
        app.select(vec![id]);
        app.color_hub = HubState::default();
        app.color_hub.rule = 0;
        app.color_hub.chosen = 1;
        let before = app.engine.undo_len();
        apply_chosen(&mut app, true);
        assert_eq!(app.engine.undo_len(), before);
        apply_chosen(&mut app, false);
        let manual = app.color_hub.colors()[1];
        assert_eq!(app.doc().find_shape(id).unwrap().fill, Fill::Solid(manual));

        let steps = app.engine.undo_len();
        app.color_hub.live_updates = true;
        for hue in [80.0, 170.0, 280.0] {
            app.color_hub.hue = hue;
            apply_chosen(&mut app, true);
            assert_eq!(
                app.doc().find_shape(id).unwrap().fill,
                Fill::Solid(app.color_hub.colors()[1])
            );
        }
        finish_history(&mut app);
        app.end_live_fill();
        assert_eq!(app.engine.undo_len(), steps + 1);
        assert_eq!(
            app.settings.color_hub_history,
            vec![app.color_hub.colors()[1], manual]
        );
        let _ = app.engine.undo();
        assert_eq!(app.doc().find_shape(id).unwrap().fill, Fill::Solid(manual));
    }

    #[test]
    fn dragging_the_wheel_recolours_before_release() {
        use egui::{Event, Modifiers, PointerButton, RawInput};
        let mut app = App::headless();
        let id = app
            .new_shape(tracedraw_core::ShapeKind::Rect {
                rect: tracedraw_core::geometry::Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .unwrap();
        app.select(vec![id]);
        app.color_hub.live_updates = true;
        let ctx = egui::Context::default();
        let frame = |app: &mut App, events| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ui| wheel(app, ui, 300.0),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        let start = pos2(150.0, 154.0);
        frame(
            &mut app,
            vec![
                Event::PointerMoved(start),
                Event::PointerButton {
                    pos: start,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for at in [pos2(230.0, 154.0), pos2(150.0, 80.0)] {
            let old = app.doc().find_shape(id).unwrap().fill.clone();
            frame(&mut app, vec![Event::PointerMoved(at)]);
            let fill = &app.doc().find_shape(id).unwrap().fill;
            assert_ne!(*fill, old);
            assert_eq!(*fill, Fill::Solid(app.color_hub.colors()[0]));
        }
    }

    #[test]
    fn the_harmonies_place_their_colours_round_the_wheel() {
        let mut st = HubState::default();
        let base = st.colors()[0];
        assert_eq!(code(base).len(), 7);
        // Complementary: two colours half a turn apart.
        st.rule = 0;
        let m = st.marks();
        assert_eq!(m.len(), 2);
        assert!(((m[1].0 - m[0].0).rem_euclid(360.0) - 180.0).abs() < 1e-9);
        // Hexagon: six; shades: six on the base's radius, paler inward.
        st.rule = 11;
        assert_eq!(st.colors().len(), 6);
        st.rule = 12;
        let m = st.marks();
        assert!(m.iter().all(|(h, _)| (*h - st.hue).abs() < 1e-9));
        assert!(m.windows(2).all(|w| w[1].1 < w[0].1));
        // Brightness darkens every colour.
        st.rule = 6;
        let bright = st.colors();
        st.value = 0.3;
        let darker = st.colors();
        for (a, b) in bright.iter().zip(&darker) {
            assert!(b.to_hsb().2 < a.to_hsb().2);
        }
    }

    #[test]
    fn the_ryb_ring_runs_red_yellow_blue_and_edits_stay_until_it_moves() {
        let mut st = HubState {
            mode: Mode::Ryb,
            ..Default::default()
        };
        let red = ryb_color(0.0);
        let yellow = ryb_color(90.0);
        let blue = ryb_color(240.0);
        assert!(red[0] > 0.8 && red[1] < 0.2);
        assert!(yellow[0] > 0.8 && yellow[1] > 0.7 && yellow[2] < 0.2);
        assert!(blue[2] > 0.8 && blue[0] < 0.1);
        st.set_base(Color::rgb8(0xEB, 0xD0, 0x00));
        assert!((st.hue - 90.0).abs() < 2.0, "{}", st.hue);
        st.edits = vec![None, Some(Color::BLACK)];
        assert_eq!(st.colors()[1], Color::BLACK);
        st.moved();
        assert_ne!(st.colors()[1], Color::BLACK);
    }

    #[test]
    fn a_picture_file_loads_small_with_its_colours() {
        let dir = std::env::temp_dir().join(format!("hub_img_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("two.png");
        let img = image::RgbImage::from_fn(800, 400, |x, _| {
            if x < 400 {
                image::Rgb([230, 30, 30])
            } else {
                image::Rgb([30, 200, 60])
            }
        });
        img.save(&path).unwrap();
        let hub = load_image(&path).unwrap();
        assert!(hub.w <= 320 && hub.h <= 320 && hub.w > hub.h);
        let st = HubState {
            mode: Mode::Image,
            image_marks: main_color_places(hub.w, hub.h, &hub.pixels, 2),
            image: Some(hub),
            ..Default::default()
        };
        let mut codes: Vec<String> = st.colors().into_iter().map(code).collect();
        codes.sort();
        assert_eq!(codes, ["#1EC83C", "#E61E1E"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A picture dragged from the drawing and let go on the hub goes to
    /// its Image way, and stays where it was in the drawing.
    #[test]
    fn a_picture_let_go_on_the_hub_gives_its_colours() {
        use crate::app::Drag;
        let mut app = App::headless();
        app.settings.autocorrect.enabled = false;
        let img = image::RgbaImage::from_fn(40, 20, |x, _| {
            if x < 20 {
                image::Rgba([230, 30, 30, 255])
            } else {
                image::Rgba([30, 200, 60, 255])
            }
        });
        let id = app.place_image_at(img, None, None).expect("picture");
        app.select(vec![id]);
        let before = app.doc().find_shape(id).unwrap().bounds();
        app.color_hub.drop_rect = Some(egui::Rect::from_min_size(pos2(1000.0, 100.0), vec2(300.0, 600.0)));
        app.drag = Drag::Move {
            start: tracedraw_core::geometry::Point::new(20.0, 20.0),
            last: tracedraw_core::geometry::Point::new(40.0, 60.0),
            total: tracedraw_core::geometry::Vec2::new(20.0, 40.0),
            start_bounds: before,
            source: None,
            start_geometry: None,
        };
        app.pointer_screen = Some(pos2(500.0, 200.0));
        assert!(!app.color_hub_drop_target());
        app.pointer_screen = Some(pos2(1100.0, 200.0));
        assert!(app.color_hub_drop_target());
        app.end_drag();
        assert_eq!(app.color_hub.mode, Mode::Image);
        let mut codes: Vec<String> = app.color_hub.colors().into_iter().map(code).collect();
        codes.dedup();
        assert!(codes.contains(&"#E61E1E".to_string()), "{codes:?}");
        assert!(codes.contains(&"#1EC83C".to_string()), "{codes:?}");
        let after = app.doc().find_shape(id).unwrap().bounds();
        assert_eq!(before, after, "the picture stays where it was");
        // A rectangle alone is no picture to take.
        let r = app.doc().find_shape(id).map(|_| ());
        assert!(r.is_some());
    }

    /// Beige ground, a red, a blue and a smaller yellow patch, soft
    /// edges between them: the four colours, each once, and no colour of
    /// the edges.
    #[test]
    fn the_main_colours_are_each_patch_once_and_not_the_edges() {
        let (w, h) = (120usize, 80usize);
        let beige = [245u8, 240, 230];
        let red = [220u8, 60, 40];
        let blue = [20u8, 90, 170];
        let yellow = [240u8, 190, 30];
        let mut pixels: Vec<[u8; 3]> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let (dx, dy) = (x as f32 - 30.0, y as f32 - 40.0);
                if dx * dx / 400.0 + dy * dy / 900.0 < 1.0 {
                    red
                } else if (62..112).contains(&x) && (10..38).contains(&y) {
                    blue
                } else if (62..112).contains(&x) && (46..70).contains(&y) {
                    yellow
                } else {
                    beige
                }
            })
            .collect();
        // Soften every edge: a 3 by 3 average.
        let src = pixels.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let mut s = [0u32; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (0, 2), (2, 1), (1, 2), (2, 2)] {
                    let q = src[(y + dy - 1) * w + x + dx - 1];
                    for c in 0..3 {
                        s[c] += q[c] as u32;
                    }
                }
                pixels[y * w + x] = [(s[0] / 9) as u8, (s[1] / 9) as u8, (s[2] / 9) as u8];
            }
        }
        let px: Vec<[f32; 3]> = pixels.iter().map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
        let found = main_colors(&px, 5);
        assert_eq!(found.len(), 4, "{found:?}");
        for want in [beige, red, blue, yellow] {
            assert!(
                found.iter().any(|c| (0..3).all(|k| (c[k] - want[k] as f32).abs() < 10.0)),
                "{want:?} not in {found:?}"
            );
        }
        let marks = main_color_places(w, h, &pixels, 5);
        assert_eq!(marks.len(), 4);
    }

    #[test]
    fn an_image_gives_its_main_colours() {
        // Left half red, right half blue.
        let (w, h) = (20usize, 10usize);
        let pixels: Vec<[u8; 3]> = (0..w * h)
            .map(|i| {
                if i % w < w / 2 {
                    [220, 20, 20]
                } else {
                    [20, 20, 220]
                }
            })
            .collect();
        let marks = main_color_places(w, h, &pixels, 2);
        assert_eq!(marks.len(), 2);
        let left = marks.iter().filter(|m| m.0 < 0.5).count();
        assert_eq!(left, 1, "{marks:?}");
    }
}
