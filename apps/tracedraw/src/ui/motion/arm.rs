//! Two rigid links. A pose becomes two ordinary local rotation keys.
//! Draft coordinates are in page millimetres, Y upwards.
use super::{tr, App, Clip, NumField, Point, ShapeId, Ui, Vec2, BLUE, GOLD};
use egui::{pos2, vec2, Sense};

#[derive(Clone, Copy)]
pub(super) struct Draft {
    ids: [ShapeId; 2],
    frame: u32,
    revision: u64,
    rest: [Point; 3],
    angles: [f64; 2],
    target: Point,
    manual: bool,
    flip: bool,
}
fn direction(v: Vec2) -> f64 {
    v.y.atan2(v.x).to_degrees()
}
fn nearest(a: f64, reference: f64) -> f64 {
    reference + (a - reference + 180.).rem_euclid(360.) - 180.
}
fn rotate(v: Vec2, a: f64) -> Vec2 {
    let (s, c) = a.to_radians().sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}
impl Draft {
    fn new(
        ids: [ShapeId; 2],
        frame: u32,
        revision: u64,
        rest: [Point; 3],
        angles: [f64; 2],
    ) -> Self {
        let mut d = Self {
            ids,
            frame,
            revision,
            rest,
            angles,
            target: rest[2],
            manual: false,
            flip: false,
        };
        let [a, b, c] = d.fk();
        d.target = c;
        d.flip = (b - a).cross(c - b) < 0.;
        d
    }
    fn fk(&self) -> [Point; 3] {
        let [a, b, c] = self.rest;
        let [x, y] = self.angles;
        let joint = a + rotate(b - a, x);
        [a, joint, joint + rotate(c - b, x + y)]
    }
    fn valid(&self) -> bool {
        let [a, b, c] = self.rest;
        [a, b, c, self.target]
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite())
            && self.angles.iter().all(|x| x.is_finite())
            && a.distance(b) > 1e-6
            && b.distance(c) > 1e-6
    }
    // Project unreachable targets onto the annulus, never scale the parts.
    fn solve(&mut self) -> bool {
        if !self.valid() {
            return false;
        }
        let [a, b, c] = self.rest;
        let (u, v) = (b - a, c - b);
        let (l, r) = (u.hypot(), v.hypot());
        let t = self.target - a;
        let distance = t.hypot();
        let d = distance.clamp((l - r).abs(), l + r);
        let sign = if self.flip { -1. } else { 1. };
        let bend = sign
            * ((d * d - l * l - r * r) / (2. * l * r))
                .clamp(-1., 1.)
                .acos();
        let heading = if distance < 1e-10 {
            direction(u) + self.angles[0]
        } else {
            direction(t)
        };
        let shoulder = if d < 1e-10 {
            heading
        } else {
            heading - (r * bend.sin()).atan2(l + r * bend.cos()).to_degrees()
        };
        self.angles = [
            nearest(shoulder - direction(u), self.angles[0]),
            nearest(
                bend.to_degrees() + direction(u) - direction(v),
                self.angles[1],
            ),
        ];
        (distance - d).abs() < 1e-7
    }
    fn apply(&self, c: &mut Clip) -> bool {
        if !self.valid() || self.frame > c.end || !compatible(c, self.ids) {
            return false;
        }
        let [a, b] = self.ids;
        if let Some(tip) = c.track(b).and_then(|t| t.arm_tip) {
            if tip != self.rest[2]
                || c.track(a).and_then(|t| t.pivot) != Some(self.rest[0])
                || c.track(b).and_then(|t| t.pivot) != Some(self.rest[1])
            {
                return false;
            }
        }
        for (i, id) in self.ids.into_iter().enumerate() {
            let t = c.track_mut(id);
            t.pivot = Some(self.rest[i]);
            if i == 1 {
                t.parent = Some(a);
                t.arm_tip = Some(self.rest[2]);
            }
            if self.frame > 0 && t.keys.is_empty() {
                t.keys.insert(0, Default::default());
            }
            let mut pose = t.at(self.frame);
            pose.deg = self.angles[i];
            t.keys.insert(self.frame, pose);
        }
        true
    }
}
fn compatible(c: &Clip, ids: [ShapeId; 2]) -> bool {
    let [a, b] = ids;
    if a == b {
        return false;
    }
    let existing = c.track(b).is_some_and(|t| t.arm_tip.is_some());
    ids.iter().all(|&id| {
        c.track(id).map_or(!existing, |t| {
            t.gear.is_none()
                && t.path.is_none()
                && t.limits.is_none()
                && if existing {
                    t.pivot.is_some()
                        && t.parent == if id == b { Some(a) } else { None }
                        && t.keys
                            .values()
                            .all(|p| p.x == 0. && p.y == 0. && p.scale == 100.)
                } else {
                    t.parent.is_none() && t.pivot.is_none() && t.keys.is_empty()
                }
        })
    })
}
fn point_fields(ui: &mut Ui, label: &str, p: &mut Point) {
    ui.label(tr(label));
    for v in [&mut p.x, &mut p.y] {
        ui.add(NumField::new(v).width(78.).range(-1e6..=1e6));
    }
    ui.end_row();
}
pub(super) fn panel(app: &mut App, ui: &mut Ui, c: &mut Clip) {
    ui.weak(tr("anim.arm_help"));
    let &[a, b] = app.selection.as_slice() else {
        return;
    };
    let ids = [a, b];
    if !compatible(c, ids) {
        ui.label(tr("anim.arm_busy"));
        return;
    }
    let center = |id| {
        app.doc()
            .shape(id)
            .ok()
            .filter(|(layer, s)| {
                !layer.locked
                    && layer.visible
                    && !s.locked
                    && s.visible
                    && app.doc().page(app.page).is_ok_and(|p| {
                        p.layers
                            .iter()
                            .any(|l| l.id == layer.id && l.shapes.iter().any(|o| o.id == id))
                    })
            })
            .map(|(_, s)| s.bounds().center())
    };
    let (Some(x), Some(y)) = (center(a), center(b)) else {
        ui.label(tr("anim.arm_busy"));
        return;
    };
    let frame = app.motion.frame;
    let revision = app.engine.revision();
    let tip = c.track(b).and_then(|t| t.arm_tip);
    let fresh = {
        let v = (y - x) * 0.5;
        let rest = [
            c.track(a).and_then(|t| t.pivot).unwrap_or(x - v),
            c.track(b).and_then(|t| t.pivot).unwrap_or(x + v),
            tip.unwrap_or(y + v),
        ];
        Draft::new(
            ids,
            frame,
            revision,
            rest,
            ids.map(|id| c.track(id).map_or(0., |t| t.at(frame).deg)),
        )
    };
    let mut d = app
        .motion
        .arm
        .filter(|d| d.ids == ids && d.frame == frame && d.revision == revision)
        .unwrap_or(fresh);
    ui.strong(format!(
        "#{}  /  #{}   ·   {} {}",
        a.0,
        b.0,
        tr("anim.frame"),
        frame
    ));
    ui.add_enabled_ui(tip.is_none(), |ui| {
        egui::Grid::new("arm_rest").show(ui, |ui| {
            ui.label("mm");
            ui.label("X");
            ui.label("Y");
            ui.end_row();
            for (key, pt) in ["anim.base", "anim.elbow", "anim.tip"]
                .into_iter()
                .zip(&mut d.rest)
            {
                point_fields(ui, key, pt);
            }
        });
    });
    ui.horizontal(|ui| {
        ui.selectable_value(&mut d.manual, false, tr("anim.ik"));
        ui.selectable_value(&mut d.manual, true, tr("anim.fk"));
    });
    if d.manual {
        for (i, key) in ["anim.base", "anim.elbow"].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(tr(key));
                ui.add(
                    NumField::new(&mut d.angles[i])
                        .width(110.)
                        .range(-1e6..=1e6)
                        .suffix("°"),
                );
            });
        }
        let [a, b, c] = d.fk();
        d.target = c;
        d.flip = (b - a).cross(c - b) < 0.;
    } else {
        egui::Grid::new("arm_target").show(ui, |ui| point_fields(ui, "anim.target", &mut d.target));
        ui.checkbox(&mut d.flip, tr("anim.flip_arm"));
    }
    if !d.valid() {
        ui.label(tr("anim.arm_invalid"));
        app.motion.arm = Some(d);
        return;
    }
    let (rect, res) = ui.allocate_exact_size(
        vec2(ui.available_width().max(60.), 204.),
        Sense::click_and_drag(),
    );
    let origin = rect.center();
    let [root, joint, end] = d.rest;
    let radius = root.distance(joint) + joint.distance(end);
    let scale = 0.44 * rect.width().min(rect.height()) as f64 / radius;
    let map = |pt: Point| {
        pos2(
            origin.x + ((pt.x - root.x) * scale) as f32,
            origin.y - ((pt.y - root.y) * scale) as f32,
        )
    };
    if !d.manual && (res.dragged() || res.clicked()) {
        if let Some(p) = res.interact_pointer_pos() {
            d.target = root
                + Vec2::new(
                    (p.x - origin.x) as f64 / scale,
                    (origin.y - p.y) as f64 / scale,
                );
        }
    }
    let reached = d.manual || d.solve();
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4., ui.visuals().extreme_bg_color);
    p.circle_stroke(
        origin,
        (radius * scale) as f32,
        (1., ui.visuals().weak_text_color()),
    );
    let pts = d.fk().map(map);
    for i in 0..2 {
        p.line_segment([pts[i], pts[i + 1]], (5., [BLUE, GOLD][i]));
    }
    for pt in pts {
        p.circle_filled(pt, 4., ui.visuals().text_color());
    }
    p.circle_stroke(map(d.target), 7., (1.5, GOLD));
    ui.label(format!("{:.2}°   /   {:.2}°", d.angles[0], d.angles[1]));
    if !reached {
        ui.label(tr("anim.unreachable"));
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("anim.arm_save")).clicked() && d.apply(c) {
            app.motion.preview = true;
            app.motion.playing = false;
        }
        if ui.button(tr("anim.arm_reset")).clicked() {
            d = fresh;
        }
    });
    app.motion.arm = Some(d);
}
#[cfg(test)]
mod tests {
    use super::super::{read, save, tests::rect, Project};
    use super::*;
    #[test]
    fn reach_flip_and_singularities() {
        let mut app = App::headless();
        let ids = [rect(&mut app, 10.), rect(&mut app, 20.)];
        let mut d = Draft::new(
            ids,
            0,
            0,
            [Point::new(0., 0.), Point::new(10., 0.), Point::new(20., 0.)],
            [0., 0.],
        );
        d.target = Point::new(10., 10.);
        assert!(d.solve());
        let joint = d.fk()[1];
        d.flip = true;
        assert!(d.solve());
        assert!(d.fk()[1].distance(joint) > 10.);
        for i in 0..=360 {
            d.target = Point::new(0., 0.) + rotate(Vec2::new(12., 0.), i as f64);
            assert!(d.solve());
            assert!(d.fk()[2].distance(d.target) < 1e-8);
        }
        d.target = Point::new(0., 0.);
        assert!(d.solve());
        assert!(d.fk()[2].distance(d.target) < 1e-8);
        d.rest[2] = Point::new(16., 0.);
        assert!(!d.solve());
        assert!((d.fk()[2].distance(d.target) - 4.).abs() < 1e-8);
        d.target = Point::new(50., 0.);
        assert!(!d.solve());
        assert!(d.fk()[2].distance(d.rest[2]) < 1e-8);
        d.rest[1] = Point::new(0., 0.);
        assert!(!d.solve());
    }
    #[test]
    fn paired_keys_share_joint_and_undo() {
        let mut app = App::headless();
        let ids = [rect(&mut app, 10.), rect(&mut app, 20.)];
        let rest = [
            Point::new(10., 15.),
            Point::new(20., 15.),
            Point::new(30., 15.),
        ];
        let mut d = Draft::new(ids, 12, 0, rest, [45., -70.]);
        let mut c = Clip::default();
        assert!(d.apply(&mut c));
        assert!(compatible(&c, ids));
        assert!(!compatible(&c, [ids[1], ids[0]]));
        for f in 0..=12 {
            let matrix = |id| c.evaluate(app.doc(), id, f, &mut vec![]).unwrap().0;
            assert!((matrix(ids[0]) * rest[1]).distance(matrix(ids[1]) * rest[1]) < 1e-8);
            if f == 12 {
                assert!((matrix(ids[1]) * rest[2]).distance(d.fk()[2]) < 1e-8);
            }
        }
        d.frame = 20;
        d.target = Point::new(10., 30.);
        assert!(d.solve() && d.apply(&mut c));
        assert_eq!(c.track(ids[0]).unwrap().keys.len(), 3);
        let before = c.clone();
        d.rest[0].x += 1.;
        assert!(!d.apply(&mut c) && c == before);
        save(&mut app, Project::default(), c);
        let restored = read(&app).unwrap();
        assert_eq!(
            restored.pages[0].1.track(ids[1]).unwrap().arm_tip,
            Some(rest[2])
        );
        app.undo();
        assert!(app.doc().metadata.animation_v1.is_none());
    }
}
