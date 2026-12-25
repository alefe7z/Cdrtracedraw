//! What a drawing holds opens again as it was after a save as `.cdr`,
//! from version 14 on: in the file's own records or in the members of the
//! package TraceDraw keeps beside them.

use tracedraw_cdr::open_bytes;
use tracedraw_cdr::write::document_to_cdr_version;
use tracedraw_core::live::Effect;
use tracedraw_core::{
    Affine, Color, Document, Fill, Fountain, ParagraphStyle, Point, Rect, Shape, ShapeKind, Size, Stroke, TextAlign,
    TextSpan,
};

fn drawing(build: impl FnOnce(&mut dyn FnMut(ShapeKind) -> Shape) -> Vec<Shape>) -> Document {
    let mut doc = Document::new("Kept", Size::new(300.0, 300.0));
    let mut ids: Vec<_> = (0..200).map(|_| doc.ids_mut().shape()).collect();
    let mut new = |kind: ShapeKind| {
        let mut s = Shape::new(ids.pop().expect("ids"), kind);
        s.stroke = None;
        s
    };
    let shapes = build(&mut new);
    doc.pages[0].layers[0].shapes = shapes;
    doc
}

fn rect(x: f64, y: f64) -> ShapeKind {
    ShapeKind::Rect { rect: Rect::new(x, y, x + 30.0, y + 20.0), radius: 0.0, corners: None }
}

/// The object as text without its ids, numbers to a hundredth.
fn plain(s: &Shape) -> String {
    fn walk(v: &serde_json::Value, out: &mut String, at: &str) {
        use serde_json::Value::*;
        match v {
            Object(m) => m.iter().filter(|(k, _)| !matches!(k.as_str(), "id" | "uid" | "name")).for_each(|(k, v)| {
                walk(v, out, &format!("{at}.{k}"));
            }),
            Array(a) => a.iter().enumerate().for_each(|(i, v)| walk(v, out, &format!("{at}[{i}]"))),
            Number(n) => out.push_str(&format!("{at}={:.1}\n", n.as_f64().unwrap_or(0.0) + 0.0)),
            other => out.push_str(&format!("{at}={other}\n")),
        }
    }
    let mut out = String::new();
    walk(&serde_json::to_value(s).expect("json"), &mut out, "");
    out
}

fn differs(a: &Shape, b: &Shape) -> Vec<String> {
    let (a, b) = (plain(a), plain(b));
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let mut out: Vec<String> = x.iter().filter(|l| !y.contains(l)).map(|l| format!("-{l}")).collect();
    out.extend(y.iter().filter(|l| !x.contains(l)).map(|l| format!("+{l}")));
    out
}

fn table() -> tracedraw_core::Table {
    let mut t = tracedraw_core::Table::new(
        Rect::new(20.0, 200.0, 120.0, 260.0),
        3,
        4,
        Some(Stroke { width: 0.3, ..Stroke::default() }),
    );
    t.col_widths = vec![10.0, 40.0, 30.0, 20.0];
    t.cell_fill = Fill::Solid(Color::cmyk8(20, 0, 0, 0));
    t.cells[1].text = vec![TextSpan::new("Price", "Noto Sans", 10.0)];
    t.cells[1].align = TextAlign::Center;
    t.cells[2].fill = Some(Fill::Solid(Color::cmyk8(0, 200, 0, 0)));
    t.cells.retain(|c| (c.row, c.col) != (2, 1));
    if let Some(c) = t.cells.iter_mut().find(|c| (c.row, c.col) == (2, 0)) {
        c.col_span = 2;
    }
    t
}

fn text(words: &str, para: ParagraphStyle, at: f64) -> ShapeKind {
    ShapeKind::Text {
        spans: vec![TextSpan::new(words, "Noto Sans", 12.0)],
        origin: Point::new(20.0, at),
        frame: Some(Size::new(90.0, 40.0)),
        align: TextAlign::Left,
        para,
        on_path: None,
    }
}

fn cases() -> Vec<(&'static str, Document)> {
    let red = Fill::Solid(Color::cmyk8(0, 255, 255, 0));
    let mut out: Vec<(&'static str, Document)> = Vec::new();
    out.push(("table", drawing(|n| vec![n(ShapeKind::Table(table()))])));
    out.push((
        "turned table",
        drawing(|n| {
            let mut t = n(ShapeKind::Table(table()));
            t.transform = Affine::rotate_about(0.4, Point::new(70.0, 230.0));
            vec![t]
        }),
    ));
    out.push((
        "table in a group",
        drawing(|n| {
            let mut low = table();
            low.rect = Rect::new(20.0, 20.0, 120.0, 80.0);
            let kids = vec![n(ShapeKind::Table(table())), n(ShapeKind::Table(low))];
            vec![n(ShapeKind::Group { children: kids })]
        }),
    ));
    out.push((
        "bullets, a drop cap and tabs",
        drawing(|n| {
            let mut p = ParagraphStyle { bullets: true, bullet_char: "•".into(), bullet_indent: 5.0, ..Default::default() };
            let a = n(text("One\nTwo", p.clone(), 250.0));
            p.bullets = false;
            p.drop_cap_lines = 3;
            let b = n(text("A long line of words that goes on for a while and then a little more", p.clone(), 180.0));
            p.drop_cap_lines = 0;
            p.columns = 2;
            p.gutter = 5.0;
            p.tabs = vec![tracedraw_core::document::TabStop::left(20.0)];
            vec![a, b, n(text("a\tb\nc\td", p, 110.0))]
        }),
    ));
    for (name, mask) in [
        ("a graded transparency", Fill::Fountain(Fountain::two(tracedraw_core::FountainKind::Linear, Color::WHITE, Color::BLACK, 0.0))),
        ("a pattern transparency", Fill::Pattern(tracedraw_core::Pattern::TwoColor {
                tile: tracedraw_core::PatternTile::Checker,
                front: Color::BLACK,
                back: Color::WHITE,
                size_mm: 5.0,
                placement: Default::default(),
            })),
        ("a texture transparency", Fill::Texture(tracedraw_core::Texture {
                kind: tracedraw_core::TextureKind::Clouds,
                color_a: Color::WHITE,
                color_b: Color::BLACK,
                scale: 10.0,
                seed: 7,
            })),
    ] {
        let red = red.clone();
        out.push((
            name,
            drawing(|n| {
                let mut s = n(rect(50.0, 50.0));
                s.fill = red;
                s.effects = vec![Effect::Transparency {
                    mask,
                    target: 2,
                    merge: Default::default(),
                }];
                vec![s]
            }),
        ));
    }
    out.push((
        "a group with a transparency, a merge and a shadow",
        drawing(|n| {
            let mut a = n(rect(50.0, 50.0));
            a.fill = red.clone();
            let b = n(rect(70.0, 60.0));
            let mut g = n(ShapeKind::Group { children: vec![a, b] });
            g.opacity = 0.5;
            g.shadow = Some(Default::default());
            vec![g]
        }),
    ));
    out.push((
        "further fills and outlines",
        drawing(|n| {
            let mut s = n(rect(50.0, 50.0));
            s.fill = red.clone();
            s.extra_fills = vec![Fill::Solid(Color::cmyk8(255, 0, 0, 0))];
            s.stroke = Some(Stroke { width: 4.0, ..Stroke::default() });
            s.extra_strokes = vec![Stroke { width: 1.0, color: Color::WHITE, ..Stroke::default() }];
            vec![s]
        }),
    ));
    out.push((
        "a curve that remembers its spline and one its shape",
        drawing(|n| {
            let points = vec![Point::new(10.0, 10.0), Point::new(60.0, 90.0), Point::new(120.0, 10.0)];
            let path = tracedraw_core::geometry::bspline_path(&points, false);
            let mut a = n(ShapeKind::Path { path: path.clone(), closed: false });
            a.stroke = Some(Stroke::default());
            a.spline = Some(points);
            let mut b = n(ShapeKind::Path { path, closed: false });
            b.common_shape = Some(Box::new(tracedraw_core::document::CommonShapeParams {
                shape: "star".into(),
                rect: Rect::new(0.0, 0.0, 9.0, 9.0),
                values: vec![0.5],
            }));
            vec![a, b]
        }),
    ));
    out.push((
        "an opacity mask",
        drawing(|n| {
            let mut frame = n(rect(50.0, 50.0));
            frame.fill = Fill::Fountain(Fountain::two(tracedraw_core::FountainKind::Linear, Color::WHITE, Color::BLACK, 0.0));
            let mut inner = n(rect(55.0, 55.0));
            inner.fill = red.clone();
            let mut s = n(ShapeKind::ClipFrame { frame: Box::new(frame), contents: vec![inner] });
            s.opacity_mask = Some(Default::default());
            vec![s]
        }),
    ));
    out
}

/// What the drawing itself holds besides its objects.
#[test]
fn the_setup_and_the_comments_open_again() {
    let mut doc = drawing(|n| vec![n(rect(10.0, 10.0))]);
    doc.metadata.bleed = 3.5;
    doc.metadata.fill_open_curves = true;
    doc.metadata.margins = Some(tracedraw_core::document::PageMargins::uniform(12.0));
    doc.data = vec![("job".into(), "42".into())];
    doc.comments = vec![tracedraw_core::document::Comment {
        id: 1,
        page: doc.pages[0].id,
        mark: tracedraw_core::document::CommentMark::Pin { at: Point::new(5.0, 6.0) },
        author: "A".into(),
        time: 5,
        text: "Larger".into(),
        replies: Vec::new(),
        resolved: false,
    }];
    for v in [15, 21, 27] {
        let back = open_bytes(&document_to_cdr_version(&doc, v), "Kept").expect("opens").0;
        assert_eq!(back.metadata.bleed, 3.5, "version {v}");
        assert!(back.metadata.fill_open_curves);
        assert_eq!(back.metadata.margins, doc.metadata.margins);
        assert_eq!(back.data, doc.data);
        assert_eq!(back.comments.len(), 1);
        assert_eq!(back.comments[0].page, back.pages[0].id);
        assert_eq!(back.comments[0].text, "Larger");
    }
}

#[test]
fn drawings_open_again_as_they_were() {
    tracedraw_text::install();
    let mut lost = Vec::new();
    for (name, doc) in cases() {
        let was = &doc.pages[0].layers[0].shapes;
        for v in [15, 17, 21, 27] {
            let bytes = document_to_cdr_version(&doc, v);
            let back = open_bytes(&bytes, "Kept").expect("opens").0;
            let now: Vec<&Shape> = back.pages[0].layers.iter().flat_map(|l| &l.shapes).collect();
            if now.len() != was.len() {
                lost.push(format!("{name}, version {v}: {} objects became {}", was.len(), now.len()));
                continue;
            }
            for (a, b) in was.iter().zip(now) {
                let d = differs(a, b);
                if !d.is_empty() {
                    lost.push(format!("{name}, version {v}:\n   {}", d[..d.len().min(16)].join("\n   ")));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
