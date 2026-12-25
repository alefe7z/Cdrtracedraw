//! A page of words, lines and pictures for a client, made as an ordinary
//! drawing: the approval sheet and the quote are built with it. Measures
//! in mm, from the top left corner down.

use crate::app::App;
use tracedraw_core::document::TextAlign;
use tracedraw_core::geometry::{BezPath, Point, Rect, Size};
use tracedraw_core::{Color, Document, Fill, Shape, ShapeKind, Stroke, TextSpan};

pub const A4: Size = Size::new(210.0, 297.0);

/// The page being filled.
pub struct Sheet {
    pub doc: Document,
    font: String,
    size: Size,
}

/// The first line of a text stands this much of its size below its top.
const RISE: f64 = 0.78;
const PT: f64 = 25.4 / 72.0;

impl Sheet {
    pub fn new(app: &App, title: String, size: Size) -> Sheet {
        Sheet { doc: App::localized_document(title, size), font: app.text_font.clone(), size }
    }

    fn add(&mut self, kind: ShapeKind, name: &str, look: impl FnOnce(&mut Shape)) {
        let id = self.doc.ids_mut().shape();
        let mut s = Shape::new(id, kind);
        s.fill = Fill::None;
        s.stroke = None;
        s.name = (!name.is_empty()).then(|| name.to_string());
        look(&mut s);
        self.doc.pages[0].layers[0].shapes.push(s);
    }

    /// A line of text, its top at `y`; right of `x`, about it, or left.
    pub fn text(&mut self, x: f64, y: f64, words: &str, pt: f64, bold: bool, align: TextAlign) {
        if words.trim().is_empty() {
            return;
        }
        let mut span = TextSpan::new(words, self.font.clone(), pt);
        span.bold = bold;
        let kind = ShapeKind::Text {
            spans: vec![span],
            origin: Point::new(x, self.size.height - y - pt * PT * RISE),
            frame: None,
            align,
            para: Default::default(),
            on_path: None,
        };
        self.add(kind, "", |s| s.fill = Fill::Solid(Color::BLACK));
    }

    /// Text kept to `width`, its lines broken by the words; how far down
    /// it goes.
    pub fn paragraph(&mut self, x: f64, y: f64, width: f64, words: &str, pt: f64) -> f64 {
        let mut lines: Vec<String> = Vec::new();
        for part in words.lines() {
            let mut line = String::new();
            for word in part.split_whitespace() {
                let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.width(&longer, pt) > width {
                    lines.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = longer;
                }
            }
            lines.push(line);
        }
        let step = pt * PT * 1.3;
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + step * i as f64, l, pt, false, TextAlign::Left);
        }
        y + step * lines.len() as f64
    }

    /// How wide `words` are.
    pub fn width(&self, words: &str, pt: f64) -> f64 {
        let span = TextSpan::new(words, self.font.clone(), pt);
        tracedraw_text::fonts().outline(&[span]).bounds.width()
    }

    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, width: f64) {
        let h = self.size.height;
        let mut path = BezPath::new();
        path.move_to((x0, h - y0));
        path.line_to((x1, h - y1));
        self.add(ShapeKind::Path { path, closed: false }, "", |s| {
            s.stroke = Some(Stroke { color: Color::BLACK, width, ..Stroke::default() });
        });
    }

    fn rect(&self, x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect::new(x, self.size.height - y - h, x + w, self.size.height - y)
    }

    pub fn area(&mut self, x: f64, y: f64, w: f64, h: f64, fill: Fill, line: f64) {
        let rect = self.rect(x, y, w, h);
        self.add(ShapeKind::Rect { rect, radius: 0.0, corners: None }, "", |s| {
            s.fill = fill;
            s.stroke = (line > 0.0).then(|| Stroke { color: Color::BLACK, width: line, ..Stroke::default() });
        });
    }

    /// A picture as large as fits the box, in its middle: where it lies.
    pub fn picture(&mut self, x: f64, y: f64, w: f64, h: f64, img: &image::RgbaImage, name: &str) -> Option<Rect> {
        let (pw, ph) = (f64::from(img.width()).max(1.0), f64::from(img.height()).max(1.0));
        let k = (w / pw).min(h / ph);
        let (sw, sh) = (pw * k, ph * k);
        let rect = self.rect(x + (w - sw) / 2.0, y + (h - sh) / 2.0, sw, sh);
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
        let kind = ShapeKind::Bitmap {
            rect,
            width_px: img.width(),
            height_px: img.height(),
            png: png.into(),
            fx: None,
        };
        self.add(kind, name, |_| {});
        Some(rect)
    }
}

/// What the page is made of, off the program's own thread or on it.
impl App {
    /// The selection as a picture for a box `w` x `h` mm of a printed
    /// page, clear where it is empty.
    pub(crate) fn art_for_sheet(&self, w: f64, h: f64) -> Option<image::RgbaImage> {
        let bounds = self.drawn_selection_box()?;
        let doc = self.selection_alone(bounds)?;
        let area = Rect::from_origin_size((0.0, 0.0), bounds.size());
        let scale = (w / area.width()).min(h / area.height());
        let (raw, pw, ph) =
            crate::effect_drag_preview::render_area(&doc, doc.pages.first()?.id, area, scale * 300.0 / 25.4)?;
        let mut img = image::RgbaImage::from_raw(pw, ph, raw)?;
        for p in img.pixels_mut().filter(|p| p[3] > 0 && p[3] < 255) {
            let a = u32::from(p[3]);
            (0..3).for_each(|c| p[c] = (u32::from(p[c]) * 255 / a).min(255) as u8);
        }
        Some(img)
    }

    /// The box of the selection with its outlines.
    pub(crate) fn drawn_selection_box(&self) -> Option<Rect> {
        self.selected_shapes()
            .iter()
            .map(|s| {
                let r = crate::interaction::outline_reach(s, s.transform);
                self.own_visual_bounds(s).inflate(r, r)
            })
            .reduce(|a, b| a.union(b))
            .filter(|b| b.width() > 1e-6 && b.height() > 1e-6 && b.width().is_finite() && b.height().is_finite())
    }

    /// Open `doc` as a new drawing, and, when `pdf`, ask where its PDF
    /// goes too.
    pub(crate) fn open_sheet(&mut self, doc: Document, pdf: bool) {
        let name = format!("{}.pdf", doc.title);
        self.open_document(doc, None);
        self.engine.mark_unsaved();
        if pdf {
            crate::files::Dialog::new()
                .add_filter("PDF", &["pdf"])
                .set_file_name(name.replace(['/', '\\', ':'], "-"))
                .save_file(self, |app, path| {
                    let bytes = tracedraw_io::pdf::document_to_pdf(&tracedraw_io::for_output(app.doc()));
                    app.status = match crate::files::write(&path, bytes) {
                        Ok(()) => crate::i18n::trf("status.exported", &[("path", &path.display().to_string())]),
                        Err(e) => crate::i18n::trf("status.save_failed", &[("e", &e.to_string())]),
                    };
                });
        }
    }
}

/// Today as the language writes it.
pub fn today() -> String {
    let now = jiff::Zoned::now();
    let how = match crate::i18n::language().as_str() {
        "en" => "%Y-%m-%d",
        "de" | "ru" | "pl" | "cs" | "tr" | "uk" | "fi" | "nb" | "ro" => "%d.%m.%Y",
        "ja" | "zh-CN" | "zh-TW" | "ko" => "%Y/%m/%d",
        _ => "%d/%m/%Y",
    };
    now.strftime(how).to_string()
}

/// `v` with two decimals and the sign of the money before it, written as
/// the language does.
pub fn money(v: f64, sign: &str) -> String {
    let point = matches!(crate::i18n::language().as_str(), "en" | "ja" | "ko" | "zh-CN" | "zh-TW" | "hi" | "th");
    let cents = (v.abs() * 100.0).round() as u64;
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(if point { ',' } else { '.' });
        }
        grouped.push(c);
    }
    let minus = if v < 0.0 && cents > 0 { "-" } else { "" };
    let sep = if point { '.' } else { ',' };
    format!("{minus}{} {grouped}{sep}{:02}", sign.trim(), cents % 100).trim().to_string()
}

// The approval page's test is here and not in `approval_sheet`: `install`
// holds for the whole test process, and tests of modules earlier in the
// alphabet (`blend_link`) measure without the text engine.
#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::approval_sheet::{scale_text, Approval};
    use crate::sheet::A4;
    use tracedraw_core::{Color, Fill, ShapeKind};
    use tracedraw_core::geometry::Rect;

    #[test]
    fn the_approval_sheet_holds_the_art_its_size_and_its_colours() {
        tracedraw_text::install();
        let mut app = App::headless();
        assert!(app.approval_sheet(&Approval::default()).is_none(), "nothing selected");
        let id = app
            .new_shape_styled(
                ShapeKind::Rect { rect: Rect::new(0.0, 0.0, 400.0, 200.0), radius: 0.0, corners: None },
                |s| {
                    s.fill = Fill::Solid(Color::cmyk8(255, 0, 0, 0));
                    s.stroke = None;
                },
            )
            .expect("rect");
        app.select(vec![id]);
        for mockup in [false, true] {
            let st = Approval { client: "Ana".into(), job: "Banner".into(), mockup, notes: "a b\nc".into(), ..Approval::default() };
            let doc = app.approval_sheet(&st).expect("made");
            assert_eq!(doc.pages.len(), 1);
            let shapes = &doc.pages[0].layers[0].shapes;
            let words: Vec<String> = shapes
                .iter()
                .filter_map(|s| match &s.kind {
                    ShapeKind::Text { spans, .. } => Some(tracedraw_core::spans_text(spans)),
                    _ => None,
                })
                .collect();
            let all = words.join("\n");
            for part in ["Ana", "Banner", "400", "200", "1:", "C: 100 M: 0 Y: 0 K: 0"] {
                assert!(all.contains(part), "{part}: {all}");
            }
            let pictures = shapes.iter().filter(|s| matches!(s.kind, ShapeKind::Bitmap { .. })).count();
            assert!(pictures >= 1);
            // Everything lies on the page.
            let page = Rect::from_origin_size((0.0, 0.0), A4);
            for s in shapes {
                assert!(page.inflate(0.1, 0.1).contains_rect(s.bounds()), "{:?}", s.bounds());
            }
            assert!(tracedraw_io::pdf::document_to_pdf(&doc).starts_with(b"%PDF"));
        }
        assert_eq!(scale_text(0.25), "1:4");
        assert_eq!(scale_text(2.0), "2:1");
    }
}
