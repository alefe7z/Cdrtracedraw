//! Studio and Modules > Silk Screen: the silk screen sector. The tools
//! the owner named for screen printing work: silk registration marks,
//! the screen engraving height line, ready screen sizes, a registration
//! template (gabarito), corner marks and the halftone screen for
//! gradients. Every tool builds real objects through commands on a
//! layer of its own, so each one is one undo step and the objects stay
//! editable. All lengths in millimetres.

use crate::app::App;
use tracedraw_core::{
    document::ShapeKind,
    geometry::{BezPath, Point, Rect, Size},
    Color, Command, Fill, Shape, Stroke,
};

/// Distance from the top edge of the screen frame to the engraving
/// height line: where the engraved area starts, the trade's usual
/// allowance between the frame and the print.
pub const ENGRAVING_HEIGHT_OFFSET_MM: f64 = 30.0;

/// How far inside the area a silk registration mark sits, from each
/// edge it belongs to.
pub const MARK_INSET_MM: f64 = 10.0;

/// Radius of a registration mark's circle.
pub const MARK_RADIUS_MM: f64 = 3.0;

/// Half the length of a registration mark's crosshair.
pub const MARK_ARM_MM: f64 = 6.0;

/// How far outside the area a corner mark sits.
pub const CORNER_OFFSET_MM: f64 = 3.0;

/// Length of one arm of a corner mark.
pub const CORNER_ARM_MM: f64 = 10.0;

/// Distance from the bottom edge of the area to the registration
/// template's base line.
pub const TEMPLATE_BASE_OFFSET_MM: f64 = 15.0;

/// The screen sizes the menu offers, centimetres across and down, as
/// the trade names them; applied to the page in millimetres.
pub const SCREEN_SIZES_CM: [(f64, f64); 6] = [
    (30.0, 40.0),
    (40.0, 50.0),
    (50.0, 60.0),
    (60.0, 70.0),
    (70.0, 90.0),
    (80.0, 100.0),
];

/// A screen size's name, as the trade writes it ("30 x 40 cm").
pub fn screen_size_label(size_cm: (f64, f64)) -> String {
    let whole = |v: f64| {
        if v == v.trunc() {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    };
    format!("{} x {} cm", whole(size_cm.0), whole(size_cm.1))
}

/// The area the marks go on: the selection's box when something is
/// selected, else the whole page.
pub fn target_area(app: &App) -> Rect {
    if let Some(r) = app
        .selection_bounds()
        .filter(|r| r.width() > 1e-6 && r.height() > 1e-6)
    {
        return r;
    }
    let s = app.page_size();
    Rect::new(0.0, 0.0, s.width, s.height)
}

/// The page itself as a rectangle.
fn page_area(app: &App) -> Rect {
    let s = app.page_size();
    Rect::new(0.0, 0.0, s.width, s.height)
}

fn hair(width: f64) -> Option<Stroke> {
    Some(Stroke::new(Color::Registration, width))
}

/// A shape named `name` with the given fill and stroke, its id fresh
/// from the engine (the pattern of `border_grommet`).
fn named(app: &mut App, kind: ShapeKind, fill: Fill, stroke: Option<Stroke>, name: &str) -> Shape {
    let id = app.engine.new_shape_id();
    let mut s = Shape::new(id, kind);
    s.fill = fill;
    s.stroke = stroke;
    s.name = Some(name.into());
    s
}

fn line_kind(points: &[(f64, f64)]) -> ShapeKind {
    let mut p = BezPath::new();
    if let Some(&(x, y)) = points.first() {
        p.move_to((x, y));
        for &(x, y) in &points[1..] {
            p.line_to((x, y));
        }
    }
    ShapeKind::Path {
        path: p,
        closed: false,
    }
}

/// Put `shapes` on a new Silk Screen layer of the current page, as one
/// undo step for the layer and one for the shapes (the pattern of
/// `border_grommet::apply`). Returns how many shapes went in.
fn place(app: &mut App, label: &'static str, shapes: Vec<Shape>) -> usize {
    if shapes.is_empty() {
        return 0;
    }
    let page = app.page;
    let layer_cmd = Command::AddLayer {
        page,
        name: crate::i18n::tr("silk_screen.layer"),
    };
    if let Err(e) = app.engine.run_batch(label, &[layer_cmd]) {
        app.status = format!("{label}: {e}");
        return 0;
    }
    let layer = app
        .doc()
        .page(page)
        .ok()
        .and_then(|p| p.layers.last().map(|l| l.id));
    let Some(layer) = layer else {
        return 0;
    };
    let count = shapes.len();
    let cmds: Vec<Command> = shapes
        .into_iter()
        .map(|shape| Command::AddShape { layer, shape })
        .collect();
    if let Err(e) = app.engine.run_batch(label, &cmds) {
        app.status = format!("{label}: {e}");
        return 0;
    }
    app.raster.borrow_mut().invalidate();
    count
}

/// The centres of the eight silk registration marks of `area`: the
/// four corners and the middle of each edge, each inset from the edges
/// it belongs to. A small area insets by a quarter of its smaller side
/// instead, so the marks stay inside.
pub fn mark_centers(area: Rect) -> Vec<Point> {
    let inset = MARK_INSET_MM.min(area.width() / 4.0).min(area.height() / 4.0);
    let (x0, x1, y0, y1) = (area.x0, area.x1, area.y0, area.y1);
    let (cx, cy) = (area.center().x, area.center().y);
    vec![
        Point::new(x0 + inset, y0 + inset),
        Point::new(x1 - inset, y0 + inset),
        Point::new(x1 - inset, y1 - inset),
        Point::new(x0 + inset, y1 - inset),
        Point::new(cx, y0 + inset),
        Point::new(cx, y1 - inset),
        Point::new(x0 + inset, cy),
        Point::new(x1 - inset, cy),
    ]
}

/// One registration mark at `centre`: a circle with a crosshair
/// through it, in the registration colour that prints on every
/// separation.
fn registration_mark(app: &mut App, centre: Point) -> Vec<Shape> {
    let name = crate::i18n::tr("silk_screen.mark");
    let circle = named(
        app,
        ShapeKind::Ellipse {
            rect: Rect::from_center_size(
                centre,
                Size::new(MARK_RADIUS_MM * 2.0, MARK_RADIUS_MM * 2.0),
            ),
            arc: None,
        },
        Fill::None,
        hair(0.25),
        &name,
    );
    let (x, y) = (centre.x, centre.y);
    let cross = named(
        app,
        {
            let mut p = BezPath::new();
            p.move_to((x - MARK_ARM_MM, y));
            p.line_to((x + MARK_ARM_MM, y));
            p.move_to((x, y - MARK_ARM_MM));
            p.line_to((x, y + MARK_ARM_MM));
            ShapeKind::Path {
                path: p,
                closed: false,
            }
        },
        Fill::None,
        hair(0.25),
        &name,
    );
    vec![circle, cross]
}

/// Silk Marking: registration marks (crosshair and circle) at the
/// corners and edge centres of the page, or of the selection's box.
pub fn apply_marking(app: &mut App) -> usize {
    let area = target_area(app);
    let mut shapes = Vec::new();
    for centre in mark_centers(area) {
        shapes.extend(registration_mark(app, centre));
    }
    place(app, "Silk Marking", shapes)
}

/// The height of the engraving line inside `area`, measured down from
/// its top edge, never past its middle.
pub fn engraving_line_y(area: Rect) -> f64 {
    area.y0 + ENGRAVING_HEIGHT_OFFSET_MM.min(area.height() / 2.0)
}

/// Screen Engraving Height Line: the screen frame (the page's
/// rectangle) and the engraving height line across it, at the standard
/// offset from the top inside edge. Both are plain objects the user
/// can select and move.
pub fn apply_engraving_height(app: &mut App) -> usize {
    let area = page_area(app);
    let frame = named(
        app,
        ShapeKind::Rect {
            rect: area,
            radius: 0.0,
            corners: None,
        },
        Fill::None,
        hair(0.3),
        &crate::i18n::tr("silk_screen.frame"),
    );
    let y = engraving_line_y(area);
    let line = named(
        app,
        line_kind(&[(area.x0, y), (area.x1, y)]),
        Fill::None,
        hair(0.3),
        &crate::i18n::tr("silk_screen.engraving_line"),
    );
    place(app, "Screen Engraving Height Line", vec![frame, line])
}

/// One of the menu's screen sizes becomes the current page's size,
/// through the same command path as Layout > Switch Page Orientation.
pub fn apply_screen_size(app: &mut App, size_cm: (f64, f64)) {
    let page = app.page;
    let size = Size::new(size_cm.0 * 10.0, size_cm.1 * 10.0);
    app.resize_pages_about_centre(&[page], size, "Silk Screen Size");
    app.fit_pending = true;
}

/// The registration template's lines for `area`: the frame, the centre
/// cross and the base line near the bottom, as (kind, name key) pairs
/// in drawing order.
pub fn template_lines(area: Rect) -> Vec<(ShapeKind, &'static str)> {
    let base_inset = TEMPLATE_BASE_OFFSET_MM.min(area.height() / 4.0);
    let base_y = area.y1 - base_inset;
    let (cx, cy) = (area.center().x, area.center().y);
    vec![
        (
            ShapeKind::Rect {
                rect: area,
                radius: 0.0,
                corners: None,
            },
            "silk_screen.template_frame",
        ),
        (
            line_kind(&[(cx, area.y0), (cx, area.y1)]),
            "silk_screen.template_center",
        ),
        (
            line_kind(&[(area.x0, cy), (area.x1, cy)]),
            "silk_screen.template_center",
        ),
        (
            line_kind(&[(area.x0, base_y), (area.x1, base_y)]),
            "silk_screen.template_base",
        ),
    ]
}

/// Registration / Template: the gabarito of the page (or of the
/// selection's box): outer frame, centre cross and base line, on the
/// Silk Screen layer.
pub fn apply_registration_template(app: &mut App) -> usize {
    let area = target_area(app);
    let shapes: Vec<Shape> = template_lines(area)
        .into_iter()
        .map(|(kind, key)| named(app, kind, Fill::None, hair(0.25), &crate::i18n::tr(key)))
        .collect();
    place(app, "Registration Template", shapes)
}

/// The four L-shaped corner marks of `area`, one path each, sitting
/// just outside its corners.
pub fn corner_mark_paths(area: Rect) -> Vec<BezPath> {
    let o = CORNER_OFFSET_MM;
    let a = CORNER_ARM_MM;
    let (x0, x1, y0, y1) = (area.x0, area.x1, area.y0, area.y1);
    let corners: [((f64, f64), (f64, f64), (f64, f64)); 4] = [
        // Top left, top right, bottom right, bottom left: along one
        // edge, round the corner, along the other edge.
        (
            (x0 - o, y0 - o - a),
            (x0 - o, y0 - o),
            (x0 - o - a, y0 - o),
        ),
        (
            (x1 + o + a, y0 - o),
            (x1 + o, y0 - o),
            (x1 + o, y0 - o - a),
        ),
        (
            (x1 + o, y1 + o + a),
            (x1 + o, y1 + o),
            (x1 + o + a, y1 + o),
        ),
        (
            (x0 - o - a, y1 + o),
            (x0 - o, y1 + o),
            (x0 - o, y1 + o + a),
        ),
    ];
    // Each L runs from the end of one arm to the end of the other,
    // through the corner point.
    corners
        .into_iter()
        .map(|(from, corner, to)| {
            let mut p = BezPath::new();
            p.move_to(from);
            p.line_to(corner);
            p.line_to(to);
            p
        })
        .collect()
}

/// Corner Marks: an L at each corner of the page (or of the
/// selection's box), slightly outside it.
pub fn apply_corner_marks(app: &mut App) -> usize {
    let area = target_area(app);
    let name = crate::i18n::tr("silk_screen.corner_mark");
    let shapes: Vec<Shape> = corner_mark_paths(area)
        .into_iter()
        .map(|path| {
            named(
                app,
                ShapeKind::Path {
                    path,
                    closed: false,
                },
                Fill::None,
                hair(0.25),
                &name,
            )
        })
        .collect();
    place(app, "Corner Marks", shapes)
}

/// The halftone the Silk Screen menu applies: round dots of one colour
/// at 45 degrees, the screen a silk gradient is printed through.
pub fn silk_halftone() -> tracedraw_core::live::Effect {
    tracedraw_core::live::Effect::Halftone {
        pattern: 0,
        mode: 2,
        size: 1.0,
        scale: 1.0,
        softness: 0.1,
        angle: 45.0,
        center_x: 0.5,
        center_y: 0.5,
        clip: true,
        color: Color::BLACK,
    }
}

/// Halftone / Gradient: the selection takes the silk halftone through
/// the same effect path as the Layer Effects panel.
pub fn apply_halftone(app: &mut App) {
    let effect = silk_halftone();
    app.set_layer_effect_on(crate::ui::layer_effects::Kind::Halftone, true, &effect);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_shapes(app: &App) -> Vec<Shape> {
        app.doc()
            .page(app.page)
            .ok()
            .map(|p| {
                p.layers
                    .iter()
                    .flat_map(|l| l.shapes.iter().cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn silk_layer_shapes(app: &App) -> Vec<Shape> {
        app.doc()
            .page(app.page)
            .ok()
            .and_then(|p| p.layers.last().cloned())
            .map(|l| l.shapes)
            .unwrap_or_default()
    }

    #[test]
    fn screen_size_labels_read_as_the_trade_writes_them() {
        assert_eq!(screen_size_label((30.0, 40.0)), "30 x 40 cm");
        assert_eq!(screen_size_label((80.0, 100.0)), "80 x 100 cm");
        assert_eq!(SCREEN_SIZES_CM.len(), 6);
        // The menu's rows are named the same way.
        for (w, h) in SCREEN_SIZES_CM {
            let key = format!("menu.studio.silk_screen.size_{w}x{h}");
            assert_eq!(crate::i18n::tr(&key), screen_size_label((w, h)));
        }
    }

    #[test]
    fn mark_centers_are_the_corners_and_edge_middles_inset() {
        let area = Rect::new(0.0, 0.0, 200.0, 100.0);
        let c = mark_centers(area);
        assert_eq!(c.len(), 8);
        assert_eq!(c[0], Point::new(10.0, 10.0));
        assert_eq!(c[1], Point::new(190.0, 10.0));
        assert_eq!(c[2], Point::new(190.0, 90.0));
        assert_eq!(c[3], Point::new(10.0, 90.0));
        assert_eq!(c[4], Point::new(100.0, 10.0));
        assert_eq!(c[5], Point::new(100.0, 90.0));
        assert_eq!(c[6], Point::new(10.0, 50.0));
        assert_eq!(c[7], Point::new(190.0, 50.0));
    }

    #[test]
    fn marking_puts_sixteen_shapes_on_a_silk_layer() {
        let mut app = App::headless();
        let before = page_shapes(&app).len();
        let n = apply_marking(&mut app);
        assert_eq!(n, 16);
        let shapes = silk_layer_shapes(&app);
        assert_eq!(shapes.len(), 16);
        assert_eq!(page_shapes(&app).len(), before + 16);
        let layer_name = app
            .doc()
            .page(app.page)
            .ok()
            .and_then(|p| p.layers.last().map(|l| l.name.clone()));
        assert_eq!(layer_name.as_deref(), Some("Silk Screen"));
        // Eight circles and eight crosshairs.
        let circles = shapes
            .iter()
            .filter(|s| matches!(s.kind, ShapeKind::Ellipse { .. }))
            .count();
        assert_eq!(circles, 8);
    }

    #[test]
    fn engraving_height_draws_the_frame_and_the_line_at_the_offset() {
        let mut app = App::headless();
        let size = app.page_size();
        let n = apply_engraving_height(&mut app);
        assert_eq!(n, 2);
        let shapes = silk_layer_shapes(&app);
        assert_eq!(shapes.len(), 2);
        let frame = &shapes[0];
        assert_eq!(frame.bounds(), Rect::new(0.0, 0.0, size.width, size.height));
        let line = &shapes[1];
        let b = line.bounds();
        assert_eq!(b.y0, ENGRAVING_HEIGHT_OFFSET_MM);
        assert_eq!(b.y1, ENGRAVING_HEIGHT_OFFSET_MM);
        assert_eq!(b.x0, 0.0);
        assert_eq!(b.x1, size.width);
        assert_eq!(engraving_line_y(Rect::new(0.0, 0.0, 100.0, 40.0)), 20.0);
    }

    #[test]
    fn a_screen_size_becomes_the_page_size() {
        let mut app = App::headless();
        apply_screen_size(&mut app, (50.0, 60.0));
        assert_eq!(app.page_size(), Size::new(500.0, 600.0));
    }

    #[test]
    fn the_template_has_a_frame_a_centre_cross_and_a_base_line() {
        let area = Rect::new(0.0, 0.0, 200.0, 100.0);
        let lines = template_lines(area);
        assert_eq!(lines.len(), 4);
        let mut app = App::headless();
        let size = app.page_size();
        let n = apply_registration_template(&mut app);
        assert_eq!(n, 4);
        let shapes = silk_layer_shapes(&app);
        // The base line sits TEMPLATE_BASE_OFFSET_MM above the bottom.
        let base = shapes
            .iter()
            .find(|s| s.name.as_deref() == Some("Template base line"))
            .expect("base line");
        assert_eq!(base.bounds().y0, size.height - TEMPLATE_BASE_OFFSET_MM);
        // The centre cross crosses at the page centre.
        let centre = shapes
            .iter()
            .filter(|s| s.name.as_deref() == Some("Template centre line"))
            .count();
        assert_eq!(centre, 2);
    }

    #[test]
    fn corner_marks_sit_outside_the_four_corners() {
        use tracedraw_core::geometry::Shape as _;
        let area = Rect::new(0.0, 0.0, 200.0, 100.0);
        let paths = corner_mark_paths(area);
        assert_eq!(paths.len(), 4);
        let tl = paths[0].bounding_box();
        assert_eq!(tl, Rect::new(-13.0, -13.0, -3.0, -3.0));
        let br = paths[2].bounding_box();
        assert_eq!(br, Rect::new(203.0, 103.0, 213.0, 113.0));
        let mut app = App::headless();
        assert_eq!(apply_corner_marks(&mut app), 4);
        assert_eq!(silk_layer_shapes(&app).len(), 4);
    }

    #[test]
    fn the_silk_halftone_is_round_dots_at_45_degrees() {
        match silk_halftone() {
            tracedraw_core::live::Effect::Halftone {
                pattern,
                mode,
                angle,
                ..
            } => {
                assert_eq!(pattern, 0, "round dots");
                assert_eq!(mode, 2, "one colour");
                assert_eq!(angle, 45.0);
            }
            other => panic!("not a halftone: {other:?}"),
        }
    }

    #[test]
    fn halftone_lands_on_the_selection_and_not_without_one() {
        let mut app = App::headless();
        // Nothing selected: nothing happens.
        apply_halftone(&mut app);
        assert!(page_shapes(&app)
            .iter()
            .all(|s| s.effects.is_empty()));
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(10.0, 10.0, 60.0, 40.0),
                radius: 0.0,
                corners: None,
            })
            .expect("rect");
        app.select(vec![id]);
        apply_halftone(&mut app);
        let shape = page_shapes(&app)
            .into_iter()
            .find(|s| s.id == id)
            .expect("the rect");
        assert!(
            shape
                .effects
                .iter()
                .any(|e| matches!(e, tracedraw_core::live::Effect::Halftone { .. })),
            "the selection took the halftone"
        );
    }
}
