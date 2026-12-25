//! File > Compare with Another Version: this drawing and another file of
//! it (or a version kept) drawn one over the other: what was added, what
//! went and what changed, in a window beside the drawing and as frames
//! on the drawing itself.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::ui::btn_icons::IconUi as _;
use crate::ui::tips::{keyed, RichTip};
use egui::{Color32, Context, Painter, TextureHandle};
use tracedraw_core::geometry::Rect;
use tracedraw_core::{Document, PageId};

/// The longer side of the pictures compared, in pixels.
const SIDE: f64 = 1100.0;
/// A pixel this much lighter or darker (0 to 255) is another colour, not
/// an edge smoothed another way.
const FAINT: i32 = 26;
/// The pixels of a square of the map of changes.
const CELL: usize = 8;

const ADDED: [u8; 3] = [0, 150, 60];
const GONE: [u8; 3] = [220, 30, 30];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    /// The drawing pale, what is new green, what went red.
    #[default]
    Changes,
    /// The other version left of the line, this drawing right of it.
    Curtain,
    Now,
    Before,
}

impl Look {
    const ALL: [Look; 4] = [Look::Changes, Look::Curtain, Look::Now, Look::Before];
    fn key(self) -> &'static str {
        match self {
            Look::Changes => "compare.changes",
            Look::Curtain => "compare.curtain",
            Look::Now => "compare.now",
            Look::Before => "compare.before",
        }
    }
}

/// What two pictures of a page show.
#[derive(Debug, Clone, Default)]
pub struct Found {
    pub w: usize,
    pub h: usize,
    pub now: Vec<u8>,
    pub before: Vec<u8>,
    pub changes: Vec<u8>,
    /// The places that changed, on the page.
    pub places: Vec<Rect>,
}

/// The other drawing and what came of comparing it.
pub struct Compare {
    name: String,
    other: Document,
    instance: u64,
    key: Option<(u64, PageId)>,
    found: Found,
    textures: Option<[TextureHandle; 3]>,
    look: Look,
    curtain: f32,
    marks: bool,
}

/// `rgba` premultiplied, over white.
fn on_white(rgba: Vec<u8>) -> Vec<u8> {
    let mut v = rgba;
    for p in v.chunks_exact_mut(4) {
        let a = 255 - p[3];
        p.iter_mut().take(3).for_each(|c| *c = c.saturating_add(a));
        p[3] = 255;
    }
    v
}

fn lightness(p: &[u8]) -> i32 {
    (i32::from(p[0]) * 299 + i32::from(p[1]) * 587 + i32::from(p[2]) * 114) / 1000
}

/// The places that changed: squares of the map that touch, joined.
fn places(changed: &[bool], w: usize, h: usize) -> Vec<[usize; 4]> {
    let (cw, ch) = (w.div_ceil(CELL), h.div_ceil(CELL));
    let mut cells = vec![false; cw * ch];
    for y in 0..h {
        for x in 0..w {
            cells[y / CELL * cw + x / CELL] |= changed[y * w + x];
        }
    }
    let mut out = Vec::new();
    for start in 0..cells.len() {
        if !std::mem::take(&mut cells[start]) {
            continue;
        }
        let mut b = [start % cw, start / cw, start % cw, start / cw];
        let mut todo = vec![start];
        while let Some(i) = todo.pop() {
            let (x, y) = (i % cw, i / cw);
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            // Squares two apart still count as one place.
            for ny in y.saturating_sub(2)..(y + 3).min(ch) {
                for nx in x.saturating_sub(2)..(x + 3).min(cw) {
                    if std::mem::take(&mut cells[ny * cw + nx]) {
                        todo.push(ny * cw + nx);
                    }
                }
            }
        }
        out.push([b[0] * CELL, b[1] * CELL, ((b[2] + 1) * CELL).min(w), ((b[3] + 1) * CELL).min(h)]);
    }
    out
}

/// The page `page` of `doc` compared with the page in the same place of
/// `other`.
pub fn compare(doc: &Document, page: PageId, other: &Document) -> Option<Found> {
    let index = doc.pages.iter().position(|p| p.id == page)?;
    let a = &doc.pages[index];
    let b = other.pages.get(index);
    let size = b.map_or(a.size, |b| {
        tracedraw_core::geometry::Size::new(a.size.width.max(b.size.width), a.size.height.max(b.size.height))
    });
    let area = Rect::from_origin_size((0.0, 0.0), size);
    let zoom = SIDE / area.width().max(area.height()).max(1e-6);
    let (now, w, h) = crate::effect_drag_preview::render_area(doc, page, area, zoom)?;
    let now = on_white(now);
    let before = match b {
        Some(b) => on_white(crate::effect_drag_preview::render_area(other, b.id, area, zoom)?.0),
        None => vec![255; now.len()],
    };
    let (w, h) = (w as usize, h as usize);
    let mut changed = vec![false; w * h];
    let mut changes = now.clone();
    for (i, (p, q)) in now.chunks_exact(4).zip(before.chunks_exact(4)).enumerate() {
        let far = (0..3).any(|c| (i32::from(p[c]) - i32::from(q[c])).abs() > FAINT);
        let out = &mut changes[i * 4..i * 4 + 4];
        if far {
            changed[i] = true;
            // Ink where there was less is new; ink that went is red.
            let ink = if lightness(p) <= lightness(q) { ADDED } else { GONE };
            out[..3].copy_from_slice(&ink);
        } else {
            let l = (255 - (255 - lightness(p)) / 4) as u8;
            out[..3].copy_from_slice(&[l, l, l]);
        }
    }
    let places = places(&changed, w, h)
        .into_iter()
        .map(|[x0, y0, x1, y1]| {
            Rect::new(
                x0 as f64 / zoom,
                area.y1 - y1 as f64 / zoom,
                x1 as f64 / zoom,
                area.y1 - y0 as f64 / zoom,
            )
        })
        .collect();
    Some(Found { w, h, now, before, changes, places })
}

impl App {
    /// File > Compare with Another Version: pick the other file.
    pub fn compare_with_file(&mut self) {
        crate::files::Dialog::new()
            .add_filter(tr("file.drawings"), crate::read_any::EXTENSIONS)
            .pick_file(self, |app, path| match crate::read_any::read(&path) {
                Ok(doc) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    app.compare_with(doc, name);
                }
                Err(e) => {
                    app.status = trf("status.could_not_read", &[("p", &path.display().to_string()), ("e", &e)]);
                }
            });
    }

    /// Show what changed from `other`, called `name`, to this drawing.
    pub fn compare_with(&mut self, other: Document, name: String) {
        if !self.has_document() {
            return;
        }
        self.more.compare = Some(Box::new(Compare {
            name,
            other,
            instance: self.engine.instance(),
            key: None,
            found: Found::default(),
            textures: None,
            look: Look::default(),
            curtain: 0.5,
            marks: true,
        }));
    }

    pub fn stop_comparing(&mut self) {
        self.more.compare = None;
    }

    /// Go to the next place that changed (`by` 1) or the one before (-1).
    pub fn go_to_change(&mut self, place: Rect) {
        let r = place.inflate(place.width().max(10.0) * 0.5, place.height().max(10.0) * 0.5);
        self.view.fit(r, self.canvas_rect);
    }
}

/// Frames round the places that changed, on the drawing.
pub fn paint(app: &App, painter: &Painter) {
    let Some(c) = app.more.compare.as_ref().filter(|c| c.marks && c.instance == app.engine.instance()) else {
        return;
    };
    if c.key.is_none_or(|k| k.1 != app.page) {
        return;
    }
    for r in &c.found.places {
        painter.rect_stroke(
            app.view.rect_to_screen(*r).expand(3.0),
            2.0,
            egui::Stroke::new(2.0, Color32::from_rgb(230, 110, 0)),
            egui::StrokeKind::Outside,
        );
    }
}

pub fn show(app: &mut App, ctx: &Context) {
    let Some(mut c) = app.more.compare.take() else { return };
    // Another drawing in front: the window waits for this one.
    if c.instance != app.engine.instance() {
        if app.docs.iter().enumerate().any(|(i, _)| app.tab_engine(i).is_some_and(|e| e.instance() == c.instance)) {
            app.more.compare = Some(c);
        }
        return;
    }
    let key = (app.engine.revision(), app.page);
    if c.key != Some(key) && !ctx.input(|i| i.pointer.any_down()) {
        c.found = compare(app.doc(), app.page, &c.other).unwrap_or_default();
        c.key = Some(key);
        c.textures = None;
    }
    if c.textures.is_none() && c.found.w > 0 {
        let size = [c.found.w, c.found.h];
        let load = |name: &str, px: &[u8]| {
            let image = egui::ColorImage::from_rgba_unmultiplied(size, px);
            ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
        };
        c.textures = Some([
            load("compare_changes", &c.found.changes),
            load("compare_now", &c.found.now),
            load("compare_before", &c.found.before),
        ]);
    }
    let mut open = true;
    let mut go = None;
    egui::Window::new(tr("compare.title"))
        .id(egui::Id::new("compare_files"))
        .open(&mut open)
        .default_pos(egui::pos2(220.0, 130.0))
        .default_width(420.0)
        .resizable(true)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.label(trf("compare.with", &[("name", &c.name)]));
            ui.horizontal_wrapped(|ui| {
                for l in Look::ALL {
                    if ui.iselectable(c.look == l, l.key()).rich_tip(keyed(l.key())).clicked() {
                        c.look = l;
                    }
                }
            });
            if let Some([changes, now, before]) = &c.textures {
                let most = egui::vec2(ui.available_width().max(200.0), (ctx.content_rect().height() * 0.5).max(160.0));
                let whole = egui::vec2(c.found.w as f32, c.found.h as f32);
                let size = whole * (most.x / whole.x).min(most.y / whole.y);
                let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
                let uv = |a: f32, b: f32| egui::Rect::from_min_max(egui::pos2(a, 0.0), egui::pos2(b, 1.0));
                let all = uv(0.0, 1.0);
                let p = ui.painter_at(rect);
                match c.look {
                    Look::Changes => p.image(changes.id(), rect, all, Color32::WHITE),
                    Look::Now => p.image(now.id(), rect, all, Color32::WHITE),
                    Look::Before => p.image(before.id(), rect, all, Color32::WHITE),
                    Look::Curtain => {
                        if let Some(at) = resp.interact_pointer_pos() {
                            c.curtain = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        }
                        let x = rect.left() + rect.width() * c.curtain;
                        let left = egui::Rect::from_min_max(rect.min, egui::pos2(x, rect.bottom()));
                        let right = egui::Rect::from_min_max(egui::pos2(x, rect.top()), rect.max);
                        p.image(before.id(), left, uv(0.0, c.curtain), Color32::WHITE);
                        p.image(now.id(), right, uv(c.curtain, 1.0), Color32::WHITE);
                        p.vline(x, rect.y_range(), egui::Stroke::new(2.0, Color32::from_rgb(230, 110, 0)))
                    }
                };
                p.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, Color32::GRAY), egui::StrokeKind::Inside);
                // A click on the picture goes to that place in the drawing.
                if resp.clicked() && c.look != Look::Curtain {
                    if let Some(at) = resp.interact_pointer_pos() {
                        let zoom = SIDE / f64::from(whole.x.max(whole.y));
                        let page = app.page_rect();
                        let other = c.other.pages.get(app.doc().pages.iter().position(|p| p.id == app.page).unwrap_or(0));
                        let side = page.width().max(page.height()).max(other.map_or(0.0, |o| o.size.width.max(o.size.height)));
                        let mm = side / SIDE * zoom;
                        let x = f64::from((at.x - rect.left()) / size.x * whole.x) * mm;
                        let y = f64::from((rect.bottom() - at.y) / size.y * whole.y) * mm;
                        go = c
                            .found
                            .places
                            .iter()
                            .find(|r| r.contains(tracedraw_core::geometry::Point::new(x, y)))
                            .copied();
                    }
                }
            }
            let n = c.found.places.len();
            if n == 0 {
                ui.label(tr("compare.same"));
            } else {
                ui.label(trf("compare.places", &[("n", &n.to_string())]));
                ui.horizontal_wrapped(|ui| {
                    for (i, r) in c.found.places.iter().enumerate().take(40) {
                        if ui.small_button((i + 1).to_string()).rich_tip(keyed("compare.go")).clicked() {
                            go = Some(*r);
                        }
                    }
                });
            }
            ui.checkbox(&mut c.marks, tr("compare.marks")).rich_tip(keyed("compare.marks"));
        });
    if open {
        app.more.compare = Some(c);
    }
    if let Some(r) = go {
        app.go_to_change(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{Color, Command, Fill, ShapeKind};

    #[test]
    fn what_is_new_and_what_went_are_found_where_they_are() {
        let mut app = App::headless();
        let rect = |app: &mut App, x: f64, y: f64| {
            app.new_shape_styled(
                ShapeKind::Rect { rect: Rect::new(x, y, x + 20.0, y + 20.0), radius: 0.0, corners: None },
                |s| {
                    s.fill = Fill::Solid(Color::rgb8(0, 0, 200));
                    s.stroke = None;
                },
            )
            .expect("rect")
        };
        let _stays = rect(&mut app, 10.0, 10.0);
        let goes = rect(&mut app, 100.0, 10.0);
        let before = app.doc().clone();
        assert!(compare(app.doc(), app.page, &before).expect("same").places.is_empty());
        app.run(Command::DeleteShapes { shapes: vec![goes] });
        rect(&mut app, 100.0, 200.0);
        let f = compare(app.doc(), app.page, &before).expect("found");
        assert_eq!(f.places.len(), 2, "{:?}", f.places);
        for (y, ink) in [(10.0, GONE), (200.0, ADDED)] {
            let want = Rect::new(100.0, y, 120.0, y + 20.0);
            let near = f.places.iter().any(|r| {
                (r.center() - want.center()).hypot() < 4.0 && (r.width() - 20.0).abs() < 8.0
            });
            assert!(near, "{want:?} {:?}", f.places);
            let zoom = SIDE / app.page_rect().height();
            let i = ((app.page_rect().height() - y - 10.0) * zoom) as usize * f.w + (110.0 * zoom) as usize;
            assert_eq!(f.changes[i * 4..i * 4 + 3], ink);
        }
    }
}
