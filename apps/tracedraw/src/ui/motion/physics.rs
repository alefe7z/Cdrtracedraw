//! Bake rigid bodies into ordinary keys. Page coordinates are mm, Rapier uses SI.
use super::{tr, App, Clip, Document, NumField, PageId, Pose, ShapeId, Ui};
use rapier2d_f64::{parry::shape::ConvexPolygon, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Body {
    #[serde(default)]
    anchor: Option<[f64; 2]>,
    #[serde(default)]
    peer: Option<ShapeId>,
    fixed: bool,
    mass: f64,
    friction: f64,
    bounce: f64,
    vx: f64,
    vy: f64,
    rpm: f64,
}
impl Default for Body {
    fn default() -> Self {
        Self {
            anchor: None,
            peer: None,
            fixed: false,
            mass: 1.,
            friction: 0.5,
            bounce: 0.2,
            vx: 0.,
            vy: 0.,
            rpm: 0.,
        }
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct World {
    gravity: f64,
    items: Vec<(ShapeId, Body)>,
}
impl Default for World {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            items: vec![],
        }
    }
}
fn bake(doc: &Document, page: PageId, clip: &mut Clip) -> Result<(), String> {
    let world = &clip.world;
    if world.items.len() > 64
        || !world.items.iter().any(|(_, b)| !b.fixed)
        || !(1..=3600).contains(&clip.end)
        || !(1..=60).contains(&clip.fps)
        || !(0.0..=100.).contains(&world.gravity)
    {
        return Err(tr("anim.body_invalid"));
    }
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let mut moving = vec![];
    let mut links = vec![];
    let mut joints = ImpulseJointSet::new();
    for (id, config) in &world.items {
        let (layer, shape) = doc.shape(*id).map_err(|_| tr("anim.body_invalid"))?;
        if layer.locked
            || !layer.visible
            || shape.locked
            || !shape.visible
            || !doc
                .page(page)
                .is_ok_and(|pg| pg.layers.iter().any(|l| l.id == layer.id))
            || !crate::cut_tools::cuttable(shape)
        {
            return Err(tr("anim.body_invalid"));
        }
        if clip.track(*id).is_some_and(|t| {
            !t.keys.is_empty()
                || t.gear.is_some()
                || t.path.is_some()
                || t.parent.is_some()
                || t.pivot.is_some()
                || t.limits.is_some()
        }) {
            return Err(tr("anim.body_busy"));
        }
        if !(0.001..=10000.).contains(&config.mass)
            || !(0.0..=2.).contains(&config.friction)
            || !(0.0..=1.).contains(&config.bounce)
            || [config.vx, config.vy, config.rpm]
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 10000.)
        {
            return Err(tr("anim.body_invalid"));
        }
        let center = shape.bounds().center();
        let origin = Vector::new(center.x / 1000., center.y / 1000.);
        let pts: Vec<_> = tracedraw_core::shaping::contours(&shape.page_path())
            .into_iter()
            .flatten()
            .map(|[x, y]| Point::new((x - center.x) / 1000., (y - center.y) / 1000.))
            .collect();
        if pts.len() < 3
            || pts.len() > 20000
            || pts.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
            || !origin.x.is_finite()
            || !origin.y.is_finite()
        {
            return Err(tr("anim.body_invalid"));
        }
        let hull = ConvexPolygon::from_convex_hull(&pts).ok_or_else(|| tr("anim.body_invalid"))?;
        let collider = ColliderBuilder::new(SharedShape::new(hull))
            .mass(config.mass)
            .friction(config.friction)
            .restitution(config.bounce);
        let builder = if config.fixed {
            RigidBodyBuilder::fixed()
        } else {
            RigidBodyBuilder::dynamic()
                .ccd_enabled(true)
                .linvel(Vector::new(config.vx, config.vy) / 1000.)
                .angvel(config.rpm * std::f64::consts::TAU / 60.)
        };
        let handle = bodies.insert(builder.translation(origin).build());
        colliders.insert_with_parent(collider.build(), handle, &mut bodies);
        if !config.fixed {
            if let Some([x, y]) = config.anchor {
                if ![x, y].iter().all(|n| n.is_finite() && n.abs() <= 10000.) {
                    return Err(tr("anim.body_invalid"));
                }
                let offset = Vector::new(x, y) / 1000.;
                if let Some(peer) = config.peer {
                    if peer == *id {
                        return Err(tr("anim.bad_peer"));
                    }
                    links.push((handle, origin, offset, peer));
                } else {
                    let base = bodies.insert(
                        RigidBodyBuilder::fixed()
                            .translation(origin + offset)
                            .build(),
                    );
                    let joint = RevoluteJointBuilder::new().local_anchor2(Point::from(offset));
                    joints.insert(base, handle, joint, true);
                }
            }
            moving.push((
                *id,
                handle,
                origin,
                0.,
                0.,
                std::collections::BTreeMap::new(),
            ))
        }
    }
    for (handle, origin, offset, peer) in links {
        let Some((_, other, other_origin, _, _, _)) = moving.iter().find(|v| v.0 == peer) else {
            return Err(tr("anim.bad_peer"));
        };
        let joint = RevoluteJointBuilder::new()
            .local_anchor1(Point::from(origin + offset - *other_origin))
            .local_anchor2(Point::from(offset))
            .contacts_enabled(false);
        joints.insert(*other, handle, joint, true);
    }
    let mut pipeline = PhysicsPipeline::new();
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseMultiSap::new();
    let mut narrow = NarrowPhase::new();

    let mut multi = MultibodyJointSet::new();
    let mut ccd = CCDSolver::new();
    let steps = 120u32.div_ceil(clip.fps);
    let params = IntegrationParameters {
        dt: 1. / (clip.fps * steps) as f64,
        ..Default::default()
    };
    for f in 0..=clip.end {
        if f > 0 {
            for _ in 0..steps {
                pipeline.step(
                    &Vector::new(0., -world.gravity),
                    &params,
                    &mut islands,
                    &mut broad,
                    &mut narrow,
                    &mut bodies,
                    &mut colliders,
                    &mut joints,
                    &mut multi,
                    &mut ccd,
                    None,
                    &(),
                    &(),
                );
                for (_, handle, _, previous, accumulated, _) in &mut moving {
                    let angle = bodies[*handle].rotation().angle().to_degrees();
                    *accumulated += (angle - *previous + 180.0_f64).rem_euclid(360.) - 180.;
                    *previous = angle;
                }
            }
        }
        for (_, handle, start, _, angle, keys) in &mut moving {
            let delta = (*bodies[*handle].translation() - *start) * 1000.;
            if !delta.x.is_finite() || !delta.y.is_finite() || !angle.is_finite() {
                return Err(tr("anim.body_invalid"));
            }
            keys.insert(
                f,
                Pose {
                    x: delta.x,
                    y: delta.y,
                    deg: *angle,
                    ..Default::default()
                },
            );
        }
    }
    for (id, _, _, _, _, keys) in moving {
        clip.track_mut(id).keys = keys;
    }
    Ok(())
}
pub(super) fn panel(app: &mut App, ui: &mut Ui, c: &mut Clip, id: ShapeId) {
    ui.strong(tr("menu.anim.physics"));
    ui.weak(tr("anim.hull"));
    let world = &mut c.world;
    let index = world.items.iter().position(|x| x.0 == id);
    ui.horizontal_wrapped(|ui| {
        for (i, key) in ["anim.off", "anim.mobile", "anim.fixed"].iter().enumerate() {
            let state = index.map_or(0, |j| 1 + usize::from(world.items[j].1.fixed));
            if ui.selectable_label(i == state, tr(key)).clicked() && state != i {
                if i == 0 {
                    world.items.retain(|x| x.0 != id)
                } else if let Some(j) = index {
                    world.items[j].1.fixed = i == 2
                } else {
                    world.items.push((
                        id,
                        Body {
                            fixed: i == 2,
                            ..Default::default()
                        },
                    ))
                }
                break;
            }
        }
    });
    let peers: Vec<_> = world
        .items
        .iter()
        .filter(|(key, b)| *key != id && !b.fixed)
        .map(|(key, _)| *key)
        .collect();
    if let Some((_, b)) = world.items.iter_mut().find(|x| x.0 == id && !x.1.fixed) {
        let mut pinned = b.anchor.is_some();
        if ui.checkbox(&mut pinned, tr("anim.hinge")).changed() {
            b.anchor = pinned.then_some([0., 0.]);
            b.peer = None;
        }
        if pinned {
            egui::ComboBox::from_label(tr("anim.connected"))
                .selected_text(
                    b.peer
                        .map_or_else(|| tr("anim.world"), |k| format!("#{}", k.0)),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut b.peer, None, tr("anim.world"));
                    for key in &peers {
                        ui.selectable_value(&mut b.peer, Some(*key), format!("#{}", key.0));
                    }
                });
            if b.peer.is_some_and(|k| !peers.contains(&k)) {
                ui.label(tr("anim.bad_peer"));
            }
            ui.weak(tr("anim.pinhelp"));
        }
    }
    egui::Grid::new("body_properties")
        .spacing([8., 8.])
        .show(ui, |ui| {
            let mut field = |label: &str, v: &mut f64, min: f64, max: f64, unit: &str| {
                ui.label(tr(label));
                ui.add(NumField::new(v).width(114.).range(min..=max).suffix(unit));
                ui.end_row();
            };
            field("anim.gravity", &mut world.gravity, 0., 100., " m/s²");
            if let Some((_, b)) = world.items.iter_mut().find(|x| x.0 == id) {
                field("anim.friction", &mut b.friction, 0., 2., "");
                field("anim.bounce", &mut b.bounce, 0., 1., "");
                if !b.fixed {
                    if let Some([x, y]) = &mut b.anchor {
                        field("anim.pin_x", x, -10000., 10000., " mm");
                        field("anim.pin_y", y, -10000., 10000., " mm");
                    }
                    field("anim.mass", &mut b.mass, 0.001, 10000., " kg");
                    field("anim.vx", &mut b.vx, -10000., 10000., " mm/s");
                    field("anim.vy", &mut b.vy, -10000., 10000., " mm/s");
                    field("anim.rpm", &mut b.rpm, -3000., 3000., " rpm");
                }
            }
        });
    ui.separator();
    ui.label(format!("{}  {}", tr("anim.bodies"), world.items.len()));
    if ui.button(tr("anim.reset_bodies")).clicked() {
        world.items.clear();
    }
    if ui
        .add(egui::Button::new(tr("anim.bake")).selected(true))
        .clicked()
    {
        match bake(app.doc(), app.page, c) {
            Ok(()) => {
                app.motion.frame = 0;
                app.motion.preview = true;
                app.motion.playing = true;
                app.status = tr("anim.baked");
            }
            Err(e) => app.status = e,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{geometry::Rect, ShapeKind};
    #[test]
    fn moving_hinge() {
        let mut app = App::headless();
        let a = super::super::tests::rect(&mut app, 10.);
        let b = super::super::tests::rect(&mut app, 20.);
        let mut c = Clip {
            end: 10,
            ..Default::default()
        };
        c.world.items.push((
            b,
            Body {
                anchor: Some([-5., 0.]),
                peer: Some(a),
                ..Default::default()
            },
        ));
        assert!(bake(app.doc(), app.page, &mut c).is_err());
        assert!(c.tracks.is_empty());
        c.world.items.push((
            a,
            Body {
                vy: 50.,
                ..Default::default()
            },
        ));
        bake(app.doc(), app.page, &mut c).unwrap();
        for f in 0..=10 {
            let pivot = tracedraw_core::geometry::Point::new(20., 15.);
            let at = |id| c.evaluate(app.doc(), id, f, &mut vec![]).unwrap().0 * pivot;
            assert!(at(a).distance(at(b)) < 0.2);
        }
        assert!(c.track(a).unwrap().at(10).deg.abs() > 1.);
    }
    #[test]
    fn pin_drives_pendulum() {
        let mut app = App::headless();
        let id = super::super::tests::rect(&mut app, 10.);
        let mut c = Clip {
            end: 4,
            ..Default::default()
        };
        c.world.items.push((
            id,
            Body {
                anchor: Some([-20., 0.]),
                ..Default::default()
            },
        ));
        bake(app.doc(), app.page, &mut c).unwrap();
        let pose = c.track(id).unwrap().at(4);
        assert!(pose.deg.abs() > 1.);
        let angle = pose.deg.to_radians();
        assert!((pose.x + 20. - 20. * angle.cos()).hypot(pose.y - 20. * angle.sin()) < 1.);
    }
    #[test]
    fn gravity_floor_and_existing_keys() {
        let mut app = App::headless();
        let mut rect = |x, y, w, h| {
            app.new_shape(ShapeKind::Rect {
                rect: Rect::new(x, y, x + w, y + h),
                radius: 0.,
                corners: None,
            })
            .unwrap()
        };
        let floor = rect(0., 0., 160., 10.);
        let block = rect(60., 100., 20., 20.);
        let mut c = Clip {
            end: 30,
            ..Default::default()
        };
        c.world.items = vec![
            (
                floor,
                Body {
                    fixed: true,
                    ..Default::default()
                },
            ),
            (block, Body::default()),
        ];
        bake(app.doc(), app.page, &mut c).unwrap();
        let t = c.track(block).unwrap();
        assert_eq!(t.keys.len(), 31);
        assert_eq!(t.at(0).y, 0.);
        assert!(t.at(3).y < -30.);
        assert!((t.at(30).y + 90.).abs() < 3., "{}", t.at(30).y);
        let saved = c.clone();
        assert!(bake(app.doc(), app.page, &mut c).is_err());
        assert!(saved == c);
    }
}
