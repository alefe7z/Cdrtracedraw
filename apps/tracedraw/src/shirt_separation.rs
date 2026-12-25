//! Effects > Print on Cloth: the selected art taken apart into the
//! screens of a silk-screen print, in one step: its colours found, a
//! white base under them, each colour solid (as curves where the art is
//! of flat colours) or as a halftone of dots, and every screen on a page
//! of its own with the same registration marks, in a new drawing.

use crate::app::App;
use crate::flat_art;
use crate::i18n::{tr, trf};
use crate::ui::btn_icons::IconUi as _;
use crate::ui::dialogs::{window, Dialog};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use image::RgbaImage;
use tracedraw_core::document::{Layer, Page};
use tracedraw_core::geometry::{Affine, Point, Rect, Size};
use tracedraw_core::shaping::{self, FillRule, Op};
use tracedraw_core::{BezPath, Color, Fill, Shape, ShapeKind, Stroke, TextSpan};

/// The longer side of the picture the colours are read from, pixels.
const SIDE: f64 = 1500.0;
/// The most pixels of a halftone.
const MOST_PIXELS: f64 = 60e6;
/// The room round the art for the marks and the name, mm.
const ROOM: f64 = 18.0;

/// One ink.
#[derive(Debug, Clone, PartialEq)]
pub struct InkRow {
    pub color: [u8; 3],
    pub name: String,
    /// Off: the ink gets no screen, and where it lies the cloth shows.
    pub on: bool,
}

/// The dialog's settings, kept for the next time it opens.
#[derive(Debug, Clone, PartialEq)]
pub struct Separation {
    pub count: usize,
    pub inks: Vec<InkRow>,
    pub cloth: [u8; 3],
    pub base: bool,
    /// The white base this much smaller than the colours on it, mm.
    pub choke: f64,
    /// Each colour this much under the darker ones beside it, mm.
    pub spread: f64,
    pub halftone: bool,
    /// Lines of dots per inch.
    pub lpi: f64,
    pub angle: f64,
    pub dpi: f64,
    /// Every screen black, as films are; off, in its ink's colour.
    pub film: bool,
    /// The screen shown in the preview: `None` for the whole print.
    pub shown: Option<usize>,
}

impl Default for Separation {
    fn default() -> Self {
        Separation {
            count: 6,
            inks: Vec::new(),
            cloth: [20, 20, 20],
            base: true,
            choke: 0.2,
            spread: 0.1,
            halftone: false,
            lpi: 45.0,
            angle: 22.5,
            dpi: 600.0,
            film: true,
            shown: None,
        }
    }
}

fn lab(c: [u8; 3]) -> [f32; 3] {
    Color::rgb8(c[0], c[1], c[2]).to_oklab()
}

fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// Two colours this near (OKLab) are one ink.
const SAME: f32 = 0.045;

fn light(c: [u8; 3]) -> f32 {
    lab(c)[0]
}

/// How much of each ink, and of the white base (the last), a pixel takes.
/// `papers`: the cloth, then white when there is a base.
struct Mixer {
    /// The colours a pixel can be made of: the inks, the cloth, the base.
    colors: Vec<[f32; 3]>,
    labs: Vec<[f32; 3]>,
    inks: usize,
    base: bool,
    halftone: bool,
    /// The colour each stands for: a white ink not printed is the base.
    stands: Vec<usize>,
}

impl Mixer {
    fn new(st: &Separation) -> Mixer {
        let mut all: Vec<[u8; 3]> = st.inks.iter().map(|i| i.color).collect();
        all.push(st.cloth);
        all.push([255, 255, 255]);
        Mixer {
            colors: all.iter().map(|c| c.map(f32::from)).collect(),
            labs: all.iter().map(|c| lab(*c)).collect(),
            inks: st.inks.len(),
            base: st.base,
            halftone: st.halftone,
            stands: (0..all.len())
                .map(|i| {
                    let base = |k: &InkRow| st.base && !k.on && apart(lab(k.color), lab([255; 3])) < SAME;
                    if st.inks.get(i).is_some_and(base) { st.inks.len() + 1 } else { i }
                })
                .collect(),
        }
    }

    /// The weights of the colours for `p`: at most two are not 0.
    fn weights(&self, p: [u8; 3]) -> [(usize, f32); 2] {
        // Without a base white is only an ink; the cloth stays bare.
        let n = if self.base { self.inks + 2 } else { self.inks + 1 };
        if !self.halftone {
            let l = lab(p);
            let best = (0..n)
                .min_by(|a, b| apart(self.labs[*a], l).total_cmp(&apart(self.labs[*b], l)))
                .unwrap_or(self.inks);
            return [(self.stands[best], 1.0), (best, 0.0)];
        }
        let p = p.map(f32::from);
        let mut best = ([(self.inks, 1.0), (self.inks, 0.0)], f32::MAX);
        for a in 0..n {
            for b in a..n {
                let (ca, cb) = (self.colors[a], self.colors[b]);
                let d = [cb[0] - ca[0], cb[1] - ca[1], cb[2] - ca[2]];
                let len = d.iter().map(|v| v * v).sum::<f32>();
                let t = if len < 1.0 {
                    0.0
                } else {
                    ((0..3).map(|i| (p[i] - ca[i]) * d[i]).sum::<f32>() / len).clamp(0.0, 1.0)
                };
                // A little for the longer mix: of two that are as near,
                // the one of nearer colours.
                let miss = (0..3).map(|i| (ca[i] + d[i] * t - p[i]).powi(2)).sum::<f32>() + len * 1e-3;
                if miss < best.1 {
                    best = ([(a, 1.0 - t), (b, t)], miss);
                }
            }
        }
        best.0.map(|(k, v)| (self.stands[k], v))
    }
}

/// The screens as amounts, 0 to 1, one after the other: the white base
/// first when there is one, then each ink.
pub struct Screens {
    pub w: usize,
    pub h: usize,
    pub base: Option<Vec<f32>>,
    pub inks: Vec<Vec<f32>>,
}

/// The amount of every ink for each pixel of `img`.
pub fn screens(img: &RgbaImage, st: &Separation) -> Screens {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mixer = Mixer::new(st);
    let mut inks = vec![vec![0f32; w * h]; st.inks.len()];
    let mut base = st.base.then(|| vec![0f32; w * h]);
    // Art has few colours, and each is worked out once.
    let mut known: std::collections::HashMap<[u8; 3], [(usize, f32); 2]> = std::collections::HashMap::new();
    for (i, p) in img.pixels().enumerate() {
        let alpha = f32::from(p[3]) / 255.0;
        let there = if st.halftone { alpha } else { f32::from(u8::from(alpha >= 0.5)) };
        if there <= 0.0 {
            continue;
        }
        // Nearly the same colours count as one in a photo.
        let key = if st.halftone { [p[0] | 1, p[1] | 1, p[2] | 1] } else { [p[0], p[1], p[2]] };
        let mix = *known.entry(key).or_insert_with(|| mixer.weights(key));
        for (k, v) in mix {
            let v = v * there;
            if v <= 0.0 {
                continue;
            }
            let printed = k < st.inks.len() && st.inks[k].on;
            if printed {
                inks[k][i] += v;
            }
            if let Some(b) = base.as_mut().filter(|_| printed || k == st.inks.len() + 1) {
                b[i] += v;
            }
        }
    }
    Screens { w, h, base, inks }
}

/// How dark a tone must be to put ink at each place of a cell: a round
/// dot whose area is the tone.
struct Dots {
    side: usize,
    rank: Vec<f32>,
}

impl Dots {
    fn new() -> Dots {
        let side = 48;
        let at = |i: usize| ((i as f64 + 0.5) / side as f64 - 0.5) * std::f64::consts::TAU;
        let mut all: Vec<(f64, usize)> = (0..side * side)
            .map(|i| (-(at(i % side).cos() + at(i / side).cos()), i))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut rank = vec![0f32; side * side];
        for (n, (_, i)) in all.iter().enumerate() {
            rank[*i] = (n as f32 + 0.5) / (side * side) as f32;
        }
        Dots { side, rank }
    }

    fn threshold(&self, u: f64, v: f64) -> f32 {
        let i = |x: f64| ((x.rem_euclid(1.0) * self.side as f64) as usize).min(self.side - 1);
        self.rank[i(v) * self.side + i(u)]
    }
}

/// `tone` (a picture of amounts) as dots in `ink`, over `size` mm.
fn halftone(tone: &[f32], w: usize, h: usize, size: Size, st: &Separation, angle: f64, ink: [u8; 3]) -> Option<Shape> {
    let most = (MOST_PIXELS / (size.width * size.height).max(1e-6)).sqrt() * 25.4;
    let dpi = st.dpi.min(most).max(30.0);
    let (pw, ph) = (
        ((size.width / 25.4 * dpi).round() as u32).max(1),
        ((size.height / 25.4 * dpi).round() as u32).max(1),
    );
    let dots = Dots::new();
    let (sin, cos) = angle.to_radians().sin_cos();
    let per = st.lpi / dpi;
    let mut any = false;
    let mut out = image::GrayAlphaImage::new(pw, ph);
    let gray = (ink[..3].iter().map(|c| u32::from(*c)).sum::<u32>() / 3) as u8;
    for (x, y, px) in out.enumerate_pixels_mut() {
        let (fx, fy) = (
            (f64::from(x) + 0.5) / f64::from(pw) * w as f64 - 0.5,
            (f64::from(y) + 0.5) / f64::from(ph) * h as f64 - 0.5,
        );
        let (x0, y0) = (fx.max(0.0) as usize, fy.max(0.0) as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (tx, ty) = ((fx - x0 as f64).clamp(0.0, 1.0) as f32, (fy - y0 as f64).clamp(0.0, 1.0) as f32);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let v = mix(
            mix(tone[y0 * w + x0], tone[y0 * w + x1], tx),
            mix(tone[y1 * w + x0], tone[y1 * w + x1], tx),
            ty,
        );
        if v <= 0.004 {
            continue;
        }
        let (px_x, px_y) = (f64::from(x) * per, f64::from(y) * per);
        let t = dots.threshold(px_x * cos + px_y * sin, px_y * cos - px_x * sin);
        if v >= 0.996 || v > t {
            *px = image::LumaA([gray, 255]);
            any = true;
        }
    }
    if !any {
        return None;
    }
    let mut png = Vec::new();
    // An ink's own colour needs the picture in colour.
    let whole = if ink == [0, 0, 0] {
        image::DynamicImage::ImageLumaA8(out)
    } else {
        let mut c = RgbaImage::new(pw, ph);
        for (to, from) in c.pixels_mut().zip(out.pixels()) {
            *to = image::Rgba([ink[0], ink[1], ink[2], from[1]]);
        }
        image::DynamicImage::ImageRgba8(c)
    };
    whole.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some(Shape::new(
        tracedraw_core::ShapeId(0),
        ShapeKind::Bitmap {
            rect: Rect::from_origin_size((0.0, 0.0), size),
            width_px: pw,
            height_px: ph,
            png: png.into(),
            fx: None,
        },
    ))
}

/// The edge of the places of `tone` that take ink, as curves over `size`.
fn outline_of(tone: &[f32], w: usize, h: usize, size: Size) -> BezPath {
    let img = RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        if tone[y as usize * w + x as usize] >= 0.5 {
            image::Rgba([0, 0, 0, 255])
        } else {
            image::Rgba([255, 255, 255, 255])
        }
    });
    let options = crate::trace::Settings {
        detail: 85.0,
        smoothing: 25.0,
        remove: crate::trace::Remove::None,
        ..crate::trace::Preset::LineArt.settings()
    };
    let to = Rect::from_origin_size((0.0, 0.0), size);
    let mut parts = Vec::new();
    let mut holes = Vec::new();
    // White patches over black ones are holes.
    for t in crate::trace::trace(&img, &options) {
        let path = crate::trace::to_rect(&t.path, w as u32, h as u32, to);
        if t.color.to_rgb8()[0] < 128 {
            if !holes.is_empty() {
                let cut = shaping::weld_all(&std::mem::take(&mut holes));
                parts = vec![(shaping::overlay(&shaping::weld_all(&parts), &cut, Op::Trim), FillRule::EvenOdd)];
            }
            parts.push((path, FillRule::EvenOdd));
        } else if !parts.is_empty() {
            holes.push((path, FillRule::EvenOdd));
        }
    }
    let ink = shaping::weld_all(&parts);
    if holes.is_empty() {
        return ink;
    }
    shaping::overlay(&ink, &shaping::weld_all(&holes), Op::Trim)
}

/// A screen ready to be put on its page.
struct Made {
    name: String,
    color: [u8; 3],
    shapes: Vec<Shape>,
    note: String,
}

impl App {
    /// The selection as a picture `side` pixels at its longer side.
    fn cloth_art(&self, side: f64) -> Option<(RgbaImage, Rect)> {
        let bounds = self.selection_bounds().filter(|b| b.width() > 1e-6 && b.height() > 1e-6)?;
        let doc = self.selection_alone(bounds)?;
        let area = Rect::from_origin_size((0.0, 0.0), bounds.size());
        let zoom = side / area.width().max(area.height());
        let (raw, w, h) = crate::effect_drag_preview::render_area(&doc, doc.pages.first()?.id, area, zoom)?;
        let mut img = RgbaImage::from_raw(w, h, raw)?;
        for p in img.pixels_mut().filter(|p| p[3] > 0 && p[3] < 255) {
            let a = u32::from(p[3]);
            for c in 0..3 {
                p[c] = (u32::from(p[c]) * 255 / a).min(255) as u8;
            }
        }
        Some((img, bounds))
    }

    /// The colours of the selected art, at most `count`: its own when it
    /// is of that many flat colours, else the ones nearest to all.
    pub fn cloth_colors(&self, count: usize) -> Vec<[u8; 3]> {
        let shapes = self.selected_shapes();
        let mut found: Vec<[u8; 3]> = Vec::new();
        if let Some(areas) = flat_art::areas(&shapes) {
            for a in flat_art::by_color(&areas) {
                let c = a.color.to_rgb8();
                if !found.iter().any(|f| apart(lab(*f), lab(c)) < SAME) {
                    found.push(c);
                }
            }
        }
        if found.is_empty() || found.len() > count {
            found = self
                .cloth_art(500.0)
                .and_then(|(img, _)| crate::trace::art_palette(&img, count.max(1), None))
                .unwrap_or_default();
            let mut few: Vec<[u8; 3]> = Vec::new();
            for c in found {
                if !few.iter().any(|f| apart(lab(*f), lab(c)) < SAME) {
                    few.push(c);
                }
            }
            found = few;
        }
        // The lightest prints first.
        found.sort_by(|a, b| light(*b).total_cmp(&light(*a)));
        found
    }

    /// Fill the list of inks from the art.
    pub fn find_cloth_inks(&self, st: &mut Separation) {
        let old = std::mem::take(&mut st.inks);
        st.inks = self
            .cloth_colors(st.count)
            .into_iter()
            .enumerate()
            .map(|(i, color)| {
                let name = old
                    .iter()
                    .find(|o| o.color == color)
                    .map(|o| o.name.clone())
                    .unwrap_or_else(|| trf("cloth.ink_n", &[("n", &(i + 1).to_string())]));
                // The colour of the cloth itself needs no ink, nor does
                // white with a white base.
                let on = apart(lab(color), lab(st.cloth)) > SAME * 1.5
                    && !(st.base && apart(lab(color), lab([255; 3])) < SAME);
                InkRow { color, name, on }
            })
            .collect();
        st.shown = None;
    }

    pub fn open_cloth(&mut self) {
        let mut st = (*self.more.cloth).clone();
        self.find_cloth_inks(&mut st);
        self.dialog = Dialog::Cloth(Box::new(st));
    }

    /// The curves of each screen, for art of flat colours: the base,
    /// then the inks, about the corner of the art.
    fn cloth_curves(&self, st: &Separation, corner: Point) -> Option<(BezPath, Vec<BezPath>)> {
        let mut areas = flat_art::areas(&self.selected_shapes())?;
        let shift = Affine::translate(-corner.to_vec2());
        areas.iter_mut().for_each(|a| a.path = shift * a.path.clone());
        let mixer = Mixer::new(&Separation { halftone: false, ..st.clone() });
        let mut inks: Vec<Vec<(BezPath, FillRule)>> = vec![Vec::new(); st.inks.len()];
        let mut base = Vec::new();
        for a in flat_art::by_color(&areas) {
            let k = mixer.weights(a.color.to_rgb8())[0].0;
            let printed = k < st.inks.len() && st.inks[k].on;
            if printed || k == st.inks.len() + 1 {
                base.push((a.path.clone(), FillRule::EvenOdd));
            }
            if printed {
                inks[k].push((a.path, FillRule::EvenOdd));
            }
        }
        Some((shaping::weld_all(&base), inks.iter().map(|p| shaping::weld_all(p)).collect()))
    }

    /// The screens of `st`, the base first, about the art's corner.
    fn cloth_screens(&self, st: &Separation) -> Option<(Vec<Made>, Size)> {
        let bounds = self.selection_bounds()?;
        let size = bounds.size();
        let film = |c: [u8; 3]| if st.film { [0, 0, 0] } else { c };
        let mut made = Vec::new();
        if st.halftone {
            let (img, _) = self.cloth_art(SIDE)?;
            let s = screens(&img, st);
            let mut add = |tone: &[f32], angle: f64, name: String, color: [u8; 3]| {
                if let Some(shape) = halftone(tone, s.w, s.h, size, st, angle, film(color)) {
                    let note = trf("cloth.dots", &[("lpi", &format!("{:.0}", st.lpi)), ("angle", &format!("{angle:.1}"))]);
                    made.push(Made { name, color, shapes: vec![shape], note });
                }
            };
            if let Some(b) = &s.base {
                add(b, st.angle, tr("cloth.base"), [255, 255, 255]);
            }
            for (i, (tone, ink)) in s.inks.iter().zip(&st.inks).enumerate().filter(|(_, (_, k))| k.on) {
                // Screens of dots at one angle make bands together.
                let angle = (st.angle + 30.0 * (i % 3) as f64) % 90.0;
                add(tone, angle, ink.name.clone(), ink.color);
            }
            return Some((made, size));
        }
        let (base, inks) = match self.cloth_curves(st, bounds.origin()) {
            Some(c) => c,
            None => {
                let (img, _) = self.cloth_art(SIDE * 1.4)?;
                let s = screens(&img, st);
                let base = s.base.as_ref().map(|b| outline_of(b, s.w, s.h, size)).unwrap_or_default();
                let inks = s
                    .inks
                    .iter()
                    .zip(&st.inks)
                    .map(|(t, k)| if k.on { outline_of(t, s.w, s.h, size) } else { BezPath::new() })
                    .collect();
                (base, inks)
            }
        };
        let solid = |path: BezPath, color: [u8; 3]| {
            let mut s = Shape::new(tracedraw_core::ShapeId(0), ShapeKind::Path { path, closed: true });
            let c = film(color);
            s.fill = Fill::Solid(if st.film { Color::BLACK } else { Color::rgb8(c[0], c[1], c[2]) });
            s.stroke = None;
            s
        };
        if st.base {
            let path = if st.choke > 0.0 { shaping::offset(&base, -st.choke) } else { base };
            if !path.elements().is_empty() {
                made.push(Made {
                    name: tr("cloth.base"),
                    color: [255, 255, 255],
                    shapes: vec![solid(path, [235, 235, 235])],
                    note: String::new(),
                });
            }
        }
        for (i, ink) in st.inks.iter().enumerate() {
            if !ink.on || inks[i].elements().is_empty() {
                continue;
            }
            let mut parts = vec![(inks[i].clone(), FillRule::EvenOdd)];
            for (j, darker) in st.inks.iter().enumerate() {
                if j != i && darker.on && light(darker.color) < light(ink.color) {
                    let s = flat_art::strip(&inks[i], &inks[j], st.spread);
                    if !s.elements().is_empty() {
                        parts.push((s, FillRule::EvenOdd));
                    }
                }
            }
            let path = if parts.len() > 1 { shaping::weld_all(&parts) } else { parts.remove(0).0 };
            made.push(Made {
                name: ink.name.clone(),
                color: ink.color,
                shapes: vec![solid(path, ink.color)],
                note: String::new(),
            });
        }
        Some((made, size))
    }

    /// Make the screens in a new drawing; how many.
    pub fn separate_for_cloth(&mut self, st: &Separation) -> usize {
        self.more.cloth = Box::new(st.clone());
        let Some((made, art)) = self.cloth_screens(st).filter(|m| !m.0.is_empty()) else {
            self.status = tr("cloth.none");
            return 0;
        };
        let size = Size::new(art.width + 2.0 * ROOM, art.height + 2.0 * ROOM);
        let title = trf("cloth.title", &[("name", self.document_title().trim_end_matches('*'))]);
        let mut doc = App::localized_document(title, size);
        let layer_name = doc.pages[0].layers[0].name.clone();
        doc.pages.clear();
        let font = self.text_font.clone();
        let count = made.len();
        for (i, m) in made.into_iter().enumerate() {
            let ids = doc.ids_mut();
            let page = ids.page();
            let mut layer = Layer::new(ids.layer(), layer_name.clone());
            for mut s in m.shapes {
                s.id = ids.shape();
                s.name = Some(m.name.clone());
                s.transform_by(Affine::translate((ROOM, ROOM)));
                layer.shapes.push(s);
            }
            for (x, y) in [
                (size.width / 2.0, ROOM / 2.0),
                (size.width / 2.0, size.height - ROOM / 2.0),
                (ROOM / 2.0, size.height / 2.0),
                (size.width - ROOM / 2.0, size.height / 2.0),
            ] {
                let mut s = Shape::new(ids.shape(), ShapeKind::Path { path: mark(Point::new(x, y)), closed: false });
                s.fill = Fill::None;
                s.stroke = Some(Stroke { color: Color::Registration, width: 0.2, ..Stroke::default() });
                s.name = Some(tr("cloth.mark"));
                layer.shapes.push(s);
            }
            let [r, g, b] = m.color;
            let mut words = format!("{}/{count}  {}  #{r:02X}{g:02X}{b:02X}", i + 1, m.name);
            if !m.note.is_empty() {
                words = format!("{words}  {}", m.note);
            }
            let mut label = Shape::new(
                ids.shape(),
                ShapeKind::Text {
                    spans: vec![TextSpan::new(words, font.clone(), 9.0)],
                    origin: Point::new(ROOM, ROOM / 2.0 - 1.5),
                    frame: None,
                    align: Default::default(),
                    para: Default::default(),
                    on_path: None,
                },
            );
            label.fill = Fill::Solid(Color::BLACK);
            label.stroke = None;
            layer.shapes.push(label);
            doc.pages.push(Page {
                id: page,
                name: m.name,
                size,
                layers: vec![layer],
                guides: Vec::new(),
                background: None,
            });
        }
        self.open_document(doc, None);
        self.engine.mark_unsaved();
        self.status = trf("cloth.done", &[("n", &count.to_string())]);
        count
    }

    /// The print on its cloth, or one screen, small, for the dialog.
    fn cloth_preview(&self, st: &Separation) -> Option<RgbaImage> {
        let (img, _) = self.cloth_art(360.0)?;
        let s = screens(&img, st);
        let ink = |i: usize| st.inks[i].color.map(f32::from);
        Some(RgbaImage::from_fn(s.w as u32, s.h as u32, |x, y| {
            let at = y as usize * s.w + x as usize;
            let mut c = st.cloth.map(f32::from);
            let mut lay = |ink: [f32; 3], v: f32| (0..3).for_each(|k| c[k] += (ink[k] - c[k]) * v.clamp(0.0, 1.0));
            let base = s.base.as_ref().map_or(0.0, |b| b[at]);
            match st.shown {
                Some(k) => {
                    lay([255.0; 3], 1.0);
                    let v = if k == 0 && st.base { base } else { s.inks.get(k - usize::from(st.base)).map_or(0.0, |t| t[at]) };
                    lay([0.0; 3], v);
                }
                None => {
                    let sum: f32 = s.inks.iter().map(|t| t[at]).sum();
                    lay([255.0; 3], base);
                    // Inks side by side share the place between them.
                    if sum > 0.0 {
                        let mut m = [0f32; 3];
                        for (i, t) in s.inks.iter().enumerate() {
                            (0..3).for_each(|k| m[k] += ink(i)[k] * t[at] / sum);
                        }
                        let over = if base > 0.0 { sum / base.max(sum) } else { sum };
                        lay(m, over);
                    }
                }
            }
            image::Rgba([c[0] as u8, c[1] as u8, c[2] as u8, 255])
        }))
    }
}

/// A cross in a circle, for laying the screens over each other.
fn mark(c: Point) -> BezPath {
    use tracedraw_core::geometry::Shape as _;
    let mut p = BezPath::new();
    let r = 5.0;
    p.move_to((c.x - r, c.y));
    p.line_to((c.x + r, c.y));
    p.move_to((c.x, c.y - r));
    p.line_to((c.x, c.y + r));
    p.extend(tracedraw_core::geometry::Circle::new(c, r * 0.6).path_elements(0.01));
    p
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Separation, close: &mut bool) {
    let mut make = false;
    let title = tr("menu.effects.cloth");
    window(ctx, title.trim_end_matches('.').to_string()).show(ctx, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(330.0);
                egui::Grid::new("cloth_top").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(tr("cloth.count"));
                    ui.horizontal(|ui| {
                        ui.add(NumField::new(&mut st.count).range(1..=16).speed(0.05)).rich_tip(keyed("cloth.count"));
                        if ui.ibutton("cloth.find").rich_tip(keyed("cloth.find")).clicked() {
                            app.find_cloth_inks(st);
                        }
                    });
                    ui.end_row();
                    ui.label(tr("cloth.cloth"));
                    if ui.color_edit_button_srgb(&mut st.cloth).rich_tip(keyed("cloth.cloth")).changed() {
                        let cloth = lab(st.cloth);
                        st.inks.iter_mut().filter(|i| apart(lab(i.color), cloth) <= SAME * 1.5).for_each(|i| i.on = false);
                    }
                    ui.end_row();
                });
                ui.label(tr("cloth.inks"));
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(170.0).auto_shrink([false, true]).show(ui, |ui| {
                        let eye = |ui: &mut egui::Ui, shown: &mut Option<usize>, k: usize| {
                            if ui.selectable_label(*shown == Some(k), "👁").rich_tip(keyed("cloth.look")).clicked() {
                                *shown = if *shown == Some(k) { None } else { Some(k) };
                            }
                        };
                        if st.base {
                            ui.horizontal(|ui| {
                                eye(ui, &mut st.shown, 0);
                                ui.checkbox(&mut st.base, tr("cloth.base")).rich_tip(keyed("cloth.base"));
                            });
                        }
                        let first = usize::from(st.base);
                        for (i, ink) in st.inks.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                eye(ui, &mut st.shown, first + i);
                                ui.checkbox(&mut ink.on, "").rich_tip(keyed("cloth.ink_on"));
                                ui.color_edit_button_srgb(&mut ink.color).rich_tip(keyed("cloth.ink_color"));
                                ui.add(egui::TextEdit::singleline(&mut ink.name).desired_width(170.0))
                                    .rich_tip(keyed("cloth.ink_name"));
                            });
                        }
                    });
                });
                if !st.base && ui.checkbox(&mut st.base, tr("cloth.base")).rich_tip(keyed("cloth.base")).changed() {
                    st.shown = None;
                }
                ui.horizontal(|ui| {
                    if ui.iselectable(!st.halftone, "cloth.solid").rich_tip(keyed("cloth.solid")).clicked() {
                        st.halftone = false;
                    }
                    if ui.iselectable(st.halftone, "cloth.halftone").rich_tip(keyed("cloth.halftone")).clicked() {
                        st.halftone = true;
                    }
                });
                egui::Grid::new("cloth_more").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    let mut number = |key: &str, v: &mut f64, lo: f64, hi: f64, step: f64, unit: &str| {
                        ui.label(tr(key));
                        ui.add(NumField::new(v).range(lo..=hi).speed(step).suffix(unit)).rich_tip(keyed(key));
                        ui.end_row();
                    };
                    if st.halftone {
                        number("cloth.lpi", &mut st.lpi, 10.0, 200.0, 1.0, " lpi");
                        number("cloth.angle", &mut st.angle, 0.0, 90.0, 0.5, "°");
                        number("cloth.dpi", &mut st.dpi, 150.0, 2400.0, 10.0, " dpi");
                    } else {
                        if st.base {
                            number("cloth.choke", &mut st.choke, 0.0, 5.0, 0.01, " mm");
                        }
                        number("cloth.spread", &mut st.spread, 0.0, 5.0, 0.01, " mm");
                    }
                });
                ui.checkbox(&mut st.film, tr("cloth.film")).rich_tip(keyed("cloth.film"));
            });
            ui.vertical(|ui| {
                type Kept = (u64, egui::TextureHandle);
                let id = egui::Id::new("cloth_preview");
                let key = {
                    use std::hash::{Hash as _, Hasher as _};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    app.engine.revision().hash(&mut h);
                    app.selection.hash(&mut h);
                    (&st.cloth, st.base, st.halftone, st.shown).hash(&mut h);
                    st.inks.iter().for_each(|i| (i.color, i.on).hash(&mut h));
                    h.finish()
                };
                let kept = ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == key).map(|k| k.1);
                let texture = kept.or_else(|| {
                    let img = app.cloth_preview(st)?;
                    let size = [img.width() as usize, img.height() as usize];
                    let image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
                    let t = ctx.load_texture("cloth_preview", image, egui::TextureOptions::LINEAR);
                    ui.data_mut(|d| d.insert_temp(id, (key, t.clone())));
                    Some(t)
                });
                if let Some(t) = texture {
                    let s = t.size_vec2();
                    ui.image((t.id(), s * (300.0 / s.x.max(s.y)).min(1.0)));
                }
            });
        });
        ui.add_space(6.0);
        let any = st.base || st.inks.iter().any(|i| i.on);
        ui.horizontal(|ui| {
            make = ui
                .add_enabled(any, crate::ui::btn_icons::Ib::new("cloth.make"))
                .rich_tip(keyed("cloth.make"))
                .clicked();
            if ui.button(tr("dialog.cancel")).rich_tip(keyed("dialog.cancel")).clicked() {
                *close = true;
            }
        });
    });
    if make {
        *close = true;
        app.separate_for_cloth(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::shaping::filled_area;
    use tracedraw_core::ShapeId;

    fn rect(app: &mut App, r: Rect, c: [u8; 3]) -> ShapeId {
        app.new_shape_styled(ShapeKind::Rect { rect: r, radius: 0.0, corners: None }, |s| {
            s.fill = Fill::Solid(Color::rgb8(c[0], c[1], c[2]));
            s.stroke = None;
        })
        .expect("rect")
    }

    fn area_on(app: &App, page: usize) -> f64 {
        match &app.doc().pages[page].layers[0].shapes[0].kind {
            ShapeKind::Path { path, .. } => filled_area(path, FillRule::EvenOdd),
            k => panic!("{k:?}"),
        }
    }

    fn art(app: &mut App) {
        // Red under a white square, a black one beside them: on black
        // cloth the black needs no ink.
        let ids = vec![
            rect(app, Rect::new(10.0, 10.0, 50.0, 50.0), [220, 20, 20]),
            rect(app, Rect::new(20.0, 20.0, 30.0, 30.0), [255, 255, 255]),
            rect(app, Rect::new(50.0, 10.0, 60.0, 50.0), [20, 20, 20]),
        ];
        app.select(ids);
    }

    #[test]
    fn flat_art_gives_a_base_and_a_screen_for_each_ink() {
        let mut app = App::headless();
        art(&mut app);
        let mut st = Separation { choke: 0.0, spread: 0.0, ..Separation::default() };
        app.find_cloth_inks(&mut st);
        assert_eq!(st.inks.len(), 3, "{:?}", st.inks);
        assert_eq!(st.inks.iter().filter(|i| i.on).count(), 1, "{:?}", st.inks);
        assert_eq!(app.separate_for_cloth(&st), 2);
        assert_eq!(app.doc().pages.len(), 2);
        // The base lies under the red and is the white itself.
        assert!((area_on(&app, 0) - 1600.0).abs() < 0.1, "{}", area_on(&app, 0));
        assert!((area_on(&app, 1) - 1500.0).abs() < 0.1, "{}", area_on(&app, 1));
        // The four marks lie in the same places on every page.
        let marks = |p: usize| -> Vec<Rect> {
            app.doc().pages[p].layers[0].shapes[1..5].iter().map(|s| s.bounds()).collect()
        };
        assert_eq!(marks(0), marks(1));
    }

    #[test]
    fn dots_cover_as_much_as_the_tone() {
        let st = Separation { lpi: 40.0, dpi: 400.0, ..Separation::default() };
        for tone in [0.1f32, 0.5, 0.8] {
            let s = halftone(&[tone; 16], 4, 4, Size::new(25.4, 25.4), &st, 22.5, [0, 0, 0]).expect("dots");
            let ShapeKind::Bitmap { png, .. } = &s.kind else { panic!() };
            let img = image::load_from_memory(png).expect("png").to_rgba8();
            let on = img.pixels().filter(|p| p[3] > 0).count() as f32 / (img.width() * img.height()) as f32;
            assert!((on - tone).abs() < 0.02, "{tone}: {on}");
        }
    }

    #[test]
    fn a_mix_of_two_inks_is_shared_between_them() {
        let st = Separation {
            inks: vec![
                InkRow { color: [255, 0, 0], name: "r".into(), on: true },
                InkRow { color: [0, 0, 255], name: "b".into(), on: true },
            ],
            halftone: true,
            ..Separation::default()
        };
        let img = RgbaImage::from_pixel(1, 1, image::Rgba([127, 0, 127, 255]));
        let s = screens(&img, &st);
        assert!((s.inks[0][0] - 0.5).abs() < 0.03 && (s.inks[1][0] - 0.5).abs() < 0.03);
        assert!((s.base.expect("base")[0] - 1.0).abs() < 1e-3);
        // Clear places take nothing.
        let s = screens(&RgbaImage::new(1, 1), &st);
        assert_eq!(s.inks[0][0], 0.0);
    }

    #[test]
    fn a_picture_is_drawn_round_as_curves() {
        let mut app = App::headless();
        let img = RgbaImage::from_fn(400, 200, |x, _| {
            image::Rgba(if x < 200 { [230, 30, 30, 255] } else { [250, 210, 0, 255] })
        });
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).expect("png");
        let id = app
            .new_shape(ShapeKind::Bitmap {
                rect: Rect::new(0.0, 0.0, 100.0, 50.0),
                width_px: 400,
                height_px: 200,
                png: png.into(),
                fx: None,
            })
            .expect("picture");
        app.select(vec![id]);
        let mut st = Separation { base: false, spread: 0.0, count: 2, ..Separation::default() };
        app.find_cloth_inks(&mut st);
        assert_eq!(st.inks.len(), 2, "{:?}", st.inks);
        assert_eq!(app.separate_for_cloth(&st), 2);
        for p in 0..2 {
            assert!((area_on(&app, p) - 2500.0).abs() < 60.0, "{}", area_on(&app, p));
        }
    }
}
