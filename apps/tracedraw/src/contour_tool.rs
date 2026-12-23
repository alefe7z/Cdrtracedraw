//! The Contour tool and the settings its bar and the Contour panel share
//! (`Effect::Contour`, drawn by `tracedraw_core::live`).
//!
//! A drag from an object draws a live contour: away from the object's
//! middle past its edge gives an outside contour, toward the middle an
//! inside one; the distance from the start makes `steps * offset` (the
//! bar's steps kept, the offset following). One undo step per drag. The
//! bar and the panel show the selected contour and edit the selected
//! contours live.
//!
//! An object with a contour shows two handles on the canvas while the
//! tool is active (#1265): from the middle of its right edge a line runs
//! out (Outside) or in (Inside, To centre) to the offset handle at the
//! last step, which sets the distance; the steps handle on that line at
//! the first step's distance sets the number of steps, the last step
//! staying where it is. A wireframe follows the pointer. Release commits one undo step.

use crate::app::App;
use kurbo::Shape as _;
use serde::{Deserialize, Serialize};
use tracedraw_core::{
    geometry::Point, live::Effect, shaping::Join, Color, Command, ShapeId, ShapeKind,
};

/// How near (screen pixels) a press takes a contour handle, at least:
/// the Options pick distance widens it (#2731: the handles were hard to
/// take, above all by touch).
pub const HANDLE_PX: f64 = 12.0;
/// The steps handle keeps the steps at least this many screen pixels
/// apart (#6546).
const MIN_STEP_PX: f64 = 3.0;

/// Side of the offset handle's square, screen pixels, at least: a larger
/// node size in Options makes it larger (#2731).
pub const HANDLE_SIDE_PX: f32 = 11.0;

/// A handle of the selected contour on the canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContourHandle {
    /// At the last step: the distance (`steps * offset`, or the offset
    /// to centre).
    Offset,
    /// At the first step's distance: the number of steps.
    Steps,
}

/// Where the selected contour's handles are, in page millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContourHandles {
    pub id: ShapeId,
    /// The middle of the object's right edge, where the line starts.
    pub anchor: Point,
    /// The offset handle.
    pub end: Point,
    /// The steps handle (none to centre, where the steps are as many as
    /// fit).
    pub steps: Option<Point>,
    /// 1 when the steps go out (right), -1 when they go in (left).
    pub dir: f64,
}

impl ContourHandles {
    /// The handles of contour settings `s` on an object with page bounds
    /// `b`.
    pub fn of(id: ShapeId, s: &ContourSettings, b: tracedraw_core::geometry::Rect) -> Self {
        let s = s.clamped();
        let anchor = Point::new(b.x1, (b.y0 + b.y1) / 2.0);
        let dir = if matches!(
            s.direction,
            ContourDirection::Outside | ContourDirection::Both
        ) {
            1.0
        } else {
            -1.0
        };
        let n = f64::from(s.steps.max(1));
        let (total, steps) = match s.direction {
            ContourDirection::ToCenter => (s.offset, None),
            _ => (
                n * s.offset,
                Some(Point::new(anchor.x + dir * s.offset, anchor.y)),
            ),
        };
        ContourHandles {
            id,
            anchor,
            end: Point::new(anchor.x + dir * total, anchor.y),
            steps,
            dir,
        }
    }

    /// Keep the step grip accessible even when it coincides with the end.
    pub fn step_grip(&self, zoom: f32, side: f32) -> Option<Point> {
        let mut q = self.steps?;
        let scale = f64::from(zoom.max(1e-6));
        if (self.end.x - q.x).abs() * scale < f64::from(side) {
            q.y -= f64::from(side + 9.0) / scale;
        }
        Some(q)
    }

    /// The settings `s` with handle `h` dragged to `p`: the offset handle
    /// sets the distance from the edge (the steps kept), the steps handle
    /// the number of steps that fit in that distance (the last step kept).
    pub fn dragged(&self, s: &ContourSettings, h: ContourHandle, p: Point) -> ContourSettings {
        self.dragged_within(s, h, p, 0.0)
    }

    /// [`Self::dragged`], the steps handle kept at least `min_step` (mm)
    /// from the edge: each step that far apart at the least.
    pub fn dragged_within(
        &self,
        s: &ContourSettings,
        h: ContourHandle,
        p: Point,
        min_step: f64,
    ) -> ContourSettings {
        let mut s = s.clamped();
        // Project the grip onto the horizontal control line; the steps
        // grip at least `min_step` a step from the edge.
        let mut t = (p.x - self.anchor.x) * self.dir;
        if h == ContourHandle::Steps {
            t = t.max(min_step);
        }
        let n = f64::from(s.steps.max(1));
        match (h, s.direction) {
            (ContourHandle::Offset, ContourDirection::ToCenter) => s.offset = t.max(0.01),
            (ContourHandle::Offset, ContourDirection::Outside | ContourDirection::Inside) => {
                s.direction = if p.x < self.anchor.x {
                    ContourDirection::Inside
                } else {
                    ContourDirection::Outside
                };
                s.offset = (t.abs() / n).max(0.001);
            }
            (ContourHandle::Offset, _) => s.offset = (t / n).max(0.001),
            (ContourHandle::Steps, ContourDirection::ToCenter) => {}
            (ContourHandle::Steps, _) => {
                let total = n * s.offset;
                let steps = (total / t.max(1e-6)).round().clamp(1.0, 999.0) as u32;
                s.steps = steps;
                s.offset = total / f64::from(steps);
            }
        }
        s.clamped()
    }
}

/// Where the steps go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContourDirection {
    ToCenter,
    Inside,
    #[default]
    Outside,
    /// Inside and outside at once (#3085).
    Both,
}

impl ContourDirection {
    pub const ALL: [ContourDirection; 4] = [
        ContourDirection::ToCenter,
        ContourDirection::Inside,
        ContourDirection::Outside,
        ContourDirection::Both,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ContourDirection::ToCenter => "docker.to_center",
            ContourDirection::Inside => "docker.inside",
            ContourDirection::Outside => "docker.outside",
            ContourDirection::Both => "docker.contour_both",
        }
    }
}

pub fn join_key(j: Join) -> &'static str {
    match j {
        Join::Miter => "contour.corner_miter",
        Join::Round => "contour.corner_round",
        Join::Bevel => "contour.corner_bevel",
    }
}

pub fn blend_key(b: u8) -> &'static str {
    match b {
        1 => "docker.clockwise",
        2 => "docker.counterclockwise",
        _ => "docker.direct",
    }
}

/// The Contour tool's and panel's values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContourSettings {
    pub direction: ContourDirection,
    pub steps: u32,
    /// Between steps, mm.
    pub offset: f64,
    pub corners: Join,
    /// 0 direct, 1 clockwise, 2 counterclockwise through the hues.
    pub color_blend: u8,
    /// The last step's fill and outline colours.
    pub fill_to: Color,
    pub outline_to: Color,
    /// The last step's colour for the end of a fountain fill (#1265).
    pub fill_end_to: Color,
    /// -1 to 1.
    pub accel_objects: f64,
    pub accel_colors: f64,
}

impl Default for ContourSettings {
    fn default() -> Self {
        ContourSettings {
            direction: ContourDirection::Outside,
            steps: 3,
            offset: 2.0,
            corners: Join::Miter,
            color_blend: 0,
            fill_to: Color::WHITE,
            outline_to: Color::BLACK,
            fill_end_to: Color::WHITE,
            accel_objects: 0.0,
            accel_colors: 0.0,
        }
    }
}

fn fin(v: f64, lo: f64, hi: f64, or: f64) -> f64 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        or
    }
}

impl ContourSettings {
    pub fn clamped(self) -> Self {
        let d = ContourSettings::default();
        ContourSettings {
            steps: self.steps.clamp(1, 999),
            offset: fin(self.offset, 0.001, 1000.0, d.offset),
            color_blend: self.color_blend.min(2),
            accel_objects: fin(self.accel_objects, -1.0, 1.0, 0.0),
            accel_colors: fin(self.accel_colors, -1.0, 1.0, 0.0),
            ..self
        }
    }

    pub fn total_mm(&self) -> f64 {
        if self.direction == ContourDirection::ToCenter {
            self.offset
        } else {
            self.offset * f64::from(self.steps.max(1))
        }
    }

    pub fn set_total_mm(&mut self, distance: f64) {
        let count = if self.direction == ContourDirection::ToCenter {
            1
        } else {
            self.steps.max(1)
        };
        self.offset = (distance / f64::from(count)).clamp(0.001, 1000.0);
    }

    pub fn effect(&self) -> Effect {
        let s = self.clamped();
        Effect::Contour {
            steps: s.steps,
            offset: s.offset,
            outside: matches!(
                s.direction,
                ContourDirection::Outside | ContourDirection::Both
            ),
            to_center: s.direction == ContourDirection::ToCenter,
            both: s.direction == ContourDirection::Both,
            fill_to: s.fill_to,
            outline_to: Some(s.outline_to),
            fill_end_to: Some(s.fill_end_to),
            color_blend: s.color_blend,
            corners: Some(s.corners),
            accel_objects: s.accel_objects,
            accel_colors: s.accel_colors,
        }
    }

    /// Take the values of contour `e`.
    pub fn take(&mut self, e: &Effect) {
        let Effect::Contour {
            steps,
            offset,
            outside,
            to_center,
            both,
            fill_to,
            outline_to,
            fill_end_to,
            color_blend,
            corners,
            accel_objects,
            accel_colors,
        } = e
        else {
            return;
        };
        self.direction = if *both {
            ContourDirection::Both
        } else if *to_center {
            ContourDirection::ToCenter
        } else if *outside {
            ContourDirection::Outside
        } else {
            ContourDirection::Inside
        };
        self.steps = *steps;
        self.offset = *offset;
        self.corners = corners.unwrap_or(Join::Round);
        self.color_blend = *color_blend;
        self.fill_to = *fill_to;
        self.outline_to = outline_to.unwrap_or(*fill_to);
        self.fill_end_to = fill_end_to.unwrap_or(*fill_to);
        self.accel_objects = *accel_objects;
        self.accel_colors = *accel_colors;
        *self = self.clamped();
    }
}

/// A drag of the Contour tool under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContourDrag {
    pub id: ShapeId,
    pub start: Point,
    /// The contour the object had when the drag began, as a distance
    /// from its outline: out positive, in negative (0 with none). A drag
    /// goes on from it instead of starting the contour again (#4364).
    pub base: f64,
}

pub struct ContourPreview {
    pub id: ShapeId,
    pub settings: ContourSettings,
    pub paths: Vec<tracedraw_core::geometry::BezPath>,
}

fn is_contour(e: &Effect) -> bool {
    matches!(e, Effect::Contour { .. })
}

fn with_contour(effects: &[Effect], c: Option<Effect>) -> Vec<Effect> {
    let mut out = Vec::with_capacity(effects.len() + 1);
    let mut placed = false;
    for e in effects {
        if is_contour(e) {
            if !placed {
                out.extend(c.clone());
                placed = true;
            }
        } else {
            out.push(e.clone());
        }
    }
    if !placed {
        out.extend(c);
    }
    out
}

impl App {
    /// The first selected object's contour.
    pub fn selected_contour(&self) -> Option<Effect> {
        self.selected_shapes()
            .into_iter()
            .find_map(|s| s.effects.iter().find(|e| is_contour(e)).cloned())
    }

    /// The handles of the selected object's contour, with the Contour
    /// tool and one object selected that has a contour.
    pub fn contour_handles(&self) -> Option<ContourHandles> {
        if self.tool != crate::tools::Tool::Contour || self.selection.len() != 1 {
            return None;
        }
        let id = *self.selection.first()?;
        let s = self.doc().shape_on_page(id)?;
        let st = if let Some(preview) = self.contour_preview.as_ref().filter(|v| v.id == id) {
            preview.settings
        } else {
            let mut st = self.contour;
            st.take(s.effects.iter().find(|e| is_contour(e))?);
            st
        };
        let b = s.bounds();
        if ![b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite()) {
            return None;
        }
        Some(ContourHandles::of(id, &st, b))
    }

    pub fn contour_grip_side(&self) -> f32 {
        HANDLE_SIDE_PX.max(self.settings.nodes.size.px() + 2.0)
    }

    /// Prefer the closest grip, with ties going to the offset square.
    pub fn contour_handle_at(&self, p: Point) -> Option<ContourHandle> {
        let h = self.contour_handles()?;
        let zoom = self.view.zoom();
        let tol = (HANDLE_PX / f64::from(zoom.max(1e-6))).max(self.line_pick_tol());
        let end = (h.end - p).hypot();
        if let Some(q) = h.step_grip(zoom, self.contour_grip_side()) {
            let d = (q - p).hypot();
            if d <= tol && d < end {
                return Some(ContourHandle::Steps);
            }
        }
        (end <= tol).then_some(ContourHandle::Offset)
    }

    /// Handle `handle` dragged to `p`: the contour follows live. The first
    /// move of a drag (`begun` false) is a new undo step, the next ones
    /// change it, so a drag is one step.
    pub fn drag_contour_handle(&mut self, handle: ContourHandle, p: Point, begun: bool) {
        let Some(h) = self.contour_handles() else {
            return;
        };
        let s = self.contour_handles_settings(h.id);
        // Steps closer than a few pixels can't be told apart, and each one
        // more is a contour worked out at every move: pulled onto the
        // edge, the handle made up to 999 of them (#6546).
        let min_step = MIN_STEP_PX / f64::from(self.view.zoom().max(1e-6));
        let next = h.dragged_within(&s, handle, p, min_step);
        if next == s && begun {
            return;
        }
        if !begun {
            self.effect_edit_step = None;
        }
        self.contour = next;
        self.apply_contour_settings();
    }

    /// The settings of object `id`'s contour.
    pub(crate) fn contour_handles_settings(&self, id: ShapeId) -> ContourSettings {
        let mut st = self.contour;
        if let Some(e) = self
            .doc()
            .find_shape(id)
            .and_then(|s| s.effects.iter().find(|e| is_contour(e)).cloned())
        {
            st.take(&e);
        }
        st
    }

    /// The bar and the panel show the selected contour.
    pub fn sync_contour_settings(&mut self) {
        if let Some(e) = self.selected_contour() {
            let mut s = self.contour;
            s.take(&e);
            self.contour = s;
        }
    }

    fn change_contours(&mut self, label: &'static str, next: Option<Effect>, add: bool) {
        let mut cmds = Vec::new();
        let mut ids = Vec::new();
        for s in self.selected_shapes() {
            let has = s.effects.iter().any(is_contour);
            // Pictures take one too, round their opaque pixels (#3245).
            if (!has && !add) || (add && has) {
                continue;
            }
            let effects = with_contour(&s.effects, next.clone());
            if effects == s.effects {
                continue;
            }
            ids.push(s.id);
            cmds.push(Command::SetEffects {
                shape: s.id,
                effects,
            });
        }
        if cmds.is_empty() {
            return;
        }
        let key = (self.engine.revision(), ids.clone(), label.to_string());
        if self.engine.undo_label() == Some(label) && self.effect_edit_step.as_ref() == Some(&key) {
            let _ = self.engine.undo();
        }
        if let Err(e) = self.engine.run_batch(label, &cmds) {
            self.status = e.to_string();
            return;
        }
        self.effect_edit_step = Some((self.engine.revision(), ids, label.to_string()));
    }

    /// The selected contours take the settings.
    pub fn apply_contour_settings(&mut self) {
        self.contour = self.contour.clamped();
        let e = self.contour.effect();
        self.change_contours("Contour", Some(e), false);
    }

    /// Apply: the settings' contour on the selected objects that have
    /// none.
    pub fn add_contour(&mut self) {
        self.contour = self.contour.clamped();
        let e = self.contour.effect();
        self.change_contours("Contour", Some(e), true);
    }

    /// Clip Into Contour: each selected object with a contour goes inside
    /// its outermost contour step, which becomes an object of its own (a
    /// clip frame with the step's fill and outline, just behind where the
    /// object was); the contour effect is taken off. A picture gets its
    /// contour as a frame round it in one step (#5147). One undo step.
    pub fn clip_into_contour(&mut self) {
        let mut cmds = Vec::new();
        let mut frames = Vec::new();
        for s in self.selected_shapes() {
            if !s.effects.iter().any(is_contour) {
                continue;
            }
            let Ok((layer, _)) = self.doc().shape(s.id) else {
                continue;
            };
            let layer = layer.id;
            let ev = tracedraw_core::live::evaluate(&s);
            let area = |x: &tracedraw_core::Shape| {
                let b = x.bounds();
                if b.width().is_finite() && b.height().is_finite() {
                    b.area()
                } else {
                    0.0
                }
            };
            let Some(step) = ev
                .below
                .iter()
                .chain(ev.above.iter())
                .filter(|x| !matches!(x.kind, ShapeKind::Bitmap { .. } | ShapeKind::Group { .. }))
                .max_by(|a, b| area(a).total_cmp(&area(b)))
            else {
                continue;
            };
            let mut frame = step.clone();
            frame.id = self.engine.new_shape_id();
            frame.effects.clear();
            // The steps are worked out in the object's parent's space.
            if let Some(parent) = self.doc().parent_transform(s.id) {
                frame.transform = parent * frame.transform;
            }
            let id = frame.id;
            cmds.push(Command::SetEffects {
                shape: s.id,
                effects: with_contour(&s.effects, None),
            });
            cmds.push(Command::AddShape {
                layer,
                shape: frame,
            });
            cmds.push(Command::OrderRelative {
                shapes: vec![id],
                reference: s.id,
                in_front: false,
            });
            cmds.push(Command::PlaceInside {
                contents: vec![s.id],
                frame: id,
            });
            frames.push(id);
        }
        if cmds.is_empty() {
            return;
        }
        if let Err(e) = self.engine.run_batch("Clip Into Contour", &cmds) {
            self.status = e.to_string();
            return;
        }
        self.select(frames);
    }

    /// Clear Contour.
    pub fn clear_contour(&mut self) {
        self.change_contours("Clear Contour", None, false);
    }

    /// Start a drag at `at` (page space) on an object.
    pub fn begin_contour(&mut self, at: Point) -> bool {
        let Some(id) = self.hit_test_inside(at).or_else(|| {
            let [id] = self.selection.as_slice() else {
                return None;
            };
            let path = self.doc().shape_on_page(*id)?.page_path();
            crate::canvas::path_within(&path, at, self.line_pick_tol()).then_some(*id)
        }) else {
            return false;
        };
        if self.doc().find_shape(id).is_none() {
            return false;
        }
        self.select(vec![id]);
        self.sync_contour_settings();
        let base = self
            .doc()
            .find_shape(id)
            .and_then(|s| s.effects.iter().find(|e| is_contour(e)).cloned())
            .map_or(0.0, |e| {
                let mut st = self.contour;
                st.take(&e);
                if st.direction == ContourDirection::ToCenter {
                    return -st.offset;
                }
                let d = st.offset * f64::from(st.steps.max(1));
                if st.direction == ContourDirection::Inside {
                    -d
                } else {
                    d
                }
            });
        self.contour_drag = Some(ContourDrag { id, start: at, base });
        true
    }

    /// The point of the edge of a visible object other than `id` (a
    /// member of a group counts on its own) that lies within reach of
    /// `p`, the nearest one: where a contour dragged there stops.
    pub fn contour_edge_near(&self, id: ShapeId, p: Point) -> Option<Point> {
        fn walk(
            s: &tracedraw_core::Shape,
            parent: tracedraw_core::geometry::Affine,
            id: ShapeId,
            p: Point,
            tol: f64,
            best: &mut Option<(Point, f64)>,
        ) {
            if !s.visible || s.id == id {
                return;
            }
            let t = parent * s.transform;
            match &s.kind {
                ShapeKind::Group { children } => {
                    for c in children {
                        walk(c, t, id, p, tol, best);
                    }
                }
                ShapeKind::ClipFrame { frame, .. } => walk(frame, t, id, p, tol, best),
                _ => {
                    let mut placed = s.clone();
                    placed.transform = t;
                    // Far objects are passed by their box.
                    if !placed.bounds().inflate(tol, tol).contains(p) {
                        return;
                    }
                    // Only parts inside the pick radius, and nearer than
                    // the best found on earlier objects, are looked at
                    // (#4931); an equal distance keeps the earlier one.
                    let limit = best.map_or(tol, |(_, bd)| bd);
                    if let Some((q, d)) =
                        crate::canvas::nearest_on_path_within(&placed.page_path(), p, limit)
                    {
                        if best.is_none_or(|(_, bd)| d < bd) {
                            *best = Some((q, d));
                        }
                    }
                }
            }
        }
        let tol = self.object_pick_tol() * 1.5;
        let mut best = None;
        for l in self.page_layers().into_iter().filter(|l| l.visible) {
            for s in &l.shapes {
                walk(s, tracedraw_core::geometry::Affine::IDENTITY, id, p, tol, &mut best);
            }
        }
        best.filter(|(_, d)| *d <= tol).map(|(q, _)| q)
    }

    /// The pointer moved to `p` during a drag.
    pub fn drag_contour(&mut self, p: Point) {
        self.drag_contour_with(p, false);
    }

    /// The pointer moved to `p` during a drag; `fine` (Shift held) moves
    /// the contour a tenth as far as the pointer, for an exact distance
    /// (#4364).
    pub fn drag_contour_with(&mut self, p: Point, fine: bool) {
        let Some(dd) = self.contour_drag else { return };
        let Some(st) = self.contour_at(dd, p, fine) else {
            return;
        };
        self.contour = st;
        if self.selection != vec![dd.id] {
            self.select(vec![dd.id]);
        }
        self.push_effect(st.effect(), true);
    }

    fn contour_at(&self, dd: ContourDrag, p: Point, fine: bool) -> Option<ContourSettings> {
        let s = self.doc().shape_on_page(dd.id)?;
        let b = s.bounds();
        let c = b.center();
        // The distance the pointer went away from the middle (toward it,
        // negative), added to the contour there was: a second drag moves
        // the contour on from where the first left it (#4364).
        let moved = (p - c).hypot() - (dd.start - c).hypot();
        let mut signed = dd.base + moved * if fine { 0.1 } else { 1.0 };
        // Near the edge of another object the contour reaches exactly to
        // it, as far from the object's outline as that edge lies (#4084:
        // it ran past a neighbour's edge, so two pieces could not be made
        // to meet).
        if !fine {
            if let Some(q) = self.contour_edge_near(dd.id, p) {
                let d = crate::canvas::distance_to_path(&s.page_path(), q);
                signed = if signed < 0.0 { -d } else { d };
            }
        }
        // Away from the middle: outside; toward it: inside.
        let away = signed > 0.0;
        let d = signed.abs();
        let mut st = self.contour;
        // To centre and both sides stay as they are.
        if matches!(
            st.direction,
            ContourDirection::Inside | ContourDirection::Outside
        ) {
            st.direction = if away {
                ContourDirection::Outside
            } else {
                ContourDirection::Inside
            };
        }
        st.set_total_mm(d);
        Some(st.clamped())
    }

    // A closed outline has an unambiguous inside. Measure from the cursor
    // to that outline, even after crossing the centre or another edge.
    fn free_contour_at(
        &self,
        id: ShapeId,
        p: Point,
        mut st: ContourSettings,
    ) -> Option<ContourSettings> {
        if !matches!(
            st.direction,
            ContourDirection::Inside | ContourDirection::Outside
        ) {
            return None;
        }
        let shape = self.doc().shape_on_page(id)?;
        if matches!(
            shape.kind,
            ShapeKind::Group { .. } | ShapeKind::Bitmap { .. }
        ) {
            return None;
        }
        let path = shape.page_path();
        if !matches!(path.elements().last(), Some(kurbo::PathEl::ClosePath)) {
            return None;
        }
        let q = self.contour_edge_near(id, p).unwrap_or(p);
        let turns = path.winding(q);
        let inside = if shape.fill_rule.is_even_odd() {
            turns % 2 != 0
        } else {
            turns != 0
        };
        st.direction = if inside {
            ContourDirection::Inside
        } else {
            ContourDirection::Outside
        };
        st.set_total_mm(crate::canvas::distance_to_path(&path, q));
        Some(st)
    }

    // Evaluate just the boundary, even for hundreds of steps. Leave the
    // original artwork and undo stack untouched until mouse-up.
    fn preview_contour(&mut self, id: ShapeId, settings: ContourSettings) {
        if self
            .contour_preview
            .as_ref()
            .is_some_and(|v| v.id == id && v.settings == settings)
        {
            return;
        }
        let Some(mut shape) = self.doc().shape_on_page(id) else {
            return;
        };
        let mut edge = settings.effect();
        if let Effect::Contour {
            steps,
            offset,
            to_center,
            ..
        } = &mut edge
        {
            if !*to_center {
                *offset *= f64::from(*steps);
            }
            *steps = 1;
            *to_center = false;
        }
        shape.effects = vec![edge];
        let ev = tracedraw_core::live::evaluate(&shape);
        let paths = ev
            .below
            .iter()
            .chain(&ev.above)
            .map(|s| s.page_path())
            .collect();
        self.contour_preview = Some(ContourPreview {
            id,
            settings,
            paths,
        });
    }

    pub fn cancel_contour_preview(&mut self) {
        self.contour_preview = None;
        self.contour_drag = None;
        self.contour_handle_drag = None;
    }

    fn commit_contour_preview(&mut self) {
        let preview = self.contour_preview.take();
        self.cancel_contour_preview();
        if let Some(v) = preview.filter(|v| self.selection.as_slice() == [v.id]) {
            self.effect_edit_step = None;
            self.contour = v.settings;
            if self.selected_contour().is_some() {
                self.apply_contour_settings();
            } else {
                self.add_contour();
            }
            self.effect_edit_step = None;
        }
    }

    /// The Contour tool's clicks and drags.
    pub fn contour_input(&mut self, response: &egui::Response, p: Point) {
        use egui::PointerButton;
        let (press, fine, escape) = response.ctx.input(|i| {
            (
                i.pointer.press_origin(),
                i.modifiers.shift,
                i.key_pressed(egui::Key::Escape),
            )
        });
        if escape {
            self.cancel_contour_preview();
            return;
        }
        if response.drag_started_by(PointerButton::Primary) {
            self.cancel_contour_preview();
            let origin = press.map(|o| self.view.to_page(o)).unwrap_or(p);
            if let Some(h) = self.contour_handle_at(origin) {
                self.contour_handle_drag = Some(h);
                self.contour_drag = Some(ContourDrag {
                    id: self.selection[0],
                    start: origin,
                    base: 0.0,
                });
            } else {
                self.begin_contour(origin);
            }
        }
        let released = response.drag_stopped_by(PointerButton::Primary);
        if response.dragged_by(PointerButton::Primary) || released {
            if let Some(dd) = self.contour_drag {
                if self.selection.as_slice() != [dd.id] {
                    self.cancel_contour_preview();
                    return;
                }
                if let Some(handle) = self.contour_handle_drag {
                    if let Some(shape) = self.doc().shape_on_page(dd.id) {
                        let st = self.contour_handles_settings(dd.id);
                        let h = ContourHandles::of(dd.id, &st, shape.bounds());
                        let mut q = if handle == ContourHandle::Steps {
                            h.steps.unwrap_or(h.end)
                        } else {
                            h.end
                        };
                        q.x += (p.x - dd.start.x) * if fine { 0.1 } else { 1.0 };
                        let free = if !fine && handle == ContourHandle::Offset {
                            self.free_contour_at(dd.id, h.end + (p - dd.start), st)
                        } else {
                            None
                        };
                        self.preview_contour(
                            dd.id,
                            free.unwrap_or_else(|| h.dragged(&st, handle, q)),
                        );
                    }
                } else if let Some(st) = (if fine {
                    None
                } else {
                    self.free_contour_at(dd.id, p, self.contour)
                })
                .or_else(|| self.contour_at(dd, p, fine))
                {
                    self.preview_contour(dd.id, st);
                }
            }
        }
        if released {
            self.commit_contour_preview();
        }
        if response.clicked_by(PointerButton::Primary) && self.contour_handle_at(p).is_none() {
            match self.hit_test_inside(p) {
                Some(id) => self.select(vec![id]),
                None => self.select(Vec::new()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{geometry::Rect, Fill};

    fn square(app: &mut App) -> ShapeId {
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square");
        app.run(Command::SetFill {
            shapes: vec![id],
            fill: Fill::Solid(Color::BLACK),
        });
        id
    }

    fn contour_of(app: &App, id: ShapeId) -> Option<Effect> {
        app.doc()
            .find_shape(id)?
            .effects
            .iter()
            .find(|e| is_contour(e))
            .cloned()
    }

    /// #3085: Both puts a contour on both sides of the object: the
    /// effect says so, its handles go outward, a drag keeps it on both
    /// sides, and the settings read it back.
    #[test]
    fn the_contour_can_go_both_ways() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.select(vec![id]);
        app.contour.direction = ContourDirection::Both;
        app.add_contour();
        let Some(e @ Effect::Contour { both: true, .. }) = contour_of(&app, id) else {
            panic!("a contour on both sides");
        };
        let mut s = ContourSettings::default();
        s.take(&e);
        assert_eq!(s.direction, ContourDirection::Both);
        let b = app.doc().find_shape(id).expect("square").bounds();
        assert_eq!(ContourHandles::of(id, &s, b).dir, 1.0);
        // A drag toward the middle keeps both sides.
        assert!(app.begin_contour(Point::new(19.0, 10.0)));
        app.drag_contour(Point::new(13.0, 10.0));
        app.contour_drag = None;
        assert!(matches!(
            contour_of(&app, id),
            Some(Effect::Contour { both: true, .. })
        ));
        assert_eq!(app.contour.direction, ContourDirection::Both);
        // Drawn on both sides.
        let shape = app.doc().find_shape(id).expect("square");
        let ev = tracedraw_core::live::evaluate(shape);
        assert!(!ev.below.is_empty() && !ev.above.is_empty());
    }

    /// A contour dragged onto the edge of a neighbouring object stops on
    /// it: it reaches as far as that edge lies from the object (#4084: it
    /// ran past the edge). Away from any edge the drag sets it as before.
    #[test]
    fn a_contour_dragged_to_a_neighbour_stops_on_its_edge() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.new_shape(ShapeKind::Rect {
            rect: Rect::new(26.0, 0.0, 46.0, 20.0),
            radius: 0.0,
            corners: None,
        })
        .expect("neighbour");
        app.select(vec![id]);
        app.contour.direction = ContourDirection::Outside;
        app.contour.steps = 1;
        let tol = app.object_pick_tol();
        assert!(app.begin_contour(Point::new(19.5, 10.0)));
        app.drag_contour(Point::new(26.0 + tol * 0.5, 10.3));
        app.contour_drag = None;
        let Some(Effect::Contour { offset, outside: true, .. }) = contour_of(&app, id) else {
            panic!("an outside contour");
        };
        assert!((offset - 6.0).abs() < 0.05, "reaches the edge 6 mm away: {offset}");
        // Off any edge: as far as the pointer moved away from the middle.
        app.clear_contour();
        assert!(app.begin_contour(Point::new(10.0, 19.5)));
        app.drag_contour(Point::new(10.0, 19.5 + tol * 3.0 + 2.0));
        app.contour_drag = None;
        let Some(Effect::Contour { offset, .. }) = contour_of(&app, id) else {
            panic!("a contour");
        };
        assert!((offset - (tol * 3.0 + 2.0)).abs() < 0.05, "{offset}");
    }

    /// A picture takes a contour (#3245), drawn round its opaque pixels;
    /// before, pictures were left out of Apply and of a drag.
    #[test]
    fn a_picture_takes_a_contour() {
        let mut app = App::headless();
        let img = image::RgbaImage::from_fn(60, 60, |x, y| {
            let a = if (15..45).contains(&x) && (15..45).contains(&y) { 255 } else { 0 };
            image::Rgba([200, 40, 40, a])
        });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("png");
        let id = app
            .new_shape(ShapeKind::Bitmap {
                rect: Rect::new(0.0, 0.0, 60.0, 60.0),
                width_px: 60,
                height_px: 60,
                png: png.into(),
                fx: None,
            })
            .expect("picture");
        app.select(vec![id]);
        app.contour.direction = ContourDirection::Outside;
        app.add_contour();
        assert!(contour_of(&app, id).is_some(), "the picture has a contour");
        let shape = app.doc().find_shape(id).expect("picture");
        let ev = tracedraw_core::live::evaluate(shape);
        let b = tracedraw_core::geometry::Shape::bounding_box(&ev.below[0].page_path());
        assert!(b.x0 > 5.0 && b.x1 < 55.0, "round the opaque square: {b:?}");
        app.clear_contour();
        assert!(app.begin_contour(Point::new(30.0, 30.0)));
        app.contour_drag = None;
        // #5147: Clip Into Contour puts the picture inside its contour,
        // which becomes a clip frame of its own, in one undo step.
        app.select(vec![id]);
        app.add_contour();
        let steps = app.engine.history_labels().0.len();
        app.clip_into_contour();
        assert_eq!(app.engine.history_labels().0.len(), steps + 1);
        let frame = app.selection[0];
        assert_ne!(frame, id);
        let f = app.doc().find_shape(frame).expect("frame");
        let ShapeKind::ClipFrame { contents, .. } = &f.kind else {
            panic!("a clip frame: {:?}", f.kind);
        };
        assert_eq!(contents.len(), 1);
        assert!(contents[0].effects.iter().all(|e| !is_contour(e)));
        let fb = f.bounds();
        assert!(fb.x0 > 5.0 && fb.x1 < 55.0, "the contour's outline: {fb:?}");
        app.undo();
        assert!(contour_of(&app, id).is_some());
    }

    /// A group takes a contour (#3245): Apply on a selected group puts
    /// the contour on the group, drawn round its objects, and a drag on
    /// the group starts one.
    #[test]
    fn a_group_takes_a_contour() {
        let mut app = App::headless();
        let a = square(&mut app);
        let b = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(30.0, 0.0, 50.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("second");
        app.select(vec![a, b]);
        app.group_selection();
        let g = app.selection[0];
        assert!(matches!(
            app.doc().find_shape(g).expect("group").kind,
            ShapeKind::Group { .. }
        ));
        app.contour.direction = ContourDirection::Outside;
        app.add_contour();
        assert!(contour_of(&app, g).is_some(), "the group has a contour");
        let shape = app.doc().find_shape(g).expect("group");
        let ev = tracedraw_core::live::evaluate(shape);
        assert!(!ev.below.is_empty(), "drawn round the group");
        // Cleared, then started again by a drag on the group.
        app.clear_contour();
        assert!(contour_of(&app, g).is_none());
        assert!(app.begin_contour(Point::new(10.0, 10.0)));
        assert_eq!(app.selection, vec![g]);
    }

    #[test]
    fn a_drag_draws_a_live_contour() {
        let mut app = App::headless();
        let id = square(&mut app);
        let steps = app.engine.history_labels().0.len();
        // From the edge outward by 6 mm: outside, 3 steps of 2 mm.
        assert!(app.begin_contour(Point::new(19.0, 10.0)));
        app.drag_contour(Point::new(22.0, 10.0));
        app.drag_contour(Point::new(25.0, 10.0));
        app.contour_drag = None;
        assert_eq!(app.engine.history_labels().0.len(), steps + 1);
        let Some(Effect::Contour {
            outside,
            offset,
            steps: n,
            corners,
            ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert!(outside);
        assert_eq!(n, 3);
        assert!((offset - 2.0).abs() < 1e-9);
        assert_eq!(corners, Some(Join::Miter));
        // Toward the middle, past where the contour was: inside.
        assert!(app.begin_contour(Point::new(19.0, 10.0)));
        app.drag_contour(Point::new(10.5, 10.0));
        app.contour_drag = None;
        assert!(matches!(
            contour_of(&app, id),
            Some(Effect::Contour { outside: false, .. })
        ));
        assert!(!app.begin_contour(Point::new(500.0, 500.0)));
    }

    /// #4364: a second drag moves the contour on from where the first
    /// left it, and Shift moves it a tenth as far as the pointer.
    #[test]
    fn a_second_drag_goes_on_from_the_contour() {
        let mut app = App::headless();
        let id = square(&mut app);
        let total = |app: &App| match contour_of(app, id) {
            Some(Effect::Contour {
                offset,
                steps,
                outside,
                ..
            }) => offset * f64::from(steps) * if outside { 1.0 } else { -1.0 },
            _ => f64::NAN,
        };
        assert!(app.begin_contour(Point::new(19.0, 10.0)));
        app.drag_contour(Point::new(25.0, 10.0));
        app.contour_drag = None;
        assert!((total(&app) - 6.0).abs() < 1e-9, "{}", total(&app));
        // One more millimetre out, from anywhere on the object.
        assert!(app.begin_contour(Point::new(15.0, 10.0)));
        app.drag_contour(Point::new(16.0, 10.0));
        app.contour_drag = None;
        assert!((total(&app) - 7.0).abs() < 1e-9, "{}", total(&app));
        // Back in by 2 mm with Shift: a fifth of a millimetre.
        assert!(app.begin_contour(Point::new(15.0, 10.0)));
        app.drag_contour_with(Point::new(13.0, 10.0), true);
        app.contour_drag = None;
        assert!((total(&app) - 6.8).abs() < 1e-9, "{}", total(&app));
    }

    /// Break Apart (Ctrl+K, the context menu) on a contour: Break Contour
    /// Group Apart. The object stays, without its contour, and the rings
    /// come out beside it, grouped when there are several (#424).
    #[test]
    fn break_apart_breaks_a_contour_group() {
        for (steps, children) in [(3u32, 3usize), (1, 0)] {
            let mut app = App::headless();
            let id = square(&mut app);
            app.select(vec![id]);
            app.contour.direction = ContourDirection::Inside;
            app.contour.steps = steps;
            app.add_contour();
            assert_eq!(
                app.effect_group_to_break(),
                Some("menu.object.break_contour_apart")
            );
            assert_eq!(app.break_apart_label(), "menu.object.break_contour_apart");
            app.break_apart();
            let s = app.doc().find_shape(id).expect("the object stays");
            assert!(s.effects.is_empty());
            assert_eq!(app.selection.len(), 2, "{:?}", app.selection);
            assert_eq!(app.selection[0], id);
            let other = app.doc().find_shape(app.selection[1]).expect("rings");
            match &other.kind {
                ShapeKind::Group { children: c } => assert_eq!(c.len(), children),
                _ => assert_eq!(children, 0, "one ring stays an object"),
            }
            assert_eq!(app.break_apart_label(), "menu.object.break_apart");
        }
    }

    /// Break Contour Group Apart keeps the object's place in the stack:
    /// an object that was above it stays above the object and its rings
    /// (#4948).
    #[test]
    fn break_apart_keeps_the_contour_below_an_object_above_it() {
        for steps in [1u32, 3] {
            let mut app = App::headless();
            let below = square(&mut app);
            let above = square(&mut app);
            app.select(vec![below]);
            app.contour.direction = ContourDirection::Outside;
            app.contour.steps = steps;
            app.add_contour();
            app.break_apart();
            let (layer, top) = app.doc().locate(above).expect("above");
            let shapes = &app.doc().layer(layer).expect("layer").shapes;
            assert_eq!(top, shapes.len() - 1, "the object above stays on top");
            for id in &app.selection {
                let (_, i) = app.doc().locate(*id).expect("piece");
                assert!(i < top, "a piece went above the other object");
            }
        }
    }

    /// The offset handle sets the distance, the steps handle the number
    /// of steps with the last step kept; each drag is one undo step and
    /// the contour follows every move (#1265).
    #[test]
    fn handles_drag_the_offset_and_the_steps() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.tool = crate::tools::Tool::Contour;
        app.select(vec![id]);
        app.add_contour();
        // Outside, 3 steps of 2 mm: from (20, 10) to (26, 10), the steps
        // handle at (22, 10).
        let h = app.contour_handles().expect("handles");
        assert_eq!((h.anchor.x, h.anchor.y), (20.0, 10.0));
        assert_eq!((h.end.x, h.end.y), (26.0, 10.0));
        assert_eq!(h.steps.map(|q| (q.x, q.y)), Some((22.0, 10.0)));
        assert_eq!(
            app.contour_handle_at(Point::new(26.0, 10.2)),
            Some(ContourHandle::Offset)
        );
        assert_eq!(
            app.contour_handle_at(Point::new(22.0, 10.0)),
            Some(ContourHandle::Steps)
        );
        assert_eq!(app.contour_handle_at(Point::new(40.0, 40.0)), None);
        // A press 11 screen pixels off still takes it (#2731), and a
        // larger pick distance in Options reaches further.
        let px = 1.0 / f64::from(app.view.zoom().max(1e-6));
        assert_eq!(
            app.contour_handle_at(Point::new(26.0, 10.0 + 11.0 * px)),
            Some(ContourHandle::Offset)
        );
        assert_eq!(
            app.contour_handle_at(Point::new(26.0, 10.0 + 18.0 * px)),
            None
        );
        app.settings.nodes.pick_distance = 20.0;
        assert_eq!(
            app.contour_handle_at(Point::new(26.0, 10.0 + 18.0 * px)),
            Some(ContourHandle::Offset)
        );
        app.settings.nodes.pick_distance = 6.0;
        let steps = app.engine.history_labels().0.len();
        // The offset handle to 32 mm: 3 steps of 4 mm, live at each move.
        app.drag_contour_handle(ContourHandle::Offset, Point::new(29.0, 10.0), false);
        let Some(Effect::Contour { offset, .. }) = contour_of(&app, id) else {
            panic!("a contour");
        };
        assert!((offset - 3.0).abs() < 1e-9);
        app.drag_contour_handle(ContourHandle::Offset, Point::new(32.0, 9.0), true);
        let Some(Effect::Contour {
            offset, steps: n, ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert!((offset - 4.0).abs() < 1e-9);
        assert_eq!(n, 3);
        assert_eq!(app.engine.history_labels().0.len(), steps + 1);
        // The steps handle 2 mm from the edge: 6 steps of 2 mm, the last
        // one still at 12 mm.
        app.drag_contour_handle(ContourHandle::Steps, Point::new(22.0, 10.0), false);
        let Some(Effect::Contour {
            offset, steps: n, ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert_eq!(n, 6);
        assert!((offset - 2.0).abs() < 1e-9);
        assert_eq!(app.engine.history_labels().0.len(), steps + 2);
        // One undo takes the whole steps drag back.
        let _ = app.engine.undo();
        let Some(Effect::Contour {
            offset, steps: n, ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert_eq!((n, offset), (3, 4.0));
        // Inside: the line runs into the object.
        app.sync_contour_settings();
        app.contour.direction = ContourDirection::Inside;
        app.apply_contour_settings();
        let h = app.contour_handles().expect("handles");
        assert_eq!((h.end.x, h.dir), (8.0, -1.0));
        app.drag_contour_handle(ContourHandle::Offset, Point::new(14.0, 10.0), false);
        let Some(Effect::Contour {
            offset, outside, ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert!(!outside);
        assert!((offset - 2.0).abs() < 1e-9);
        // To centre: one handle, the offset itself.
        app.contour.direction = ContourDirection::ToCenter;
        app.apply_contour_settings();
        let h = app.contour_handles().expect("handles");
        assert!(h.steps.is_none());
        assert_eq!(h.end.x, 18.0);
        // No handles with another tool or without a contour.
        app.tool = crate::tools::Tool::Pick;
        assert!(app.contour_handles().is_none());
        app.tool = crate::tools::Tool::Contour;
        app.clear_contour();
        assert!(app.contour_handles().is_none());
    }

    /// Where the two handles lie on each other (one step, or steps a few
    /// pixels apart) a press takes the offset handle, and the steps handle
    /// pulled onto the edge keeps its steps a few pixels apart (#6546: a
    /// press on the end of the line took the steps handle, and a drag in
    /// made hundreds of steps that held the program for minutes).
    #[test]
    fn handles_lying_on_each_other_take_the_offset_and_steps_stay_apart() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.tool = crate::tools::Tool::Contour;
        app.select(vec![id]);
        app.contour.steps = 1;
        app.contour.offset = 0.5;
        app.add_contour();
        let px = 1.0 / f64::from(app.view.zoom().max(1e-6));
        // One step: both handles at (20.5, 10).
        let h = app.contour_handles().expect("handles");
        assert_eq!(h.steps, Some(h.end));
        assert_eq!(
            app.contour_handle_at(Point::new(20.5, 10.0)),
            Some(ContourHandle::Offset)
        );
        // Three steps a pixel apart: the end of the line is the offset
        // handle, the steps handle only where it is clearly nearer.
        app.contour.steps = 3;
        app.contour.offset = px;
        app.apply_contour_settings();
        let h = app.contour_handles().expect("handles");
        assert_eq!(app.contour_handle_at(h.end), Some(ContourHandle::Offset));
        // CD Draw keeps the steps grip clear of the offset square, so it is
        // taken where it is drawn.
        let near_steps = h
            .step_grip(app.view.zoom(), app.contour_grip_side())
            .expect("steps grip");
        assert_eq!(
            app.contour_handle_at(near_steps),
            Some(ContourHandle::Steps)
        );
        // The steps handle pulled onto the edge: steps 3 pixels apart at
        // the least, not 999.
        app.contour.steps = 2;
        app.contour.offset = 30.0 * px;
        app.apply_contour_settings();
        app.drag_contour_handle(ContourHandle::Steps, Point::new(20.0, 10.0), false);
        let Some(Effect::Contour {
            offset, steps: n, ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert_eq!(n, 20);
        assert!((offset - 3.0 * px).abs() < 1e-9);
    }

    #[test]
    fn the_bar_edits_the_selected_contour() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.select(vec![id]);
        app.contour.direction = ContourDirection::ToCenter;
        app.add_contour();
        app.sync_contour_settings();
        assert_eq!(app.contour.direction, ContourDirection::ToCenter);
        app.contour.corners = Join::Round;
        app.contour.accel_colors = 0.5;
        // The last fill colour, for fountain fills (#1265).
        app.contour.fill_end_to = Color::BLACK;
        app.apply_contour_settings();
        let Some(Effect::Contour {
            to_center,
            corners,
            accel_colors,
            fill_end_to,
            ..
        }) = contour_of(&app, id)
        else {
            panic!("a contour");
        };
        assert!(to_center);
        assert_eq!(corners, Some(Join::Round));
        assert_eq!(accel_colors, 0.5);
        assert_eq!(fill_end_to, Some(Color::BLACK));
        app.contour = ContourSettings::default();
        app.sync_contour_settings();
        assert_eq!(app.contour.fill_end_to, Color::BLACK);
        app.clear_contour();
        assert!(contour_of(&app, id).is_none());
        // Settings from an older contour and odd values.
        let mut s = ContourSettings::default();
        s.take(&Effect::Contour {
            steps: 5000,
            offset: f64::NAN,
            outside: false,
            to_center: false,
            both: false,
            fill_to: Color::BLACK,
            outline_to: None,
            fill_end_to: None,
            color_blend: 9,
            corners: None,
            accel_objects: 3.0,
            accel_colors: 0.0,
        });
        assert_eq!(s.direction, ContourDirection::Inside);
        assert_eq!((s.steps, s.offset, s.color_blend), (999, 2.0, 2));
        assert_eq!((s.corners, s.accel_objects), (Join::Round, 1.0));
    }

    #[test]
    fn contour_preview_is_transient_and_commits_once() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.tool = crate::tools::Tool::Contour;
        app.select(vec![id]);
        let before = app.engine.history_labels().0.len();
        let mut st = ContourSettings::default();
        app.preview_contour(id, st);
        assert_eq!(app.contour_preview.as_ref().unwrap().paths.len(), 1);
        assert_eq!(app.contour_handles().unwrap().end.x, 26.0);
        assert!(contour_of(&app, id).is_none());
        app.cancel_contour_preview();
        assert!(app.contour_handles().is_none());
        assert_eq!(app.engine.history_labels().0.len(), before);
        app.preview_contour(id, st);
        st.offset = 3.0;
        app.preview_contour(id, st);
        app.commit_contour_preview();
        assert_eq!(app.contour_handles().unwrap().end.x, 29.0);
        assert_eq!(app.engine.history_labels().0.len(), before + 1);
        app.engine.undo().unwrap();
        assert!(contour_of(&app, id).is_none());
    }

    #[test]
    fn contour_one_step_square_is_accessible_and_crosses_the_edge() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.tool = crate::tools::Tool::Contour;
        app.select(vec![id]);
        app.contour.steps = 1;
        app.add_contour();
        let h = app.contour_handles().unwrap();
        let grip = h
            .step_grip(app.view.zoom(), app.contour_grip_side())
            .unwrap();
        assert_eq!(app.contour_handle_at(h.end), Some(ContourHandle::Offset));
        assert_eq!(app.contour_handle_at(grip), Some(ContourHandle::Steps));
        let st = h.dragged(&app.contour, ContourHandle::Offset, Point::new(17.0, 10.0));
        assert_eq!(st.direction, ContourDirection::Inside);
        assert_eq!(st.offset, 3.0);
        app.preview_contour(id, st);
        app.cancel_contour_preview();
        assert_eq!(app.contour_handles().unwrap().end, h.end);
    }

    #[test]
    fn contour_free_motion_crosses_both_sides_repeatedly() {
        let mut app = App::headless();
        let id = square(&mut app);
        app.select(vec![id]);
        let mut st = ContourSettings::default();
        for (x, y, inside, total) in [
            (26.0, 10.0, false, 6.0),
            (16.0, 10.0, true, 4.0),
            (2.0, 10.0, true, 2.0),
            (-3.0, 10.0, false, 3.0),
            (9.0, 19.0, true, 1.0),
            (9.0, 25.0, false, 5.0),
        ] {
            st = app.free_contour_at(id, Point::new(x, y), st).unwrap();
            assert_eq!(st.direction == ContourDirection::Inside, inside);
            assert!((st.total_mm() - total).abs() < 1e-6);
        }
        st.set_total_mm(7.5);
        assert_eq!(st.offset, 2.5);
    }
}

#[cfg(test)]
mod clip_frame_nodes_tests {
    use super::*;
    use crate::app::App;
    use tracedraw_core::geometry::Rect;

    fn frame_path(app: &App, clip: ShapeId) -> tracedraw_core::geometry::BezPath {
        let f = app.doc().find_shape(clip).expect("clip frame");
        let ShapeKind::ClipFrame { frame, .. } = &f.kind else {
            panic!("a clip frame: {:?}", f.kind);
        };
        let ShapeKind::Path { path, .. } = &frame.kind else {
            panic!("a curve: {:?}", frame.kind);
        };
        path.clone()
    }

    /// #5319: the frame Clip Into Contour makes is a curve, and with the
    /// clip frame selected the Shape tool's curve commands reach it: Add
    /// Node to Every Segment, Reverse, Select All Nodes and then Delete.
    /// Before, they looked at the clip frame itself, which has no nodes,
    /// and the property bar offered Convert to Curves instead.
    #[test]
    fn the_frame_of_clip_into_contour_takes_node_commands() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square");
        app.select(vec![id]);
        app.contour.direction = ContourDirection::Outside;
        app.add_contour();
        app.clip_into_contour();
        let clip = app.selection[0];
        app.tool = crate::tools::Tool::Shape;
        let target = app.node_target(clip);
        assert_ne!(target, clip);
        assert!(app.can_add_node_every_segment());
        let before = frame_path(&app, clip).elements().len();
        app.add_node_every_segment();
        let more = frame_path(&app, clip);
        assert!(more.elements().len() > before, "{more:?}");
        app.reverse_selected_curves();
        assert_ne!(frame_path(&app, clip), more, "reversed");
        app.select_all_nodes();
        let all = app.node_selection.len();
        assert!(all > 4);
        assert!(app.node_selection.iter().all(|(s, _)| *s == target));
        app.node_selection.truncate(2);
        app.delete_nodes_or_selection();
        let left = tracedraw_core::nodes::nodes(&frame_path(&app, clip)).len();
        assert_eq!(left, all - 2);
    }
}
