//! The Perspective Box tool: a box of six faces whose edges run to three
//! vanishing points. A drag draws its front face, Shift pulls its depth.
//! The box is a plain group of six curves: the tool knows it again by its
//! shape, so its corners and vanishing points stay movable, and any other
//! tool can work on the faces.

use crate::app::App;
use crate::i18n::tr;
use crate::perspective_draw::{cross, hp, point_of, toward_unit, H};
use crate::tools::Tool;
use crate::ui::tips::{keyed, RichTip};
use egui::{Color32, Painter, Stroke as EStroke, Ui};
use tracedraw_core::geometry::{Affine, BezPath, PathEl, Point, Vec2};
use tracedraw_core::{Color, Command, Fill, Shape, ShapeId, ShapeKind};

/// A corner's number holds its place along each axis: 1 across, 2 up,
/// 4 away.
const AXES: [usize; 3] = [1, 2, 4];

/// A box on the page: its corners, and where the edges of each axis run
/// to (homogeneous: a direction when they are parallel).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageBox {
    pub at: [Point; 8],
    pub vanish: [H; 3],
}

fn meet(a: Point, va: H, b: Point, vb: H) -> Option<Point> {
    point_of(cross(cross(hp(a), va), cross(hp(b), vb))).filter(|p| p.x.abs() < 1e7 && p.y.abs() < 1e7)
}

/// The point of the line from `a` to the vanishing point `v` nearest `p`.
fn along(a: Point, v: H, p: Point) -> Option<Point> {
    let d = toward_unit(a, v)?;
    Some(a + d * (p - a).dot(d))
}

/// The four corners of the face where `axis` is `far`, in a ring.
fn face(axis: usize, far: bool) -> [usize; 4] {
    let (u, v) = (AXES[(axis + 1) % 3], AXES[(axis + 2) % 3]);
    let o = if far { AXES[axis] } else { 0 };
    [o, o | u, o | u | v, o | v]
}

impl PageBox {
    /// The box with corner `base` and its three neighbours in place.
    fn complete(vanish: [H; 3], base: usize, corner: Point, next: [Point; 3]) -> Option<PageBox> {
        let mut at = [corner; 8];
        for k in 0..3 {
            at[base ^ AXES[k]] = next[k];
        }
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            at[base ^ AXES[a] ^ AXES[b]] = meet(next[a], vanish[b], next[b], vanish[a])?;
        }
        at[base ^ 7] = meet(at[base ^ 3], vanish[2], at[base ^ 5], vanish[1])?;
        Some(PageBox { at, vanish })
    }

    /// A box whose front face has `a` and `b` as opposite corners, with
    /// `depth` the place of the far end of the edge behind `b`; about
    /// half as deep as it is wide or high without it.
    fn drawn(vanish: [H; 3], a: Point, b: Point, depth: Option<Point>) -> Option<PageBox> {
        let x = meet(a, vanish[0], b, vanish[1])?;
        let y = meet(a, vanish[1], b, vanish[0])?;
        let far = match depth {
            Some(p) => along(b, vanish[2], p)?,
            None => {
                let long = (x - a).hypot().min((y - a).hypot()) * 0.6;
                let room = point_of(vanish[2]).map_or(f64::INFINITY, |v| (v - b).hypot() * 0.6);
                b + toward_unit(b, vanish[2])? * long.min(room)
            }
        };
        // From the corner drawn last back to the numbering from `a`.
        let mut out = PageBox::complete(vanish, 3, b, [y, x, far])?;
        out.at[0] = a;
        Some(out).filter(PageBox::whole)
    }

    /// Whether it has six faces of some size.
    fn whole(&self) -> bool {
        (0..6).all(|f| {
            let c = face(f / 2, f % 2 == 1).map(|i| self.at[i]);
            let area = (c[2] - c[0]).cross(c[3] - c[1]).abs() / 2.0;
            area > 1e-6 && area.is_finite()
        })
    }

    /// Corner `i` taken to `p`: in the plane of the front and back faces,
    /// or, with `depth`, away from it.
    pub fn move_corner(&self, i: usize, p: Point, depth: bool) -> Option<PageBox> {
        let v = self.vanish;
        let out = if depth {
            let base = i ^ 4;
            let to = along(self.at[base], v[2], p)?;
            PageBox::complete(v, base, self.at[base], [self.at[base ^ 1], self.at[base ^ 2], to])?
        } else {
            let base = i ^ 3;
            let q = self.at[base];
            // The neighbour across lies under the moved corner.
            let x = meet(q, v[0], p, v[1])?;
            let y = meet(q, v[1], p, v[0])?;
            PageBox::complete(v, base, q, [x, y, self.at[base ^ 4]])?
        };
        Some(out).filter(PageBox::whole)
    }

    /// The box with the edges of `axis` running to `to`; its nearest
    /// corner and the length of the edges there stay.
    pub fn aim(&self, axis: usize, to: H) -> Option<PageBox> {
        let base = self.nearest();
        let o = self.at[base];
        let mut next = [0, 1, 2].map(|k| self.at[base ^ AXES[k]]);
        let edge = next[axis] - o;
        let was = toward_unit(o, self.vanish[axis])?;
        let ahead = if edge.dot(was) < 0.0 { -1.0 } else { 1.0 };
        let mut long = edge.hypot();
        if let Some(q) = point_of(to) {
            // Never past the vanishing point.
            if ahead > 0.0 {
                long = long.min((q - o).hypot() * 0.95);
            }
        }
        next[axis] = o + toward_unit(o, to)? * (ahead * long);
        let mut vanish = self.vanish;
        vanish[axis] = to;
        PageBox::complete(vanish, base, o, next).filter(PageBox::whole)
    }

    /// Where the eye is, in the box's own measure (0 to 1 along each
    /// axis inside it): the point no line of sight shows. The last number
    /// is 0 when it is endlessly far, the others then the way to it.
    fn eye(&self) -> [f64; 4] {
        let o = hp(self.at[0]);
        // Each vanishing point times what makes the corner after it.
        let col = |k: usize| {
            let v = self.vanish[k];
            let c = self.at[AXES[k]];
            let d = c - self.at[0];
            match point_of(v) {
                Some(q) => {
                    let whole = q - c;
                    let t = d.dot(whole) / whole.hypot2().max(1e-12);
                    [q.x * t, q.y * t, t]
                }
                None => [d.x, d.y, 0.0],
            }
        };
        let m = [col(0), col(1), col(2), o];
        let det = |a: H, b: H, c: H| {
            let x = cross(b, c);
            a[0] * x[0] + a[1] * x[1] + a[2] * x[2]
        };
        let n = [det(m[1], m[2], m[3]), -det(m[0], m[2], m[3]), det(m[0], m[1], m[3]), -det(m[0], m[1], m[2])];
        let most = n[..3].iter().fold(0.0f64, |a, b| a.max(b.abs()));
        if n[3].abs() > 1e-9 * most {
            [n[0] / n[3], n[1] / n[3], n[2] / n[3], 1.0]
        } else {
            // In front of the box: against the way "away" goes.
            let s = if n[2] > 0.0 { -1.0 } else { 1.0 };
            [n[0] * s, n[1] * s, n[2] * s, 0.0]
        }
    }

    /// Whether each face (axis by axis, near then far) turns to the eye.
    fn seen(&self) -> [bool; 6] {
        let e = self.eye();
        std::array::from_fn(|f| {
            let v = e[f / 2];
            if f % 2 == 0 { v < -1e-9 } else { v > e[3] + 1e-9 }
        })
    }

    /// The corner where the most seen faces meet.
    fn nearest(&self) -> usize {
        let seen = self.seen();
        (0..8)
            .max_by_key(|i| (0..3).filter(|k| seen[2 * k + usize::from(i & AXES[*k] > 0)]).count() * 8 + 7 - i)
            .unwrap_or(0)
    }

    fn path(&self, f: usize) -> BezPath {
        let mut p = BezPath::new();
        for (k, i) in face(f / 2, f % 2 == 1).into_iter().enumerate() {
            if k == 0 { p.move_to(self.at[i]) } else { p.line_to(self.at[i]) }
        }
        p.close_path();
        p
    }

    /// The box four-cornered curves make, each with the face it is. None
    /// when they are no box.
    pub fn read(paths: &[BezPath]) -> Option<(PageBox, [usize; 6])> {
        if paths.len() != 6 {
            return None;
        }
        let mut rings: Vec<Vec<Point>> = Vec::new();
        for p in paths {
            let mut pts: Vec<Point> = Vec::new();
            for (i, e) in p.elements().iter().enumerate() {
                match *e {
                    PathEl::MoveTo(q) if i == 0 => pts.push(q),
                    PathEl::LineTo(q) => pts.push(q),
                    PathEl::ClosePath => {}
                    _ => return None,
                }
            }
            if pts.len() == 5 && (pts[4] - pts[0]).hypot() < 1e-6 {
                pts.pop();
            }
            if pts.len() != 4 {
                return None;
            }
            rings.push(pts);
        }
        let size = rings.iter().flatten().map(|p| (*p - rings[0][0]).hypot()).fold(0.0, f64::max);
        let near = (size * 1e-4).max(1e-6);
        let mut all: Vec<Point> = Vec::new();
        let ids: Vec<Vec<usize>> = rings
            .iter()
            .map(|r| {
                r.iter()
                    .map(|p| match all.iter().position(|q| (*q - *p).hypot() < near) {
                        Some(i) => i,
                        None => {
                            all.push(*p);
                            all.len() - 1
                        }
                    })
                    .collect()
            })
            .collect();
        if all.len() != 8 || (0..8).any(|i| ids.iter().filter(|f| f.contains(&i)).count() != 3) {
            return None;
        }
        // The edges at the first corner are the axes.
        let mut next: Vec<usize> = Vec::new();
        for f in &ids {
            if let Some(k) = f.iter().position(|i| *i == 0) {
                for n in [f[(k + 1) % 4], f[(k + 3) % 4]] {
                    if !next.contains(&n) {
                        next.push(n);
                    }
                }
            }
        }
        if next.len() != 3 {
            return None;
        }
        // The steepest is up.
        let steep = |i: usize| {
            let d = all[i] - all[0];
            d.y.abs() / d.hypot().max(1e-12)
        };
        next.sort_by(|a, b| steep(*b).total_cmp(&steep(*a)));
        let mut axes = [next[1], next[0], next[2]];
        let build = |axes: [usize; 3]| -> Option<[usize; 8]> {
            let mut no = [0; 8];
            for k in 0..3 {
                no[AXES[k]] = axes[k];
            }
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                let f = ids.iter().find(|f| [0, axes[a], axes[b]].iter().all(|i| f.contains(i)))?;
                no[AXES[a] | AXES[b]] = *f.iter().find(|i| ![0, axes[a], axes[b]].contains(i))?;
            }
            no[7] = (0..8).find(|i| !no[..7].contains(i))?;
            Some(no)
        };
        let vanish = |no: &[usize; 8]| {
            [0, 1, 2].map(|k| {
                let (u, v) = (AXES[(k + 1) % 3], AXES[(k + 2) % 3]);
                // The two edges farthest from parallel tell best.
                let line = |o: usize| (all[no[o]], all[no[o | AXES[k]]]);
                let ways = [0, u, v, u | v].map(line);
                let mut best = (0.0, None);
                for a in 0..4 {
                    for b in a + 1..4 {
                        let (p, q) = (ways[a], ways[b]);
                        let c = cross(cross(hp(p.0), hp(p.1)), cross(hp(q.0), hp(q.1)));
                        let bend = ((p.1 - p.0).cross(q.1 - q.0) / ((p.1 - p.0).hypot() * (q.1 - q.0).hypot())).abs();
                        if bend > best.0 {
                            best = (bend, Some(c));
                        }
                    }
                }
                let d = ways[0].1 - ways[0].0;
                let flat = [d.x / d.hypot(), d.y / d.hypot(), 0.0];
                match best {
                    (b, Some(c)) if b > 1e-6 => point_of(c).map_or(flat, hp),
                    _ => flat,
                }
            })
        };
        let mut no = build(axes)?;
        let mut v = vanish(&no);
        // Across runs to the left of away.
        let side = |v: H| toward_unit(all[0], v).map_or(0.0, |d| if v[2] == 0.0 { -d.x.abs() } else { d.x });
        if side(v[0]) > side(v[2]) {
            axes.swap(0, 2);
            no = build(axes)?;
            v = vanish(&no);
        }
        let mut out = PageBox { at: no.map(|i| all[i]), vanish: v };
        let faces = |b: &PageBox| -> Option<[usize; 6]> {
            let mut which = [0; 6];
            for (f, r) in rings.iter().enumerate() {
                which[f] = (0..6).find(|k| {
                    face(k / 2, k % 2 == 1).iter().all(|i| r.iter().any(|p| (*p - b.at[*i]).hypot() < near))
                })?;
            }
            Some(which)
        };
        let mut which = faces(&out)?;
        // With all edges parallel, near and far look the same: the face
        // on top of the others is a near one.
        if out.vanish.iter().all(|v| v[2] == 0.0) && !out.seen()[which[5]] {
            out.at = std::array::from_fn(|i| out.at[i ^ 4]);
            which = faces(&out)?;
        }
        out.whole().then_some((out, which))
    }
}

/// How light each face is: left, right, below, above, front, back.
const LIGHT: [f64; 6] = [0.78, 0.86, 0.6, 1.18, 1.0, 0.7];

fn shaded(c: Color, k: f64) -> Color {
    let v = c.to_rgb8().map(|v| {
        let v = f64::from(v);
        (if k <= 1.0 { v * k } else { v + (255.0 - v) * (k - 1.0) * 2.0 }).round().clamp(0.0, 255.0) as u8
    });
    Color::rgb8(v[0], v[1], v[2])
}

/// A drag under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pull {
    /// A new box: its first corner, the other one, and where its depth is
    /// being pulled to.
    Draw(Point, Point, Option<Point>),
    Corner(usize, Point, bool),
    Vanish(usize, Point),
}

/// The tool's state.
#[derive(Debug, Clone, Default)]
pub struct BoxTool {
    /// Where the edges of new boxes run to; none until the first is drawn
    /// or while Draw in Perspective gives them.
    pub vanish: Option<[H; 3]>,
    pub pull: Option<Pull>,
}

impl App {
    /// The selected boxes with their groups, the first one leading.
    pub fn perspective_boxes(&self) -> Vec<(ShapeId, PageBox)> {
        self.selected_rc().iter().filter_map(|s| Some((s.id, read_box(s)?.0))).collect()
    }

    /// Where the edges of the next box run to.
    pub fn box_vanishing(&self) -> [H; 3] {
        if let Some(s) = self.perspective.as_ref().filter(|s| s.placing.is_none()) {
            return s.vanishing();
        }
        self.box_tool.vanish.unwrap_or_else(|| {
            let r = self.page_rect();
            let y = r.y0 + r.height() * 0.6;
            [
                [r.x0 - r.width() * 0.5, y, 1.0],
                [0.0, 1.0, 0.0],
                [r.x1 + r.width() * 0.5, y, 1.0],
            ]
        })
    }

    /// The boxes as the drag under way leaves them.
    fn pulled_boxes(&self) -> Vec<(Option<ShapeId>, PageBox)> {
        let Some(pull) = self.box_tool.pull else { return Vec::new() };
        let boxes = self.perspective_boxes();
        match pull {
            Pull::Draw(a, b, depth) => {
                PageBox::drawn(self.box_vanishing(), a, b, depth).map(|b| (None, b)).into_iter().collect()
            }
            Pull::Corner(i, p, depth) => boxes
                .first()
                .and_then(|(id, b)| Some((Some(*id), b.move_corner(i, p, depth)?)))
                .into_iter()
                .collect(),
            Pull::Vanish(k, p) => aimed(&boxes, k, hp(p)),
        }
    }

    pub fn perspective_box_input(&mut self, response: &egui::Response, p: Point, mods: egui::Modifiers) {
        use egui::PointerButton::Primary;
        if response.ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.box_tool.pull = None;
            return;
        }
        if response.drag_started_by(Primary) {
            let from = response.ctx.input(|i| i.pointer.press_origin()).map_or(p, |o| self.view.to_page(o));
            let reach = 9.0 / f64::from(self.view.zoom());
            let near = |q: Point| (q - from).hypot() <= reach;
            let held = self.perspective_boxes().first().and_then(|(_, b)| {
                let v = (0..3).find(|k| point_of(b.vanish[*k]).is_some_and(near)).map(|k| Pull::Vanish(k, p));
                v.or_else(|| {
                    // The seen corners before the hidden one.
                    let hidden = b.nearest() ^ 7;
                    (0..8)
                        .filter(|i| near(b.at[*i]))
                        .min_by_key(|i| *i == hidden)
                        .map(|i| Pull::Corner(i, p, mods.shift))
                })
            });
            let from = self.snap_point(from);
            self.box_tool.pull = Some(held.unwrap_or(Pull::Draw(from, from, None)));
        }
        if response.dragged_by(Primary) {
            let to = self.snap_point(p);
            match &mut self.box_tool.pull {
                Some(Pull::Draw(_, b, depth)) => {
                    // Shift: the face stays and the depth follows.
                    if mods.shift {
                        *depth = Some(p);
                    } else if depth.is_none() {
                        *b = to;
                    }
                }
                Some(Pull::Corner(_, q, depth)) => (*q, *depth) = (to, mods.shift),
                Some(Pull::Vanish(_, q)) => *q = to,
                None => {}
            }
        }
        if response.drag_stopped() {
            let done = self.pulled_boxes();
            if let Some(Pull::Draw(..)) = self.box_tool.pull {
                if let Some((_, b)) = done.first() {
                    self.box_tool.vanish = Some(b.vanish);
                    self.add_perspective_box(b);
                }
            } else {
                self.put_perspective_boxes(&done);
            }
            self.box_tool.pull = None;
        }
    }

    /// Add `b` as a new object, its faces shaded from the default fill.
    pub fn add_perspective_box(&mut self, b: &PageBox) -> Option<ShapeId> {
        let ids: Vec<ShapeId> = (0..6).map(|_| self.engine.new_shape_id()).collect();
        let mut plain = Shape::new(ids[0], ShapeKind::Path { path: b.path(0), closed: true });
        self.apply_defaults(&mut plain);
        let base = match &plain.fill {
            Fill::Solid(c) => *c,
            _ => Color::rgb8(120, 170, 220),
        };
        let mut children: Vec<Shape> = order(b)
            .into_iter()
            .zip(ids)
            .map(|(f, id)| {
                let mut s = plain.clone();
                s.id = id;
                s.kind = ShapeKind::Path { path: b.path(f), closed: true };
                s.fill = Fill::Solid(shaded(base, LIGHT[f]));
                s
            })
            .collect();
        children.iter_mut().for_each(|s| {
            if let Some(k) = &mut s.stroke {
                k.join = tracedraw_core::LineJoin::Round;
            }
        });
        let layer = self.active_layer()?;
        let id = self.engine.new_shape_id();
        let mut group = Shape::new(id, ShapeKind::Group { children });
        group.name = Some(tr("tool.perspective_box"));
        self.engine.run_batch("Perspective Box", &[Command::AddShape { layer, shape: group }]).ok()?;
        self.select(vec![id]);
        Some(id)
    }

    /// Give boxes already drawn new corners: each face keeps its look.
    fn put_perspective_boxes(&mut self, boxes: &[(Option<ShapeId>, PageBox)]) {
        let mut replacements = Vec::new();
        for (id, b) in boxes {
            let Some(id) = *id else { continue };
            let doc = self.doc();
            let (Some(s), Some(above)) = (doc.find_shape(id), doc.parent_transform(id)) else { continue };
            let mut page = s.clone();
            page.transform = above * s.transform;
            let (Some((_, which)), ShapeKind::Group { children }) = (read_box(&page), &s.kind) else { continue };
            let back = page.transform.inverse();
            if !back.is_finite() {
                continue;
            }
            // Read afresh, near and far may have changed places: a face
            // goes where most of its corners were.
            let mut faces: Vec<(usize, Shape)> = Vec::new();
            for (child, f) in children.iter().zip(which) {
                let mut c = child.clone();
                c.transform = Affine::IDENTITY;
                c.kind = ShapeKind::Path { path: back * b.path(f), closed: true };
                faces.push((f, c));
            }
            let order = order(b);
            faces.sort_by_key(|f| order.iter().position(|o| *o == f.0));
            let mut new = s.clone();
            new.kind = ShapeKind::Group { children: faces.into_iter().map(|f| f.1).collect() };
            replacements.push((id, new));
        }
        if replacements.is_empty() {
            return;
        }
        if let Some((_, b)) = boxes.first() {
            self.box_tool.vanish = Some(b.vanish);
        }
        if let Err(e) = self.engine.run_batch("Perspective Box", &[Command::ReplaceShapes { replacements }]) {
            self.status = e.to_string();
        }
    }

    /// Make the edges of `axis` parallel, or run to a point again: in the
    /// selected boxes, or in those drawn next.
    pub fn set_box_parallel(&mut self, axis: usize, parallel: bool) {
        let page = self.page_rect();
        let turn = |v: H, from: Point| -> H {
            let d = toward_unit(from, v).unwrap_or(Vec2::new(1.0, 0.0));
            if parallel {
                [d.x, d.y, 0.0]
            } else {
                hp(from + d * page.width().max(page.height()) * 1.5)
            }
        };
        let boxes = self.perspective_boxes();
        let Some((_, first)) = boxes.first() else {
            let mut v = self.box_vanishing();
            v[axis] = turn(v[axis], page.center());
            self.box_tool.vanish = Some(v);
            return;
        };
        let near = first.nearest();
        let (o, n) = (first.at[near], first.at[near ^ AXES[axis]]);
        let edge = if parallel { first.vanish[axis] } else { [n.x - o.x, n.y - o.y, 0.0] };
        let done = aimed(&boxes, axis, turn(edge, o));
        self.put_perspective_boxes(&done);
    }
}

/// The boxes that share the first one's vanishing point of `axis`, with
/// it at `to`.
fn aimed(boxes: &[(ShapeId, PageBox)], axis: usize, to: H) -> Vec<(Option<ShapeId>, PageBox)> {
    let Some((_, first)) = boxes.first() else { return Vec::new() };
    let was = first.vanish[axis];
    let shared = |v: H| match (point_of(v), point_of(was)) {
        (Some(a), Some(b)) => (a - b).hypot() < 0.05,
        (None, None) => (v[0] * was[1] - v[1] * was[0]).abs() < 1e-4,
        _ => false,
    };
    boxes
        .iter()
        .enumerate()
        .filter(|(i, b)| *i == 0 || shared(b.1.vanish[axis]))
        .filter_map(|(_, (id, b))| Some((Some(*id), b.aim(axis, to)?)))
        .collect()
}

/// The faces from the farthest to the nearest.
fn order(b: &PageBox) -> [usize; 6] {
    let seen = b.seen();
    let mut f = [5, 0, 1, 2, 3, 4];
    f.sort_by_key(|f| seen[*f]);
    f
}

fn read_box(s: &Shape) -> Option<(PageBox, [usize; 6])> {
    let ShapeKind::Group { children } = &s.kind else { return None };
    if children.len() != 6 {
        return None;
    }
    let paths: Option<Vec<BezPath>> = children
        .iter()
        .map(|c| match &c.kind {
            ShapeKind::Path { path, closed: true } => Some(s.transform * c.transform * path),
            _ => None,
        })
        .collect();
    PageBox::read(&paths?)
}

/// Handles of the selected box, and the box being pulled.
pub fn draw(app: &App, painter: &Painter) {
    if app.tool != Tool::PerspectiveBox {
        return;
    }
    let blue = Color32::from_rgb(0x1F, 0x8F, 0xE0);
    let at = |p: Point| app.view.to_screen(p);
    let edges = |b: &PageBox, color: Color32| {
        for i in 0..8 {
            for a in AXES.iter().filter(|a| i & **a == 0) {
                painter.line_segment([at(b.at[i]), at(b.at[i | a])], EStroke::new(1.0, color));
            }
        }
    };
    let pulled = app.pulled_boxes();
    let boxes = app.perspective_boxes();
    for (_, b) in &pulled {
        edges(b, blue);
    }
    let lead = match (app.box_tool.pull, pulled.first(), boxes.first()) {
        (Some(_), Some((_, b)), _) => b,
        (None, _, Some((_, b))) => b,
        _ => return,
    };
    if pulled.is_empty() {
        edges(lead, blue.gamma_multiply(0.45));
    }
    // From each seen corner on to the vanishing points.
    let near = lead.nearest();
    for (k, axis) in AXES.iter().enumerate() {
        let Some(v) = point_of(lead.vanish[k]) else { continue };
        for (u, w) in [(0, 0), (AXES[(k + 1) % 3], 0), (0, AXES[(k + 2) % 3])] {
            let i = near ^ u ^ w;
            let (p, q) = (lead.at[i], lead.at[i ^ axis]);
            let last = if (v - p).hypot() < (v - q).hypot() { p } else { q };
            painter.add(egui::Shape::dashed_line(
                &[at(last), at(v)],
                EStroke::new(1.0, blue.gamma_multiply(0.5)),
                4.0,
                4.0,
            ));
        }
        painter.circle_filled(at(v), 7.0, Color32::WHITE);
        painter.circle_stroke(at(v), 7.0, EStroke::new(2.0, blue));
        painter.circle_filled(at(v), 2.5, blue);
    }
    for p in lead.at {
        let r = egui::Rect::from_center_size(at(p), egui::vec2(8.0, 8.0));
        painter.rect_filled(r, 0.0, Color32::WHITE);
        painter.rect_stroke(r, 0.0, EStroke::new(1.5, blue), egui::StrokeKind::Middle);
    }
}

pub fn bar(app: &mut App, ui: &mut Ui) {
    let v = app.perspective_boxes().first().map_or_else(|| app.box_vanishing(), |b| b.1.vanish);
    ui.label(tr("perspective_box.parallel"));
    for (k, key) in ["perspective_box.across", "perspective_box.up", "perspective_box.away"].into_iter().enumerate() {
        let mut on = point_of(v[k]).is_none();
        if ui.checkbox(&mut on, tr(key)).rich_tip(keyed(key)).changed() {
            app.set_box_parallel(k, on);
        }
    }
    crate::ui::propbar::bar_hint(ui, tr("perspective_box.hint"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(v: [H; 3]) -> PageBox {
        PageBox::drawn(v, Point::new(80.0, 60.0), Point::new(130.0, 120.0), None).expect("a box")
    }

    const TWO: [H; 3] = [[-100.0, 180.0, 1.0], [0.0, 1.0, 0.0], [400.0, 180.0, 1.0]];
    const THREE: [H; 3] = [[-100.0, 180.0, 1.0], [100.0, -400.0, 1.0], [400.0, 180.0, 1.0]];
    const FLAT: [H; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.7, 0.7, 0.0]];

    /// Every edge runs to its vanishing point.
    fn holds(b: &PageBox) {
        for k in 0..3 {
            for i in (0..8).filter(|i| i & AXES[k] == 0) {
                let (p, q) = (b.at[i], b.at[i | AXES[k]]);
                let to = toward_unit(p, b.vanish[k]).expect("a way");
                let d = (q - p) / (q - p).hypot();
                assert!(d.cross(to).abs() < 1e-6, "axis {k}, corner {i}: {d:?} {to:?}");
            }
        }
    }

    #[test]
    fn edges_run_to_their_points_whatever_is_moved() {
        for v in [TWO, THREE, FLAT] {
            let b = boxed(v);
            holds(&b);
            for i in 0..8 {
                let to = b.at[i] + Vec2::new(4.0, 3.0);
                let c = b.move_corner(i, to, false).expect("moved");
                holds(&c);
                assert!((c.at[i] - to).hypot() < 1e-6);
                assert!((c.at[i ^ 3] - b.at[i ^ 3]).hypot() < 1e-6 && (c.at[i ^ 7] - b.at[i ^ 7]).hypot() < 1e-6);
                let c = b.move_corner(i, to, true).expect("deeper");
                holds(&c);
                assert!((c.at[i ^ 4] - b.at[i ^ 4]).hypot() < 1e-6);
            }
            holds(&b.aim(0, [-50.0, 100.0, 1.0]).expect("aimed"));
            holds(&b.aim(2, [1.0, 0.2, 0.0]).expect("parallel"));
        }
    }

    #[test]
    fn a_box_is_known_again_and_its_front_lies_on_top() {
        for v in [TWO, THREE, FLAT] {
            let b = boxed(v);
            let paths: Vec<BezPath> = order(&b).iter().map(|f| b.path(*f)).collect();
            let (r, which) = PageBox::read(&paths).expect("a box");
            holds(&r);
            for (p, f) in paths.iter().zip(which) {
                assert!((kurbo::Shape::area(p).abs() - kurbo::Shape::area(&r.path(f)).abs()).abs() < 1e-6);
            }
            assert_eq!(order(&r).map(|f| r.seen()[f]), order(&b).map(|f| b.seen()[f]));
            assert!((r.at[r.nearest()] - b.at[b.nearest()]).hypot() < 1e-6, "{v:?}");
            // The seen faces cover the box: no hidden one shows past them.
            let shown: f64 = (0..6).filter(|f| b.seen()[*f]).map(|f| kurbo::Shape::area(&b.path(f)).abs()).sum();
            let rest: f64 = (0..6).filter(|f| !b.seen()[*f]).map(|f| kurbo::Shape::area(&b.path(f)).abs()).sum();
            assert!((shown - rest).abs() < 1e-6 * shown.max(rest).max(1.0) + 1e-6, "{shown} {rest}");
        }
        assert!(PageBox::read(&vec![boxed(TWO).path(0); 6]).is_none());
    }

    #[test]
    fn a_box_on_the_page_changes_in_one_step_and_keeps_its_colors() {
        let mut app = App::headless();
        let id = app.add_perspective_box(&boxed(TWO)).expect("added");
        let fills = |app: &App| -> Vec<[u8; 3]> {
            let s = app.doc().find_shape(id).expect("there");
            let ShapeKind::Group { children } = &s.kind else { panic!("group") };
            let mut v: Vec<[u8; 3]> = children
                .iter()
                .map(|c| match &c.fill {
                    Fill::Solid(c) => c.to_rgb8(),
                    f => panic!("{f:?}"),
                })
                .collect();
            v.sort_unstable();
            v
        };
        let first = fills(&app);
        assert_eq!(app.perspective_boxes().len(), 1);
        for k in 0..3 {
            app.set_box_parallel(k, true);
        }
        let b = app.perspective_boxes()[0].1;
        assert!(b.vanish.iter().all(|v| v[2] == 0.0), "{:?}", b.vanish);
        assert_eq!(fills(&app), first);
        app.set_box_parallel(0, false);
        assert_eq!(app.perspective_boxes()[0].1.vanish.iter().filter(|v| v[2] != 0.0).count(), 1);
        app.undo();
        assert_eq!(app.perspective_boxes()[0].1.vanish.iter().filter(|v| v[2] != 0.0).count(), 0);
        app.select(vec![id]);
        app.undo();
        app.undo();
        app.undo();
        app.undo();
        assert!(app.doc().find_shape(id).is_none(), "drawn in one step");
    }
}
