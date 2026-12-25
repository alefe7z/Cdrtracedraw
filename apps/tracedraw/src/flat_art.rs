//! Art of flat colours taken apart: what each colour covers, as curves,
//! with what lies over it cut away. Used where colours must be worked on
//! as areas: vector trapping and the screens of a print on cloth.

use tracedraw_core::geometry::Affine;
use tracedraw_core::shaping::{self, FillRule, Op};
use tracedraw_core::{BezPath, Color, Fill, Shape, ShapeKind};

/// An area of one colour.
#[derive(Debug, Clone)]
pub struct Area {
    pub path: BezPath,
    pub color: Color,
}

fn bounds_touch(a: &BezPath, b: &BezPath, room: f64) -> bool {
    use tracedraw_core::geometry::Shape as _;
    let (a, b) = (a.bounding_box().inflate(room, room), b.bounding_box());
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// The colour areas of `s`, the lowest first. `false`: something in it is
/// not a flat colour (a picture, a gradient, transparency, an effect).
fn collect(s: &Shape, to_page: Affine, out: &mut Vec<Area>) -> bool {
    if !s.visible {
        return true;
    }
    if s.opacity < 0.999
        || s.shadow.is_some()
        || s.opacity_mask.is_some()
        || s.raster_fx.is_some()
        || !s.effects.is_empty()
        || !s.extra_fills.is_empty()
        || !s.extra_strokes.is_empty()
    {
        return false;
    }
    let t = to_page * s.transform;
    match &s.kind {
        ShapeKind::Group { children } => return children.iter().all(|c| collect(c, t, out)),
        ShapeKind::Rect { .. } | ShapeKind::Ellipse { .. } | ShapeKind::Polygon { .. } | ShapeKind::Path { .. } => {}
        ShapeKind::Text { spans, .. } => {
            if spans.iter().any(|s| s.fill.is_some() || s.background.is_some() || s.outline.is_some()) {
                return false;
            }
        }
        _ => return false,
    }
    let path = t * s.local_path();
    if path.elements().is_empty() || !path.is_finite() {
        return true;
    }
    let mut fill = None;
    match &s.fill {
        Fill::None => {}
        Fill::Solid(c) => {
            let rule = if matches!(s.kind, ShapeKind::Text { .. }) { FillRule::NonZero } else { s.fill_rule };
            fill = Some(Area { path: shaping::overlay_with(&path, &BezPath::new(), Op::Weld, rule), color: *c });
        }
        _ => return false,
    }
    let mut line = None;
    if let Some(k) = s.stroke.as_ref().filter(|k| k.width > 0.0) {
        if k.fill.is_some() || k.painterly.is_some() {
            return false;
        }
        let mut k = k.clone();
        if k.scale_with_object {
            k.width *= t.determinant().abs().sqrt();
        }
        line = Some((k.behind_fill, Area { path: shaping::stroke_area(&path, &k), color: k.color }));
    }
    match (fill, line) {
        (Some(f), Some((true, l))) => out.extend([l, f]),
        (f, l) => out.extend(f.into_iter().chain(l.map(|l| l.1))),
    }
    true
}

/// The areas of `shapes` (in page coordinates, the lowest first), as they
/// are; `None` when something is not of flat colours.
pub fn areas(shapes: &[Shape]) -> Option<Vec<Area>> {
    let mut out = Vec::new();
    shapes.iter().all(|s| collect(s, Affine::IDENTITY, &mut out)).then_some(out)
}

/// The areas of those of `shapes` that are of flat colours.
pub fn areas_of_flat(shapes: &[Shape]) -> Vec<Area> {
    fn walk(s: &Shape, t: Affine, out: &mut Vec<Area>) {
        let mut own = Vec::new();
        if collect(s, t, &mut own) {
            out.extend(own);
        } else if let ShapeKind::Group { children } = &s.kind {
            children.iter().for_each(|c| walk(c, t * s.transform, out));
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|s| walk(s, Affine::IDENTITY, &mut out));
    out
}

/// What of each colour shows: areas of one colour joined, what lies over
/// them cut away. In the order the colours first come.
pub fn by_color(areas: &[Area]) -> Vec<Area> {
    let paths: Vec<BezPath> = areas.iter().map(|a| a.path.clone()).collect();
    let seen = shaping::visible_parts(&paths);
    let mut colors: Vec<(Color, Vec<(BezPath, FillRule)>)> = Vec::new();
    for (a, path) in areas.iter().zip(seen) {
        if path.elements().is_empty() {
            continue;
        }
        match colors.iter_mut().find(|c| c.0 == a.color) {
            Some(c) => c.1.push((path, FillRule::EvenOdd)),
            None => colors.push((a.color, vec![(path, FillRule::EvenOdd)])),
        }
    }
    colors
        .into_iter()
        .map(|(color, parts)| Area { path: shaping::weld_all(&parts), color })
        .collect()
}

/// `path` grown by `by` (mm) where it meets `under`, and only there: the
/// strip of `under` it takes.
pub fn strip(path: &BezPath, under: &BezPath, by: f64) -> BezPath {
    if by <= 0.0 || !bounds_touch(path, under, by) {
        return BezPath::new();
    }
    let grown = shaping::offset_with(path, by, shaping::Join::Miter);
    let over = shaping::overlay(&grown, under, Op::Intersect);
    shaping::overlay(&over, path, Op::Trim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::ShapeId;

    #[test]
    fn colours_come_apart_as_they_show() {
        let shape = |id: u64, x: f64, c: Color| {
            let mut s = Shape::new(
                ShapeId(id),
                ShapeKind::Rect { rect: Rect::new(x, 0.0, x + 10.0, 10.0), radius: 0.0, corners: None },
            );
            s.fill = Fill::Solid(c);
            s.stroke = None;
            s
        };
        let (red, blue) = (Color::rgb8(255, 0, 0), Color::rgb8(0, 0, 255));
        let shapes = [shape(1, 0.0, red), shape(2, 5.0, blue), shape(3, 30.0, red)];
        let got = by_color(&areas(&shapes).expect("flat"));
        let area = |p: &BezPath| shaping::filled_area(p, FillRule::EvenOdd);
        assert_eq!(got.len(), 2);
        assert!((area(&got[0].path) - 150.0).abs() < 1e-3 && got[0].color == red);
        assert!((area(&got[1].path) - 100.0).abs() < 1e-3);
        let s = strip(&got[0].path, &got[1].path, 0.5);
        assert!((area(&s) - 5.0).abs() < 1e-3, "{}", area(&s));
        let mut faint = shape(4, 0.0, red);
        faint.opacity = 0.5;
        assert!(areas(&[faint]).is_none());
    }
}
