//! A gradient along a path (the Path kind): the points its curve passes
//! through, shown as round nodes on a blue curve with the Interactive
//! Fill and Shape tools, dragged to bend it; a double click on the curve
//! adds a point there, a double click on a point takes it away while
//! two stay. They are effect nodes numbered from [`PATH_NODE_BASE`].

use crate::app::App;
use tracedraw_core::geometry::{Point, Shape as _};
use tracedraw_core::style::{Fountain, FountainKind, Spine};
use tracedraw_core::{Command, Fill, Shape, ShapeId};

/// The effect node number of the first point of a path gradient's curve
/// (past the colour points' spread handles).
pub const PATH_NODE_BASE: usize = 600_000_000;

/// The most points a curve takes.
const MAX_POINTS: usize = 64;

/// The gradient of `s` when it runs along a path.
fn path_fill(s: &Shape) -> Option<&Fountain> {
    match &s.fill {
        Fill::Fountain(f) if f.kind == FountainKind::Path => Some(f),
        _ => None,
    }
}

/// The point of the curve effect node `index` stands for.
pub fn spine_node_of(index: usize) -> Option<usize> {
    index
        .checked_sub(PATH_NODE_BASE)
        .filter(|i| *i < MAX_POINTS)
}

/// The points of the curve of `s` on the page (box-relative in the fill).
fn places(s: &Shape) -> Option<(Vec<Point>, tracedraw_core::geometry::Rect)> {
    let f = path_fill(s)?;
    let outline = s.page_path();
    let b = outline.bounding_box();
    Some((f.spine_places(&outline), b))
}

/// The curve's points of `s` on the page with their node numbers; none
/// for another fill.
pub fn spine_nodes(s: &Shape) -> Vec<(usize, Point)> {
    let Some((pts, b)) = places(s) else {
        return Vec::new();
    };
    pts.into_iter()
        .take(MAX_POINTS)
        .enumerate()
        .map(|(i, r)| (PATH_NODE_BASE + i, Fountain::rel_to_page(b, r)))
        .collect()
}

/// The curve of `s` on the page, flattened, for drawing it.
pub fn spine_curve(s: &Shape) -> Vec<Point> {
    let Some((pts, b)) = places(s) else {
        return Vec::new();
    };
    Spine::new(&pts, b).points().to_vec()
}

impl App {
    /// A selected object has a gradient along a path.
    pub fn has_path_fill(&self) -> bool {
        self.selection
            .iter()
            .any(|id| self.doc().find_shape(*id).and_then(path_fill).is_some())
    }

    /// Point `i` of the curve of object `id` goes to the page point `to`,
    /// as a command.
    pub fn move_spine_point(&self, id: ShapeId, i: usize, to: Point) -> Option<Command> {
        let s = self.doc().find_shape(id)?;
        let mut f = path_fill(s)?.clone();
        let (pts, b) = places(s)?;
        f.spine = pts;
        *f.spine.get_mut(i)? = Fountain::page_to_rel(b, to);
        Some(Command::SetFill {
            shapes: vec![id],
            fill: Fill::Fountain(f),
        })
    }

    /// A double click at the page point `p` with a path gradient
    /// selected: on one of the curve's points (within `tol`) that point
    /// goes, while two stay; on the curve a point is added there. False
    /// when neither is under it.
    pub fn double_click_spine(&mut self, p: Point, tol: f64) -> bool {
        for s in self.selected_shapes() {
            let Some((pts, b)) = places(&s) else {
                continue;
            };
            let Some(mut f) = path_fill(&s).cloned() else {
                continue;
            };
            let page: Vec<Point> = pts.iter().map(|r| Fountain::rel_to_page(b, *r)).collect();
            if let Some(i) = page.iter().position(|q| (*q - p).hypot() <= tol) {
                if page.len() <= 2 {
                    return true;
                }
                f.spine = pts;
                f.spine.remove(i);
                self.run(Command::SetFill {
                    shapes: vec![s.id],
                    fill: Fill::Fountain(f),
                });
                return true;
            }
            if page.len() >= MAX_POINTS {
                continue;
            }
            // Where on the curve, and so between which two points.
            let spine = Spine::new(&pts, b);
            let curve = spine.points();
            let near = curve.windows(2).any(|w| {
                crate::effect_line::near_segment(w[0], w[1], p, tol)
            });
            if !near {
                continue;
            }
            // Each span between two points is drawn as an even number of
            // pieces, so the span is the share of the pieces up to `p`.
            let at = {
                let mut best = (f64::INFINITY, 0usize);
                for (k, w) in curve.windows(2).enumerate() {
                    let d = (w[0] - p).hypot().min((w[1] - p).hypot());
                    if d < best.0 {
                        best = (d, k);
                    }
                }
                let per = (curve.len().saturating_sub(1)) / (pts.len() - 1).max(1);
                (best.1 / per.max(1)).min(pts.len() - 2) + 1
            };
            f.spine = pts;
            f.spine.insert(at, Fountain::page_to_rel(b, p));
            self.run(Command::SetFill {
                shapes: vec![s.id],
                fill: Fill::Fountain(f),
            });
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::Color;

    fn app_with_path_fill() -> (App, ShapeId) {
        let mut app = App::headless();
        let id = app
            .new_shape(tracedraw_core::ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 100.0, 40.0),
                radius: 0.0,
                corners: None,
            })
            .expect("shape");
        app.engine
            .run(&Command::SetFill {
                shapes: vec![id],
                fill: Fill::Fountain(Fountain::two(
                    FountainKind::Path,
                    Color::BLACK,
                    Color::WHITE,
                    0.0,
                )),
            })
            .expect("fill");
        app.select(vec![id]);
        (app, id)
    }

    #[test]
    fn a_path_fill_shows_its_curve_and_its_points_move() {
        let (mut app, id) = app_with_path_fill();
        let s = app.doc().find_shape(id).unwrap().clone();
        let nodes = spine_nodes(&s);
        assert!(nodes.len() >= 2, "{nodes:?}");
        assert!(spine_curve(&s).len() > nodes.len());
        assert!(crate::interaction2::effect_nodes(&s)
            .iter()
            .any(|(k, _)| spine_node_of(*k) == Some(0)));
        let to = s.page_path().bounding_box().center() + tracedraw_core::geometry::Vec2::new(-20.0, 7.0);
        let cmd = app.move_spine_point(id, 1, to).unwrap();
        app.run(cmd);
        let s = app.doc().find_shape(id).unwrap().clone();
        let moved = spine_nodes(&s)[1].1;
        assert!((moved - to).hypot() < 1e-6, "{moved:?}");
    }

    #[test]
    fn a_double_click_adds_a_point_on_the_curve_and_takes_one_away() {
        let (mut app, id) = app_with_path_fill();
        let s = app.doc().find_shape(id).unwrap().clone();
        let n = spine_nodes(&s).len();
        // A rectangle's curve runs from the middle of one side to the other.
        let b = s.page_path().bounding_box();
        let ends = (spine_nodes(&s)[0].1, spine_nodes(&s)[n - 1].1);
        assert!((ends.0 - Point::new(b.x0, b.center().y)).hypot() < 1e-6, "{ends:?}");
        assert!((ends.1 - Point::new(b.x1, b.center().y)).hypot() < 1e-6, "{ends:?}");
        let curve = spine_curve(&s);
        // Between two of the points (the curve has 24 pieces a span).
        let on = curve[24 + 10];
        assert!(app.double_click_spine(on, 0.5));
        let s = app.doc().find_shape(id).unwrap().clone();
        assert_eq!(spine_nodes(&s).len(), n + 1);
        let first = spine_nodes(&s)[0].1;
        assert!(app.double_click_spine(first, 0.5));
        let s = app.doc().find_shape(id).unwrap().clone();
        assert_eq!(spine_nodes(&s).len(), n);
    }
}
