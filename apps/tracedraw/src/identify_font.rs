//! Text > Identify Font: a word in curves or in a picture compared with
//! every font of this computer, letter by letter, the nearest first. The
//! user types what the word says; nothing leaves the computer.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::ui::btn_icons::IconUi as _;
use crate::ui::dialogs::{window, Dialog};
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Shape as _};
use tracedraw_core::{Command, Fill, Shape, ShapeKind, TextSpan};

/// The height of the letters compared, pixels.
const TALL: usize = 72;
/// The longest line compared, pixels.
const LONG: usize = 4000;
/// How many fonts are listed.
const LISTED: usize = 12;

/// A picture of ink.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ink {
    w: usize,
    h: usize,
    on: Vec<bool>,
}

/// A letter (or letters that touch): its box and its ink.
#[derive(Debug, Clone)]
struct Letter {
    x: usize,
    w: usize,
}

impl Ink {
    fn cropped(&self) -> Option<Ink> {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.on[y * self.w + x] {
                    (x0, y0) = (x0.min(x), y0.min(y));
                    (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        (x1 > x0 && y1 > y0).then(|| {
            let (w, h) = (x1 - x0, y1 - y0);
            let on = (0..w * h).map(|i| self.on[(y0 + i / w) * self.w + x0 + i % w]).collect();
            Ink { w, h, on }
        })
    }

    /// Brought to the height the letters are compared at.
    fn at_height(&self, h: usize) -> Ink {
        let w = ((self.w * h) as f64 / self.h as f64).round().max(1.0) as usize;
        let on = (0..w * h)
            .map(|i| {
                let x = ((i % w) as f64 + 0.5) / w as f64 * self.w as f64;
                let y = ((i / w) as f64 + 0.5) / h as f64 * self.h as f64;
                self.on[(y as usize).min(self.h - 1) * self.w + (x as usize).min(self.w - 1)]
            })
            .collect();
        Ink { w, h, on }
    }

    /// The runs of columns that hold ink.
    fn letters(&self) -> Vec<Letter> {
        let mut out: Vec<Letter> = Vec::new();
        let mut open = false;
        for x in 0..self.w {
            let any = (0..self.h).any(|y| self.on[y * self.w + x]);
            match (any, open) {
                (true, false) => out.push(Letter { x, w: 1 }),
                (true, true) => {
                    if let Some(l) = out.last_mut() {
                        l.w += 1;
                    }
                }
                _ => {}
            }
            open = any;
        }
        out
    }
}

/// How much of the ink of `a` at `ax` and of `b` at `bx`, `w` columns
/// wide, falls together, and how much there is.
fn shared(a: &Ink, ax: i64, b: &Ink, bx: i64, w: i64) -> (usize, usize) {
    let at = |i: &Ink, x: i64, y: usize| x >= 0 && (x as usize) < i.w && y < i.h && i.on[y * i.w + x as usize];
    let (mut both, mut any) = (0, 0);
    for y in 0..a.h.max(b.h) {
        for x in 0..w {
            let (p, q) = (at(a, ax + x, y), at(b, bx + x, y));
            both += usize::from(p && q);
            any += usize::from(p || q);
        }
    }
    (both, any)
}

/// How alike two lines of the same words are, 0 to 1: letter by letter
/// when both fall into as many, so that the room between them does not
/// count, else the whole lines.
fn alike(a: &Ink, b: &Ink) -> f64 {
    let (la, lb) = (a.letters(), b.letters());
    let (mut both, mut any) = (0, 0);
    if la.len() == lb.len() {
        for (p, q) in la.iter().zip(&lb) {
            let w = p.w.max(q.w) as i64;
            // The best of a pixel either way.
            let best = (-1..=1)
                .map(|d| shared(a, p.x as i64 - d, b, q.x as i64, w + d.max(0)))
                .max_by(|m, n| (m.0 * n.1.max(1)).cmp(&(n.0 * m.1.max(1))))
                .unwrap_or((0, 1));
            both += best.0;
            any += best.1;
        }
    } else {
        // Stretched to one width.
        let k = a.w as f64 / b.w as f64;
        let on = (0..a.w * b.h)
            .map(|i| b.on[i / a.w * b.w + (((i % a.w) as f64 / k) as usize).min(b.w - 1)])
            .collect();
        let c = Ink { w: a.w, h: b.h, on };
        (both, any) = shared(a, 0, &c, 0, a.w as i64);
        // Stretching is a difference too.
        any = (any as f64 * k.max(1.0 / k)) as usize;
    }
    both as f64 / any.max(1) as f64
}

/// `path` (y up) as ink `TALL` high.
fn ink_of(path: &BezPath) -> Option<Ink> {
    let b = path.bounding_box();
    if !(b.width() > 1e-9 && b.height() > 1e-9 && b.is_finite()) {
        return None;
    }
    let k = TALL as f64 / b.height();
    let w = (b.width() * k).ceil() as usize;
    if w == 0 || w > LONG {
        return None;
    }
    let to = Affine::new([k, 0.0, 0.0, -k, -b.x0 * k, b.y1 * k]);
    let mut p = tiny_skia::PathBuilder::new();
    use tracedraw_core::geometry::PathEl;
    let f = |q: Point| {
        let q = to * q;
        (q.x as f32, q.y as f32)
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(a) => p.move_to(f(a).0, f(a).1),
            PathEl::LineTo(a) => p.line_to(f(a).0, f(a).1),
            PathEl::QuadTo(a, b) => p.quad_to(f(a).0, f(a).1, f(b).0, f(b).1),
            PathEl::CurveTo(a, b, c) => p.cubic_to(f(a).0, f(a).1, f(b).0, f(b).1, f(c).0, f(c).1),
            PathEl::ClosePath => p.close(),
        }
    }
    let mut mask = tiny_skia::Mask::new(w as u32, TALL as u32)?;
    mask.fill_path(&p.finish()?, tiny_skia::FillRule::Winding, true, tiny_skia::Transform::identity());
    Ink { w, h: TALL, on: mask.data().iter().map(|v| *v >= 128).collect() }.cropped()
}

/// The ink of a picture: what is not clear, or, in a picture that is
/// not, the colours unlike the ones along its edge.
fn ink_of_picture(img: &image::RgbaImage) -> Option<Ink> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let clear = img.pixels().filter(|p| p[3] < 128).count();
    let on: Vec<bool> = if clear * 50 > w * h {
        img.pixels().map(|p| p[3] >= 128).collect()
    } else {
        let gray: Vec<u8> = img
            .pixels()
            .map(|p| ((u32::from(p[0]) * 299 + u32::from(p[1]) * 587 + u32::from(p[2]) * 114) / 1000) as u8)
            .collect();
        // The level that parts the two kinds of pixels best (Otsu).
        let mut hist = [0f64; 256];
        gray.iter().for_each(|g| hist[*g as usize] += 1.0);
        let all: f64 = hist.iter().sum();
        let mean: f64 = hist.iter().enumerate().map(|(i, n)| i as f64 * n).sum();
        let (mut n0, mut s0, mut best) = (0.0, 0.0, (0usize, -1.0));
        for (i, n) in hist.iter().enumerate() {
            n0 += n;
            s0 += i as f64 * n;
            let n1 = all - n0;
            if n0 > 0.0 && n1 > 0.0 {
                let d = s0 / n0 - (mean - s0) / n1;
                let v = n0 * n1 * d * d;
                if v > best.1 {
                    best = (i, v);
                }
            }
        }
        let dark: Vec<bool> = gray.iter().map(|g| *g as usize <= best.0).collect();
        let edge = |i: usize| i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1;
        let (mut on_edge, mut edges) = (0, 0);
        for (i, d) in dark.iter().enumerate().filter(|(i, _)| edge(*i)) {
            let _ = i;
            edges += 1;
            on_edge += usize::from(*d);
        }
        let turn = on_edge * 2 > edges;
        dark.into_iter().map(|d| d != turn).collect()
    };
    let cropped = Ink { w, h, on }.cropped()?;
    (cropped.w * TALL / cropped.h.max(1) <= LONG).then(|| cropped.at_height(TALL))
}

/// One font and how near it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub family: String,
    pub bold: bool,
    pub italic: bool,
    /// 0 to 1.
    pub score: f64,
    pub ink: Ink,
}

/// `words` in a font, as ink; `None` when the font lacks a letter.
fn drawn(words: &str, family: &str, bold: bool, italic: bool) -> Option<Ink> {
    let mut span = TextSpan::new(words, family, 72.0);
    span.bold = bold;
    span.italic = italic;
    ink_of(&tracedraw_text::fonts().outline(&[span]).path)
}

/// Whether the font has every letter of `words` itself: another font
/// would lend the ones it lacks.
fn has_letters(family: &str, words: &str) -> bool {
    let has: std::collections::HashSet<char> = tracedraw_text::fonts().char_coverage(family).into_iter().collect();
    words.chars().all(|c| c.is_whitespace() || has.contains(&c))
}

/// Every font compared with `ink`, the nearest first.
pub fn compare(ink: &Ink, words: &str, cancel: &AtomicBool, done: &AtomicUsize, total: &AtomicUsize) -> Vec<Match> {
    let fonts = tracedraw_text::fonts();
    let mut families = fonts.families();
    families.retain(|f| has_letters(f, words));
    total.store(families.len() + LISTED * 3, Ordering::Relaxed);
    let look = |family: &str, bold: bool, italic: bool| {
        let i = drawn(words, family, bold, italic)?;
        Some(Match { family: family.to_string(), bold, italic, score: alike(ink, &i), ink: i })
    };
    // The families shared among a few threads.
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 4));
    let mut all: Vec<Match> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut own = Vec::new();
                    while !cancel.load(Ordering::Relaxed) {
                        let Some(f) = families.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                        own.extend(look(f, false, false).into_iter().chain(look(f, true, false)));
                        done.fetch_add(1, Ordering::Relaxed);
                    }
                    own
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    let order = |all: &mut Vec<Match>| {
        all.sort_by(|a, b| {
            (b.score.total_cmp(&a.score)).then(a.family.cmp(&b.family)).then(a.bold.cmp(&b.bold)).then(a.italic.cmp(&b.italic))
        });
        // A family without a bold of its own draws the same twice.
        let mut seen: Vec<(String, f64)> = Vec::new();
        all.retain(|m| {
            let new = !seen.iter().any(|(f, s)| *f == m.family && (s - m.score).abs() < 1e-12);
            if new {
                seen.push((m.family.clone(), m.score));
            }
            new
        });
    };
    order(&mut all);
    // The slanted faces of the nearest.
    let near: Vec<(String, bool)> = all.iter().take(LISTED * 3).map(|m| (m.family.clone(), m.bold)).collect();
    for (f, bold) in near {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        all.extend(look(&f, bold, true));
        done.fetch_add(1, Ordering::Relaxed);
    }
    order(&mut all);
    all.truncate(LISTED);
    all
}

/// A comparison under way.
pub struct Job {
    rx: Receiver<Vec<Match>>,
    cancel: Arc<AtomicBool>,
    done: Arc<AtomicUsize>,
    total: Arc<AtomicUsize>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// The dialog's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub words: String,
    pub found: Option<Vec<Match>>,
    pub note: String,
}

impl App {
    /// The selected word's ink.
    fn font_ink(&self) -> Option<Ink> {
        let bounds = self.selection_bounds()?;
        if !(bounds.width() > 1e-6 && bounds.height() > 1e-6) {
            return None;
        }
        let shapes = self.selected_shapes();
        fn paths(s: &Shape, t: Affine, out: &mut BezPath) -> bool {
            let t = t * s.transform;
            match &s.kind {
                ShapeKind::Group { children } => children.iter().all(|c| paths(c, t, out)),
                ShapeKind::Path { .. } | ShapeKind::Text { .. } if !matches!(s.fill, Fill::None) => {
                    let rule = if matches!(s.kind, ShapeKind::Text { .. }) {
                        tracedraw_core::shaping::FillRule::NonZero
                    } else {
                        s.fill_rule
                    };
                    out.extend(tracedraw_core::shaping::oriented_area(&(t * s.local_path()), rule));
                    true
                }
                _ => false,
            }
        }
        let mut all = BezPath::new();
        if shapes.iter().all(|s| paths(s, Affine::IDENTITY, &mut all)) {
            return ink_of(&all);
        }
        let doc = self.selection_alone(bounds)?;
        let area = Rect::from_origin_size((0.0, 0.0), bounds.size());
        let zoom = (400.0 / area.height()).min(4000.0 / area.width());
        let (raw, w, h) = crate::effect_drag_preview::render_area(&doc, doc.pages.first()?.id, area, zoom)?;
        ink_of_picture(&image::RgbaImage::from_raw(w, h, raw)?)
    }

    pub fn open_identify_font(&mut self) {
        let mut st = State::default();
        // A text says what it is by itself.
        if let [Shape { kind: ShapeKind::Text { spans, .. }, .. }] = self.selected_shapes().as_slice() {
            st.words = tracedraw_core::spans_text(spans).lines().next().unwrap_or_default().to_string();
        }
        self.more.font_job = None;
        self.dialog = Dialog::IdentifyFont(Box::new(st));
    }

    fn start_identify(&mut self, st: &mut State) {
        st.found = None;
        st.note.clear();
        let words: String = st.words.trim().to_string();
        let Some(ink) = self.font_ink() else {
            st.note = tr("identify_font.no_ink");
            return;
        };
        let (tx, rx) = mpsc::channel();
        let job = Job { rx, cancel: Arc::default(), done: Arc::default(), total: Arc::default() };
        let (c, d, t) = (job.cancel.clone(), job.done.clone(), job.total.clone());
        std::thread::spawn(move || {
            let _ = tx.send(compare(&ink, &words, &c, &d, &t));
        });
        self.more.font_job = Some(job);
    }

    /// The word written in the font found, over the selected one: the
    /// text itself when a text is selected.
    pub fn use_font_found(&mut self, words: &str, m: &Match) {
        let Some(bounds) = self.selection_bounds() else { return };
        let mut span = TextSpan::new(words.trim(), m.family.clone(), 72.0);
        span.bold = m.bold;
        span.italic = m.italic;
        let own = tracedraw_text::fonts().outline(std::slice::from_ref(&span)).path.bounding_box();
        if !(own.height() > 1e-9) {
            return;
        }
        let k = bounds.height() / own.height();
        span.size_pt *= k;
        let fill = self
            .selected_shapes()
            .iter()
            .find_map(|s| matches!(s.fill, Fill::Solid(_)).then(|| s.fill.clone()))
            .unwrap_or(Fill::Solid(tracedraw_core::Color::BLACK));
        let Some(layer) = self.active_layer() else { return };
        let id = self.engine.new_shape_id();
        let mut s = Shape::new(
            id,
            ShapeKind::Text {
                spans: vec![span],
                origin: Point::new(bounds.x0 - own.x0 * k, bounds.y0 - own.y0 * k),
                frame: None,
                align: Default::default(),
                para: Default::default(),
                on_path: None,
            },
        );
        s.fill = fill;
        s.stroke = None;
        self.run(Command::AddShape { layer, shape: s });
        self.select(vec![id]);
        self.status = trf("identify_font.used", &[("font", &m.family)]);
    }
}

fn style(m: &Match) -> String {
    match (m.bold, m.italic) {
        (false, false) => String::new(),
        (true, false) => format!(" {}", tr("identify_font.bold")),
        (false, true) => format!(" {}", tr("identify_font.italic")),
        (true, true) => format!(" {} {}", tr("identify_font.bold"), tr("identify_font.italic")),
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut State, close: &mut bool) {
    let mut part = None;
    if let Some(job) = &app.more.font_job {
        match job.rx.try_recv() {
            Ok(found) => {
                if found.is_empty() {
                    st.note = tr("identify_font.none");
                }
                st.found = Some(found);
                app.more.font_job = None;
            }
            Err(TryRecvError::Empty) => {
                let total = job.total.load(Ordering::Relaxed).max(1) as f32;
                part = Some(job.done.load(Ordering::Relaxed) as f32 / total);
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
            Err(TryRecvError::Disconnected) => app.more.font_job = None,
        }
    }
    let mut used = None;
    let mut start = false;
    let title = tr("menu.text.identify_font");
    window(ctx, title.trim_end_matches('.').to_string()).beside_drawing().show(ctx, |ui| {
        ui.set_width(430.0);
        ui.label(tr("identify_font.words"));
        ui.horizontal(|ui| {
            let field = ui
                .add(egui::TextEdit::singleline(&mut st.words).desired_width(270.0))
                .rich_tip(keyed("identify_font.words"));
            let ready = part.is_none() && !st.words.trim().is_empty() && !app.selection.is_empty();
            start = ui
                .add_enabled(ready, crate::ui::btn_icons::Ib::new("identify_font.start"))
                .rich_tip(keyed("identify_font.start"))
                .clicked()
                || (ready && field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        });
        if let Some(p) = part {
            ui.add(egui::ProgressBar::new(p.min(1.0)).show_percentage());
        }
        if !st.note.is_empty() {
            ui.label(st.note.clone());
        }
        if let Some(found) = &st.found {
            egui::ScrollArea::vertical().max_height(330.0).auto_shrink([false, true]).show(ui, |ui| {
                for (i, m) in found.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.ibutton("identify_font.use").rich_tip(keyed("identify_font.use")).clicked() {
                            used = Some(i);
                        }
                        if ui.ibutton("identify_font.copy").rich_tip(keyed("identify_font.copy")).clicked() {
                            ctx.copy_text(m.family.clone());
                        }
                        ui.label(format!("{:.0} %  {}{}", m.score * 100.0, m.family, style(m)));
                    });
                    let id = egui::Id::new(("identify_font_ink", &m.family, m.bold, m.italic, st.words.as_str()));
                    let kept = ui.data(|d| d.get_temp::<egui::TextureHandle>(id));
                    let texture = kept.unwrap_or_else(|| {
                        let ink = ui.visuals().text_color();
                        let px = m.ink.on.iter().map(|on| if *on { ink } else { egui::Color32::TRANSPARENT }).collect();
                        let image = egui::ColorImage::new([m.ink.w, m.ink.h], px);
                        let t = ctx.load_texture("identify_font", image, egui::TextureOptions::LINEAR);
                        ui.data_mut(|d| d.insert_temp(id, t.clone()));
                        t
                    });
                    let s = texture.size_vec2();
                    ui.image((texture.id(), s * (28.0 / s.y).min(400.0 / s.x)));
                    ui.add_space(3.0);
                }
            });
        }
        ui.add_space(6.0);
        if ui.ibutton("dialog.close").rich_tip(keyed("dialog.close")).clicked() {
            *close = true;
        }
    });
    if start {
        app.start_identify(st);
    }
    if let Some(m) = used.and_then(|i| st.found.as_ref().and_then(|f| f.get(i)).cloned()) {
        app.use_font_found(&st.words, &m);
        *close = true;
    }
    if *close {
        app.more.font_job = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nearest(ink: &Ink, words: &str) -> Vec<Match> {
        compare(ink, words, &AtomicBool::new(false), &AtomicUsize::new(0), &AtomicUsize::new(0))
    }

    #[test]
    fn a_word_in_curves_or_in_a_picture_finds_its_font() {
        let words = "Ragdoll 25";
        let fonts = tracedraw_text::fonts();
        let families: Vec<String> =
            fonts.families().into_iter().filter(|f| has_letters(f, words)).collect();
        assert!(!families.is_empty(), "no font to look among");
        for family in families.iter().step_by((families.len() / 4).max(1)) {
            let path = fonts.outline(&[TextSpan::new(words, family.clone(), 50.0)]).path;
            let ink = ink_of(&path).expect("ink");
            let found = nearest(&ink, words);
            // Fonts that draw these letters alike tie with it.
            let own = found.iter().find(|m| m.family == *family).unwrap_or_else(|| panic!("{family}: {found:?}"));
            assert!(own.score > 0.97 && found[0].score - own.score < 0.01, "{family}: {}", own.score);
            // White on a dark picture, at another size.
            let small = ink.at_height(50);
            let img = image::RgbaImage::from_fn(small.w as u32 + 20, 70, |x, y| {
                let (x, y) = (x as i64 - 10, y as i64 - 10);
                let on = x >= 0 && y >= 0 && (x as usize) < small.w && (y as usize) < small.h && small.on[y as usize * small.w + x as usize];
                image::Rgba(if on { [240, 240, 240, 255] } else { [30, 40, 90, 255] })
            });
            let found = nearest(&ink_of_picture(&img).expect("ink"), words);
            let own = found.iter().find(|m| m.family == *family).unwrap_or_else(|| panic!("{family}: not listed"));
            assert!(found[0].score - own.score < 0.03, "{family}: {} {}", found[0].score, own.score);
        }
    }

    #[test]
    fn the_font_found_writes_the_word_over_it() {
        tracedraw_text::install();
        let mut app = App::headless();
        let family = tracedraw_text::fonts().families().remove(0);
        let mut path = tracedraw_text::fonts().outline(&[TextSpan::new("Hi", family.clone(), 100.0)]).path;
        path.apply_affine(Affine::translate((30.0, 40.0)));
        let id = app
            .new_shape_styled(ShapeKind::Path { path, closed: true }, |s| s.fill = Fill::Solid(tracedraw_core::Color::BLACK))
            .expect("word");
        app.select(vec![id]);
        let was = app.selection_bounds().expect("box");
        let ink = app.font_ink().expect("ink");
        let m = Match { family, bold: false, italic: false, score: 1.0, ink };
        app.use_font_found("Hi", &m);
        let s = app.selected_shapes().remove(0);
        let b = s.local_path().bounding_box();
        assert!((b.x0 - was.x0).abs() < 0.2 && (b.y0 - was.y0).abs() < 0.2 && (b.height() - was.height()).abs() < 0.2, "{b:?} {was:?}");
    }
}
