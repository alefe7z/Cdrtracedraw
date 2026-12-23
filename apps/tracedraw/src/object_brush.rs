//! The Object Brush: a round nib passed over the drawing changes whole
//! objects, their colours or where and how they lie, the nearer the
//! nib's centre the more. It works on the selected objects, or on every
//! object it touches when nothing is selected. A stroke is one undo step.
//! Alt (or Shift pressed during the stroke) does the opposite. The nib is
//! sized like the shaping brushes' (`brushes.rs`), whose pointer input
//! this tool shares.

use crate::app::{App, Drag};
use crate::shape_gen::Rng;
use serde::{Deserialize, Serialize};
use tracedraw_core::color_convert::{map_shape_parts, ColorParts};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Vec2};
use tracedraw_core::live::Effect;
use tracedraw_core::{Color, Command, Shape, ShapeId, ShapeKind};

/// The most objects one stroke may add.
const MOST_COPIES: usize = 500;

/// What a stroke does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Work {
    #[default]
    Paint,
    Lighten,
    Darken,
    Enliven,
    Dull,
    Vary,
    Move,
    Gather,
    Scatter,
    Grow,
    Turn,
    Fade,
    Soften,
    Copy,
    Remove,
}

impl Work {
    pub const ALL: [Work; 15] = [
        Work::Paint,
        Work::Lighten,
        Work::Darken,
        Work::Enliven,
        Work::Dull,
        Work::Vary,
        Work::Move,
        Work::Gather,
        Work::Scatter,
        Work::Grow,
        Work::Turn,
        Work::Fade,
        Work::Soften,
        Work::Copy,
        Work::Remove,
    ];

    /// The name's key; a menu command, so each takes a shortcut.
    pub fn key(self) -> &'static str {
        match self {
            Work::Paint => "menu.object_brush.paint",
            Work::Lighten => "menu.object_brush.lighten",
            Work::Darken => "menu.object_brush.darken",
            Work::Enliven => "menu.object_brush.enliven",
            Work::Dull => "menu.object_brush.dull",
            Work::Vary => "menu.object_brush.vary",
            Work::Move => "menu.object_brush.move",
            Work::Gather => "menu.object_brush.gather",
            Work::Scatter => "menu.object_brush.scatter",
            Work::Grow => "menu.object_brush.grow",
            Work::Turn => "menu.object_brush.turn",
            Work::Fade => "menu.object_brush.fade",
            Work::Soften => "menu.object_brush.soften",
            Work::Copy => "menu.object_brush.copy",
            Work::Remove => "menu.object_brush.remove",
        }
    }

    /// Whether it changes colours, inside groups too.
    pub fn is_color(self) -> bool {
        matches!(
            self,
            Work::Paint | Work::Lighten | Work::Darken | Work::Enliven | Work::Dull | Work::Vary
        )
    }
}

/// The tool's settings, kept in the preferences.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObjectBrush {
    pub work: Work,
    /// 1 to 100.
    pub strength: u32,
    pub color: Color,
    pub parts: ColorParts,
}

impl Default for ObjectBrush {
    fn default() -> Self {
        ObjectBrush {
            work: Work::Paint,
            strength: 30,
            color: Color::rgb8(230, 60, 50),
            parts: ColorParts::All,
        }
    }
}

/// An object the stroke may reach.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    id: ShapeId,
    /// Its outline on the page.
    path: BezPath,
    bounds: Rect,
    /// Its own chances in this stroke, -1 to 1.
    luck: [f64; 3],
    gone: bool,
}

/// The stroke under way.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    items: Vec<Item>,
    seed: u32,
    step: u32,
    copies: usize,
}

/// How far `p` is from the object, 0 inside it.
fn distance(it: &Item, p: Point) -> f64 {
    use kurbo::{ParamCurveNearest, Shape as _};
    if it.path.elements().is_empty() {
        let b = it.bounds;
        return Vec2::new(
            (b.x0 - p.x).max(p.x - b.x1).max(0.0),
            (b.y0 - p.y).max(p.y - b.y1).max(0.0),
        )
        .hypot();
    }
    if it.path.contains(p) {
        return 0.0;
    }
    it.path
        .segments()
        .map(|s| s.nearest(p, 0.01).distance_sq)
        .fold(f64::INFINITY, f64::min)
        .sqrt()
}

/// `c` changed by `k` (how much of the work is done, 0 to 1), in its own
/// colour model.
fn recolor(c: Color, work: Work, k: f64, back: bool, to: Color, luck: [f64; 3]) -> Color {
    let rgb = c.to_rgb_f32().map(f64::from);
    let way = if back { -1.0 } else { 1.0 };
    let shift = |dh: f64, ds: f64, dl: f64| {
        let [h, s, l] = crate::path_fx::to_hsl(rgb);
        // Greys have no hue to strengthen.
        let ds = if s < 1e-6 { 0.0 } else { ds };
        crate::path_fx::from_hsl([
            (h + dh).rem_euclid(1.0),
            (s + ds).clamp(0.0, 1.0),
            (l + dl).clamp(0.0, 1.0),
        ])
    };
    let new = match work {
        Work::Paint => {
            if k > 1.0 - 1e-9 {
                return to;
            }
            let t = to.to_rgb_f32().map(f64::from);
            std::array::from_fn(|i| rgb[i] + (t[i] - rgb[i]) * k)
        }
        Work::Lighten => shift(0.0, 0.0, 0.5 * k * way),
        Work::Darken => shift(0.0, 0.0, -0.5 * k * way),
        Work::Enliven => shift(0.0, 0.5 * k * way, 0.0),
        Work::Dull => shift(0.0, -0.5 * k * way, 0.0),
        _ => shift(luck[0] * 0.25 * k, luck[1] * 0.3 * k, luck[2] * 0.2 * k),
    };
    let [r, g, b] = new.map(|v| v as f32);
    let new = Color::Rgb { r, g, b };
    match c {
        Color::Rgb { .. } => new,
        Color::Gray { .. } if (r - g).abs() + (g - b).abs() < 1e-4 => Color::Gray { v: r },
        Color::Gray { .. } => new,
        _ => new.convert_to(c.model_name()),
    }
}

fn collect(s: &Shape, to_page: Affine, leaves: bool, out: &mut Vec<(ShapeId, BezPath, Rect)>) {
    if s.locked || !s.visible {
        return;
    }
    let t = to_page * s.transform;
    if leaves {
        match &s.kind {
            ShapeKind::Group { children } => {
                return children.iter().for_each(|c| collect(c, t, true, out));
            }
            ShapeKind::ClipFrame { frame, contents } => {
                collect(frame, t, true, out);
                return contents.iter().for_each(|c| collect(c, t, true, out));
            }
            _ => {}
        }
    }
    let path = match s.kind {
        ShapeKind::Group { .. } | ShapeKind::ClipFrame { .. } => BezPath::new(),
        _ => t * s.local_path(),
    };
    let bounds = if path.elements().is_empty() {
        to_page.transform_rect_bbox(s.bounds())
    } else {
        kurbo::Shape::bounding_box(&path)
    };
    if bounds.is_finite() && path.is_finite() {
        out.push((s.id, path, bounds));
    }
}

impl App {
    fn object_brush_items(&self, seed: u32) -> Vec<Item> {
        let leaves = self.brush.object.work.is_color();
        let mut found = Vec::new();
        if self.selection.is_empty() {
            for s in self
                .page_layers()
                .into_iter()
                .filter(|l| l.visible && !l.locked && self.layer_in_reach(l.id))
                .flat_map(|l| l.shapes.iter())
                .filter(|s| !self.outside_clip_edit(s.id))
            {
                collect(s, Affine::IDENTITY, leaves, &mut found);
            }
        } else {
            for s in self.selected_rc().iter() {
                collect(s, Affine::IDENTITY, leaves, &mut found);
            }
        }
        let mut rng = Rng::new(seed, 0x4f42);
        found
            .into_iter()
            .map(|(id, path, bounds)| Item {
                id,
                path,
                bounds,
                luck: std::array::from_fn(|_| rng.unit() * 2.0 - 1.0),
                gone: false,
            })
            .collect()
    }

    /// A stroke begins at `p`, with a first dab there.
    pub fn object_brush_begin(&mut self, p: Point, back: bool) {
        self.object_brush_begin_seeded(p, back, crate::path_fx::fresh_seed());
    }

    fn object_brush_begin_seeded(&mut self, p: Point, back: bool, seed: u32) {
        let items = self.object_brush_items(seed);
        self.brush_stepped = false;
        self.brush_stroke = Default::default();
        self.brush_stroke.object = Some(Box::new(Stroke {
            items,
            seed,
            step: 0,
            copies: 0,
        }));
        self.drag = Drag::Node { last: p };
        if self.brush.object.work != Work::Move {
            self.object_brush_dab(p, Vec2::ZERO, 0.25, back);
        }
    }

    /// The stroke moves on to `p`, `dt` seconds after the last step.
    pub fn object_brush_step(&mut self, p: Point, back: bool, dt: f64) {
        let Drag::Node { last } = self.drag else {
            return;
        };
        let delta = p - last;
        self.drag = Drag::Node { last: p };
        let mm = delta.hypot() + crate::brushes::HOLD_MM_PER_S * dt.clamp(0.0, 0.1);
        self.object_brush_dab(p, delta, mm / self.brush_radius.max(0.1), back);
    }

    /// The nib at `p`, come by `delta`, gives `dose` (1: a nib's radius of
    /// pointer travel).
    fn object_brush_dab(&mut self, p: Point, delta: Vec2, dose: f64, back: bool) {
        let Some(mut stroke) = self.brush_stroke.object.take() else {
            return;
        };
        let set = self.brush.object;
        let (work, r) = (set.work, self.brush_radius * self.pen_nib_scale());
        let force = f64::from(set.strength.clamp(1, 100)) / 100.0;
        stroke.step = stroke.step.wrapping_add(1);
        let mut rng = Rng::new(stroke.seed ^ stroke.step.wrapping_mul(0x9E37), 0x6462);
        let reach = Rect::from_center_size(p, (2.0 * r, 2.0 * r));
        let mut cmds = Vec::new();
        for it in stroke.items.iter_mut().filter(|i| !i.gone) {
            let b = it.bounds;
            if b.x0 > reach.x1 || b.x1 < reach.x0 || b.y0 > reach.y1 || b.y1 < reach.y0 {
                continue;
            }
            let near = 1.0 - distance(it, p) / r;
            if !(near > 0.0) {
                continue;
            }
            // Full strength does the whole work at once.
            let k = (1.0 - (1.0 - force).powf(dose * near * 2.0)).clamp(0.0, 1.0);
            if k <= 0.0 {
                continue;
            }
            if work.is_color() {
                if let Some(c) = self.object_brush_colors(it, k, back) {
                    cmds.push(c);
                }
                continue;
            }
            let c = it.bounds.center();
            let about =
                |m: Affine| Affine::translate(c.to_vec2()) * m * Affine::translate(-c.to_vec2());
            let slow = (k * 0.5).min(0.5);
            let way = if back { -1.0 } else { 1.0 };
            let m = match work {
                // The strength is the share of the way it is carried.
                Work::Move => Affine::translate(delta * (near.sqrt() * force * way)),
                Work::Gather => Affine::translate((p - c) * (slow * way)),
                Work::Scatter => Affine::translate(
                    Vec2::new(rng.unit() - 0.5, rng.unit() - 0.5) * (r * k * 1.5),
                ),
                Work::Grow => {
                    let f = 1.0 + slow;
                    about(Affine::scale(if back { 1.0 / f } else { f }))
                }
                Work::Turn => about(Affine::rotate(slow * way)),
                Work::Fade => {
                    if let Some(s) = self.doc().find_shape(it.id) {
                        let to = if back { 1.0 } else { 0.0 };
                        let opacity = (s.opacity + (to - s.opacity) * slow).clamp(0.02, 1.0);
                        if (opacity - s.opacity).abs() > 1e-9 {
                            cmds.push(Command::SetOpacity {
                                shapes: vec![it.id],
                                opacity,
                            });
                        }
                    }
                    continue;
                }
                Work::Soften => {
                    if let Some(c) = self.object_brush_blur(it, slow, back) {
                        cmds.push(c);
                    }
                    continue;
                }
                Work::Copy | Work::Remove => {
                    if rng.unit() > k {
                        continue;
                    }
                    if (work == Work::Remove) != back {
                        it.gone = true;
                        cmds.push(Command::DeleteShapes {
                            shapes: vec![it.id],
                        });
                    } else if stroke.copies < MOST_COPIES {
                        let d = Vec2::new(rng.unit() - 0.5, rng.unit() - 0.5) * (r * 1.5);
                        if let Some(c) = self.object_brush_copy(it.id, d) {
                            stroke.copies += 1;
                            cmds.push(c);
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            // Nothing grows past the page or shrinks to nothing.
            let to = m.transform_rect_bbox(it.bounds);
            let long = to.width().max(to.height());
            if !to.is_finite() || (work == Work::Grow && !(0.05..=5000.0).contains(&long)) {
                continue;
            }
            it.path = m * &it.path;
            it.bounds = if it.path.elements().is_empty() {
                to
            } else {
                kurbo::Shape::bounding_box(&it.path)
            };
            cmds.push(Command::TransformShapes {
                shapes: vec![it.id],
                transform: m,
            });
        }
        self.brush_stroke.object = Some(stroke);
        if cmds.is_empty() {
            return;
        }
        let label = "Object Brush";
        let done = if self.brush_stepped {
            self.engine.amend_batch(label, &cmds)
        } else {
            self.engine.run_batch(label, &cmds)
        };
        match done {
            Ok(()) => self.brush_stepped = true,
            Err(e) => self.status = e.to_string(),
        }
        if work == Work::Copy || work == Work::Remove {
            let left: Vec<ShapeId> = self
                .selection
                .iter()
                .copied()
                .filter(|id| self.doc().find_shape(*id).is_some())
                .collect();
            if left.len() != self.selection.len() {
                self.select(left);
            }
        }
    }

    /// The colours of `it` changed. Spot inks and registration stay.
    fn object_brush_colors(&self, it: &Item, k: f64, back: bool) -> Option<Command> {
        let set = self.brush.object;
        let mut s = self.doc().find_shape(it.id)?.clone();
        let pairs = std::cell::RefCell::new(Vec::<(Color, Color)>::new());
        map_shape_parts(
            &mut s,
            &|c| {
                let mut pairs = pairs.borrow_mut();
                if !matches!(c, Color::Spot { .. } | Color::Registration)
                    && !pairs.iter().any(|(a, _)| *a == c)
                {
                    let new = recolor(c, set.work, k, back, set.color, it.luck);
                    if new != c {
                        pairs.push((c, new));
                    }
                }
                c
            },
            set.parts,
        );
        let pairs = pairs.into_inner();
        (!pairs.is_empty()).then(|| Command::ReplaceColors {
            pairs,
            shapes: vec![it.id],
            parts: set.parts,
        })
    }

    fn object_brush_blur(&self, it: &Item, k: f64, back: bool) -> Option<Command> {
        let s = self.doc().find_shape(it.id)?;
        let most = it.bounds.width().min(it.bounds.height()).max(1.0) * 0.25;
        let mut effects = s.effects.clone();
        let at = effects
            .iter()
            .position(|e| matches!(e, Effect::GaussianBlur { .. }));
        let now = match at.map(|i| &effects[i]) {
            Some(Effect::GaussianBlur { radius, .. }) => *radius,
            _ => 0.0,
        };
        let mut radius = if back {
            now * (1.0 - k)
        } else {
            now + (most - now).max(0.0) * k
        };
        if radius < 0.02 {
            radius = 0.0;
        }
        if (radius - now).abs() < 1e-9 {
            return None;
        }
        match at {
            Some(i) if radius <= 0.0 => {
                effects.remove(i);
            }
            Some(i) => {
                if let Effect::GaussianBlur { radius: r, .. } = &mut effects[i] {
                    *r = radius;
                }
            }
            None => effects.push(Effect::GaussianBlur {
                radius,
                pins: Vec::new(),
            }),
        }
        Some(Command::SetEffects {
            shape: it.id,
            effects,
        })
    }

    fn object_brush_copy(&mut self, id: ShapeId, by: Vec2) -> Option<Command> {
        let to_page = self.doc().parent_transform(id).unwrap_or(Affine::IDENTITY);
        let mut s = self.doc().find_shape(id)?.clone();
        s.transform = Affine::translate(by) * to_page * s.transform;
        let layer = self
            .page_layers()
            .iter()
            .find(|l| l.shapes.iter().any(|x| x.id == id))
            .map(|l| l.id)
            .or_else(|| self.active_layer())?;
        let new = self.engine.new_shape_id();
        Some(Command::AddShape {
            layer,
            shape: crate::app::reid_pub(s, new, &mut self.engine),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Tool;
    use tracedraw_core::Fill;

    fn app() -> (App, Vec<ShapeId>) {
        let mut app = App::headless();
        let layer = app.active_layer().unwrap();
        let mut ids = Vec::new();
        for x in [20.0, 40.0, 120.0] {
            let id = app.engine.new_shape_id();
            let mut p = BezPath::new();
            p.move_to((x, 20.0));
            p.line_to((x + 10.0, 20.0));
            p.line_to((x + 10.0, 30.0));
            p.line_to((x, 30.0));
            p.close_path();
            let mut s = Shape::new(id, ShapeKind::Path { path: p, closed: true });
            s.fill = Fill::Solid(Color::rgb8(100, 120, 160));
            app.engine
                .run(&Command::AddShape { layer, shape: s })
                .unwrap();
            ids.push(id);
        }
        app.select(Vec::new());
        app.tool = Tool::ObjectBrush;
        app.brush_radius = 8.0;
        (app, ids)
    }

    fn stroke(app: &mut App, work: Work, strength: u32, back: bool) {
        app.brush.object.work = work;
        app.brush.object.strength = strength;
        app.object_brush_begin_seeded(Point::new(25.0, 25.0), back, 7);
        for i in 1..=8 {
            app.object_brush_step(Point::new(25.0 + 2.5 * f64::from(i), 25.0), back, 0.016);
        }
        app.drag = Drag::None;
    }

    #[test]
    fn every_work_reaches_only_what_the_nib_touches_in_one_step() {
        for work in Work::ALL {
            for back in [false, true] {
                let (mut app, ids) = app();
                let before = app.doc().clone();
                let steps = app.engine.undo_len();
                stroke(&mut app, work, 60, back);
                // Opaque objects without a blur have nothing to give back.
                if back && matches!(work, Work::Fade | Work::Soften) {
                    assert_eq!(app.engine.undo_len(), steps, "{work:?}");
                    continue;
                }
                assert_eq!(app.engine.undo_len(), steps + 1, "{work:?} {back}");
                assert_eq!(app.doc().find_shape(ids[2]), before.find_shape(ids[2]), "{work:?}");
                let _ = app.engine.undo();
                for id in &ids {
                    assert_eq!(app.doc().find_shape(*id), before.find_shape(*id), "{work:?}");
                }
            }
        }
    }

    #[test]
    fn full_strength_paints_the_colour_itself_and_only_the_selected() {
        let (mut app, ids) = app();
        app.select(vec![ids[0]]);
        app.brush.object.color = Color::rgb8(10, 200, 30);
        stroke(&mut app, Work::Paint, 100, false);
        let fill = |i: usize| app.doc().find_shape(ids[i]).unwrap().fill.clone();
        assert_eq!(fill(0), Fill::Solid(Color::rgb8(10, 200, 30)));
        assert_eq!(fill(1), Fill::Solid(Color::rgb8(100, 120, 160)));
    }

    #[test]
    fn alt_does_the_opposite() {
        let light = |work, back| {
            let (mut app, ids) = app();
            stroke(&mut app, work, 30, back);
            match app.doc().find_shape(ids[0]).unwrap().fill {
                Fill::Solid(c) => c.to_rgb_f32().iter().sum::<f32>(),
                _ => panic!(),
            }
        };
        assert!(light(Work::Lighten, false) > light(Work::Lighten, true));
        assert!(light(Work::Darken, false) < light(Work::Darken, true));
    }

    #[test]
    fn objects_inside_groups_take_the_colour() {
        let (mut app, ids) = app();
        app.select(vec![ids[0], ids[1]]);
        app.run(Command::Group {
            shapes: vec![ids[0], ids[1]],
        });
        app.select(Vec::new());
        app.brush.object.color = Color::rgb8(1, 2, 3);
        stroke(&mut app, Work::Paint, 100, false);
        assert_eq!(
            app.doc().find_shape(ids[0]).unwrap().fill,
            Fill::Solid(Color::rgb8(1, 2, 3))
        );
    }
}
