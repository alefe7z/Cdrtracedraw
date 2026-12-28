//! Studio and Modules > Footwear > Tech Sheet: a production sheet
//! page built from the drawing itself. The page lists every closed
//! piece of the current page with the perimeter and area the TraceCut
//! measure finds, so the numbers on the sheet are the numbers the
//! cutter works with. Everything on the sheet is a plain editable
//! object (texts, lines, rectangles) made in one undo step.
//!
//! This module also holds the small shape builders the footwear
//! sector shares (texts, rectangles, lines, paths with a fresh id),
//! so the grading summary page is drawn by the same code.

use crate::app::App;
use tracedraw_core::{
    document::ShapeKind,
    geometry::{BezPath, Point, Rect},
    Color, Command, Fill, Shape, ShapeId, Stroke, TextSpan,
};

/// The font the sheet's texts are set in (the one the imposition
/// marks use).
pub const FONT: &str = "DejaVu Sans";

/// Page margin of the sheet, in millimetres.
pub const MARGIN_MM: f64 = 15.0;

/// Height of one table row before it is compressed to fit.
pub const ROW_HEIGHT_MM: f64 = 7.0;

/// The least height a table row is compressed to.
pub const ROW_MIN_HEIGHT_MM: f64 = 4.5;

/// Point size of the sheet's title.
pub const TITLE_PT: f64 = 16.0;

/// Point size of the sheet's ordinary text.
pub const TEXT_PT: f64 = 10.0;

/// Point size of the table's text.
pub const TABLE_PT: f64 = 9.0;

/// Millimetres one point of type stands high.
pub const PT_MM: f64 = 25.4 / 72.0;

/// A text object: one span, left aligned, its baseline starting at
/// `origin` (page coordinates run upwards, so the glyphs stand on the
/// baseline and rise from it).
pub fn text_shape(id: ShapeId, text: &str, origin: Point, size_pt: f64, bold: bool) -> Shape {
    let mut span = TextSpan::new(text, FONT, size_pt);
    span.bold = bold;
    let mut s = Shape::new(
        id,
        ShapeKind::Text {
            spans: vec![span],
            origin,
            frame: None,
            align: tracedraw_core::document::TextAlign::Left,
            para: Default::default(),
            on_path: None,
        },
    );
    s.fill = Fill::Solid(Color::BLACK);
    s
}

/// A rectangle object with the given fill and stroke.
pub fn rect_shape(id: ShapeId, rect: Rect, fill: Fill, stroke: Option<Stroke>) -> Shape {
    let mut s = Shape::new(
        id,
        ShapeKind::Rect {
            rect,
            radius: 0.0,
            corners: None,
        },
    );
    s.fill = fill;
    s.stroke = stroke;
    s
}

/// An open polyline object in black, `width` thick.
pub fn line_shape(id: ShapeId, points: &[(f64, f64)], width: f64) -> Shape {
    let mut p = BezPath::new();
    if let Some(&(x, y)) = points.first() {
        p.move_to((x, y));
        for &(x, y) in &points[1..] {
            p.line_to((x, y));
        }
    }
    path_shape(
        id,
        p,
        false,
        Fill::None,
        Some(Stroke::new(Color::BLACK, width)),
    )
}

/// A free path object with the given fill and stroke.
pub fn path_shape(
    id: ShapeId,
    path: BezPath,
    closed: bool,
    fill: Fill,
    stroke: Option<Stroke>,
) -> Shape {
    let mut s = Shape::new(id, ShapeKind::Path { path, closed });
    s.fill = fill;
    s.stroke = stroke;
    s
}

/// A millimetre value with one decimal, as the trade writes it.
pub fn fmt_mm(v: f64) -> String {
    format!("{v:.1}")
}

/// One piece of the sheet: its name and the measures TraceCut finds.
#[derive(Debug, Clone, PartialEq)]
pub struct PieceRow {
    /// The object's own name, or the generated "Piece N".
    pub name: String,
    /// Outline length, millimetres.
    pub perimeter: f64,
    /// Net area (outer minus holes), square millimetres.
    pub area: f64,
}

/// The closed pieces of a page, in drawing order (bottom layer first,
/// bottom object first): every object whose outlines hold at least
/// one closed subpath. Text objects and bitmaps are annotations, not
/// pieces, and are left out. A group counts as one piece, measured by
/// the outlines of its members, as the cutter sees it.
pub fn page_pieces(app: &App, page: tracedraw_core::PageId) -> Vec<PieceRow> {
    let doc = app.doc();
    let Ok(p) = doc.page(page) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for layer in &p.layers {
        for shape in &layer.shapes {
            if matches!(
                shape.kind,
                ShapeKind::Text { .. } | ShapeKind::Bitmap { .. }
            ) {
                continue;
            }
            let outlines = app.tracecut_outlines(&[shape.id]);
            let Some(paths) = outlines.into_iter().next() else {
                continue;
            };
            if paths.is_empty() {
                continue;
            }
            let m = tracedraw_tracecut::measure::measure_object(&paths);
            if m.closed_paths == 0 {
                continue;
            }
            let name = shape
                .name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| {
                    crate::i18n::trf(
                        "tech_sheet.piece_n",
                        &[("n", &(rows.len() + 1).to_string())],
                    )
                });
            rows.push(PieceRow {
                name,
                perimeter: m.length,
                area: m.area,
            });
        }
    }
    rows
}

/// Today's date, ISO form (the form the program writes elsewhere).
pub fn today() -> String {
    jiff::Zoned::now().date().to_string()
}

/// The sheet's shapes for a page of `size`, a document called `title`
/// dated `date`, and the pieces `rows`: title, header block, the
/// table with its header, one row per piece, the totals row and the
/// observations block. Ids are placeholders from `next_id`; the
/// InsertPage command that carries the shapes gives them fresh ones.
pub fn sheet_shapes(
    mut next_id: impl FnMut() -> ShapeId,
    size: tracedraw_core::geometry::Size,
    title: &str,
    date: &str,
    rows: &[PieceRow],
) -> Vec<Shape> {
    let mut out: Vec<Shape> = Vec::new();
    let (w, h) = (size.width, size.height);
    let m = MARGIN_MM;
    let x0 = m;
    let x1 = w - m;
    // Column edges: number, name, perimeter, area, quantity.
    let col_n = 10.0;
    let col_qty = 12.0;
    let col_per = 32.0;
    let col_area = 32.0;
    let col_name = (x1 - x0 - col_n - col_qty - col_per - col_area).max(20.0);
    let xs = [
        x0,
        x0 + col_n,
        x0 + col_n + col_name,
        x0 + col_n + col_name + col_per,
        x0 + col_n + col_name + col_per + col_area,
        x1,
    ];
    let hair = || Stroke::new(Color::BLACK, 0.25);

    // Title, standing on its baseline below the top edge.
    let mut y = h - m - TITLE_PT * PT_MM;
    out.push(text_shape(
        next_id(),
        &crate::i18n::tr("tech_sheet.title"),
        Point::new(x0, y),
        TITLE_PT,
        true,
    ));
    // Header block: the document, the date, and the fields the user
    // fills in on the sheet itself (they are text objects, so they
    // are edited like any text).
    let step = 6.0;
    let blank = "____________________";
    let header = [
        crate::i18n::trf("tech_sheet.document", &[("name", title)]),
        crate::i18n::trf("tech_sheet.date", &[("date", date)]),
        crate::i18n::trf("tech_sheet.material", &[("blank", blank)]),
        crate::i18n::trf("tech_sheet.model", &[("blank", blank)]),
        crate::i18n::trf("tech_sheet.responsible", &[("blank", blank)]),
    ];
    for line in header {
        y -= step;
        out.push(text_shape(
            next_id(),
            &line,
            Point::new(x0, y),
            TEXT_PT,
            false,
        ));
    }

    // The table. Its rows compress toward ROW_MIN_HEIGHT_MM when the
    // pieces do not fit over the observations block; a drawing with
    // more pieces than fit at that height runs past the bottom margin
    // (the behaviour doc says so).
    let table_top = y - 4.0;
    let obs_h = 26.0;
    let avail = (table_top - (m + obs_h + 6.0)).max(ROW_HEIGHT_MM);
    let rows_total = rows.len() as f64 + 2.0; // header and totals rows
    let row_h = (avail / rows_total).clamp(ROW_MIN_HEIGHT_MM, ROW_HEIGHT_MM);
    let text_dy = (row_h - TABLE_PT * PT_MM) / 2.0;
    let cell_text = |out: &mut Vec<Shape>,
                     next_id: &mut dyn FnMut() -> ShapeId,
                     col: usize,
                     row_top: f64,
                     text: &str,
                     bold: bool| {
        out.push(text_shape(
            next_id(),
            text,
            Point::new(xs[col] + 1.5, row_top - row_h + text_dy),
            TABLE_PT,
            bold,
        ));
    };
    let heads = [
        crate::i18n::tr("tech_sheet.col_number"),
        crate::i18n::tr("tech_sheet.col_piece"),
        crate::i18n::tr("tech_sheet.col_perimeter"),
        crate::i18n::tr("tech_sheet.col_area"),
        crate::i18n::tr("tech_sheet.col_qty"),
    ];
    for (i, head) in heads.iter().enumerate() {
        cell_text(&mut out, &mut next_id, i, table_top, head, true);
    }
    let mut row_top = table_top;
    let mut total_per = 0.0;
    let mut total_area = 0.0;
    for (i, row) in rows.iter().enumerate() {
        row_top -= row_h;
        total_per += row.perimeter;
        total_area += row.area;
        let cells = [
            (i + 1).to_string(),
            row.name.clone(),
            fmt_mm(row.perimeter),
            fmt_mm(row.area),
            "1".to_string(),
        ];
        for (c, cell) in cells.iter().enumerate() {
            cell_text(&mut out, &mut next_id, c, row_top, cell, false);
        }
    }
    row_top -= row_h;
    let totals = [
        String::new(),
        crate::i18n::tr("tech_sheet.total"),
        fmt_mm(total_per),
        fmt_mm(total_area),
        rows.len().to_string(),
    ];
    for (c, cell) in totals.iter().enumerate() {
        cell_text(&mut out, &mut next_id, c, row_top, cell, true);
    }
    let table_bottom = row_top - row_h;
    // The table's frame, its column lines and a line under every row.
    out.push(rect_shape(
        next_id(),
        Rect::new(x0, table_bottom, x1, table_top),
        Fill::None,
        Some(hair()),
    ));
    for &cx in &xs[1..5] {
        out.push(line_shape(
            next_id(),
            &[(cx, table_bottom), (cx, table_top)],
            0.25,
        ));
    }
    let mut ly = table_top;
    while ly > table_bottom + 0.01 {
        ly -= row_h;
        if ly > table_bottom + 0.01 {
            out.push(line_shape(next_id(), &[(x0, ly), (x1, ly)], 0.25));
        }
    }

    // Observations: a label and an empty box under the table, as far
    // down as the bottom margin allows.
    let obs_top = table_bottom - 6.0;
    out.push(text_shape(
        next_id(),
        &crate::i18n::tr("tech_sheet.observations"),
        Point::new(x0, obs_top - TEXT_PT * PT_MM),
        TEXT_PT,
        true,
    ));
    let obs_bottom = (obs_top - 4.0 - obs_h).max(m);
    if obs_top - 4.0 > obs_bottom {
        out.push(rect_shape(
            next_id(),
            Rect::new(x0, obs_bottom, x1, obs_top - 4.0),
            Fill::None,
            Some(hair()),
        ));
    }
    out
}

/// Tech Sheet: a new page after the current one holding the sheet of
/// the current page, as one undo step; the sheet page becomes the
/// current one. Returns how many pieces the sheet lists.
pub fn apply_tech_sheet(app: &mut App) -> usize {
    let page = app.page;
    let rows = page_pieces(app, page);
    let size = app.page_size();
    let title = {
        let t = app.doc().title.clone();
        if t.trim().is_empty() {
            crate::i18n::tr("tech_sheet.untitled")
        } else {
            t
        }
    };
    let at = app
        .doc()
        .pages
        .iter()
        .position(|p| p.id == page)
        .map(|i| i + 1)
        .unwrap_or(app.doc().pages.len());
    let mut counter = 0u64;
    let shapes = sheet_shapes(
        || {
            counter += 1;
            ShapeId(counter)
        },
        size,
        &title,
        &today(),
        &rows,
    );
    let cmd = Command::InsertPage {
        at,
        name: Some(crate::i18n::tr("tech_sheet.page_name")),
        size,
        layer: Some(crate::i18n::tr("tech_sheet.layer")),
        shapes,
    };
    if let Err(e) = app.engine.run_batch("Tech Sheet", &[cmd]) {
        app.status = format!("Tech Sheet: {e}");
        return 0;
    }
    if let Some(p) = app.doc().pages.get(at) {
        app.page = p.id;
    }
    app.raster.borrow_mut().invalidate();
    rows.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Size;

    fn two_rows() -> Vec<PieceRow> {
        vec![
            PieceRow {
                name: "Vamp".into(),
                perimeter: 400.0,
                area: 5000.0,
            },
            PieceRow {
                name: "Quarter".into(),
                perimeter: 300.0,
                area: 3200.5,
            },
        ]
    }

    #[test]
    fn the_sheet_holds_a_title_a_table_and_totals() {
        let mut n = 0u64;
        let shapes = sheet_shapes(
            || {
                n += 1;
                ShapeId(n)
            },
            Size::new(210.0, 297.0),
            "Oxford 40",
            "2026-12-26",
            &two_rows(),
        );
        let texts: Vec<String> = shapes
            .iter()
            .filter_map(|s| match &s.kind {
                ShapeKind::Text { spans, .. } => spans.first().map(|t| t.text.clone()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|t| t.contains("Oxford 40")), "{texts:?}");
        assert!(texts.iter().any(|t| t == "Vamp"), "{texts:?}");
        assert!(
            texts.iter().any(|t| t == "700.0"),
            "perimeter total: {texts:?}"
        );
        assert!(texts.iter().any(|t| t == "8200.5"), "area total: {texts:?}");
        // The rows stack downward without overlapping: the header
        // sits above the first piece, the pieces keep their order
        // and the totals row closes the table.
        let y_of = |want: &str| {
            shapes
                .iter()
                .filter_map(|s| match &s.kind {
                    ShapeKind::Text { spans, origin, .. } => spans
                        .first()
                        .filter(|t| t.text == want)
                        .map(|_| origin.y),
                    _ => None,
                })
                .next()
                .unwrap_or_else(|| panic!("no text {want}"))
        };
        let (head, vamp, quarter, total) =
            (y_of("Piece"), y_of("Vamp"), y_of("Quarter"), y_of("Total"));
        assert!(head - vamp >= 4.0, "header {head} vs first row {vamp}");
        assert!(vamp - quarter >= 4.0, "rows: {vamp} vs {quarter}");
        assert!(quarter - total >= 4.0, "last row {quarter} vs total {total}");
        // One frame rectangle and one observations rectangle.
        let rects = shapes
            .iter()
            .filter(|s| matches!(s.kind, ShapeKind::Rect { .. }))
            .count();
        assert_eq!(rects, 2);
    }

    #[test]
    fn a_sheet_of_a_page_with_two_pieces_lists_both() {
        let mut app = App::headless();
        let page = app.page;
        let layer = app.doc().page(page).expect("page").layers[0].id;
        let mut cmds = Vec::new();
        for (x, name) in [(10.0, "Vamp"), (80.0, "Quarter")] {
            let mut s = Shape::new(
                app.engine.new_shape_id(),
                ShapeKind::Rect {
                    rect: Rect::new(x, 10.0, x + 50.0, 60.0),
                    radius: 0.0,
                    corners: None,
                },
            );
            s.name = Some(name.into());
            cmds.push(Command::AddShape { layer, shape: s });
        }
        app.engine.run_batch("test", &cmds).expect("pieces added");
        let rows = page_pieces(&app, page);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Vamp");
        assert!(
            (rows[0].perimeter - 200.0).abs() < 0.5,
            "{}",
            rows[0].perimeter
        );
        assert!((rows[0].area - 2500.0).abs() < 1.0, "{}", rows[0].area);
        let before = app.doc().pages.len();
        let n = apply_tech_sheet(&mut app);
        assert_eq!(n, 2);
        assert_eq!(app.doc().pages.len(), before + 1);
        assert_eq!(app.doc().pages[1].name, "Tech Sheet");
        // The sheet page is the current one now.
        assert_eq!(app.page, app.doc().pages[1].id);
    }

    #[test]
    fn text_and_open_objects_are_not_pieces() {
        let mut app = App::headless();
        let text = text_shape(ShapeId(1), "note", Point::new(10.0, 10.0), 10.0, false);
        let id = app.engine.new_shape_id();
        let mut text = text;
        text.id = id;
        let line_id = app.engine.new_shape_id();
        let mut line = Shape::new(
            line_id,
            ShapeKind::Path {
                path: {
                    let mut p = BezPath::new();
                    p.move_to((0.0, 0.0));
                    p.line_to((30.0, 0.0));
                    p
                },
                closed: false,
            },
        );
        line.fill = Fill::None;
        let page = app.page;
        let layer = app.doc().page(page).expect("page").layers[0].id;
        app.engine
            .run_batch(
                "test",
                &[
                    Command::AddShape { layer, shape: text },
                    Command::AddShape { layer, shape: line },
                ],
            )
            .expect("added");
        assert!(page_pieces(&app, page).is_empty());
    }
}
