//! Independent copies of the selected vector. No mutation until confirmation.
mod repeater_path;
mod repeater_radial;
mod repeater_scatter;
use crate::{app::App, i18n::tr};
use egui::{Context, Id, TextureHandle};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};
use repeater_path::*;
use repeater_radial::*;
use repeater_scatter::*;
use std::sync::Arc;
use tracedraw_core::{Command, PageId, Shape, ShapeId, ShapeKind};
const MAX_REPEATER_CELLS: usize = 100_000;
const MODES: [&str; 15] = [
    "menu.repeat.sun",
    "menu.repeat.rings",
    "menu.repeat.spiral",
    "menu.repeat.poly",
    "menu.repeat.swirl",
    "menu.repeat.wave",
    "menu.repeat.zig",
    "menu.repeat.random",
    "menu.repeat.sobol",
    "menu.repeat.halton",
    "menu.repeat.hammer",
    "menu.repeat.scatter",
    "menu.repeat.path",
    "menu.repeat.hex_row",
    "menu.repeat.hex_col",
];
#[derive(Clone, Copy, PartialEq)]
struct Params {
    mode: usize,
    n: usize,
    r: f64,
    inner: f64,
    phase: f64,
    spin: f64,
    scale: f64,
    end: f64,
    follow: bool,
    parts: usize,
    turns: f64,
    bend: f64,
    density: f64,
    seed: u64,
    gap: f64,
    height: f64,
    offset: f64,
    spacing: usize,
    reverse: bool,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            mode: 0,
            n: 48,
            r: 50.,
            inner: 5.,
            phase: 0.,
            spin: 0.,
            scale: 100.,
            end: 100.,
            follow: true,
            parts: 5,
            turns: 3.,
            bend: 0.,
            density: 1.,
            seed: 1,
            gap: 0.,
            height: 25.,
            offset: 0.,
            spacing: 0,
            reverse: false,
        }
    }
}
fn layout(s: Params, guide: Option<&BezPath>) -> Option<Vec<PathPlacement>> {
    let e = RadialExtent {
        center: Point::ORIGIN,
        inner: s.inner,
        outer: s.r,
        rotation: s.phase.to_radians(),
    };
    let radial = |pts: Vec<Point>| {
        Some(
            pts.into_iter()
                .map(|at| PathPlacement {
                    at,
                    angle: at.y.atan2(at.x),
                })
                .collect(),
        )
    };
    if s.mode < 5 && s.inner >= s.r {
        return None;
    }
    if s.mode == 0 {
        return radial(sunflower_positions(e, s.n, s.density));
    }
    if (7..12).contains(&s.mode) {
        let sequence = [
            ScatterSequence::Random,
            ScatterSequence::Dispersed,
            ScatterSequence::Halton {
                base_x: 2,
                base_y: 3,
            },
            ScatterSequence::Hammersley,
            ScatterSequence::Scattered,
        ][s.mode - 7];
        return radial(scatter_positions(
            Rect::new(-s.r, -s.height, s.r, s.height),
            ScatterSpec {
                count: s.n,
                seed: s.seed,
                minimum_separation: s.gap,
                sequence,
            },
            |p| Some(p.is_some()),
        )?);
    }
    if s.mode == 12 {
        let path = guide?;
        let spacing = match s.spacing {
            1 => PathSpacing::Distance(s.gap.max(0.01)),
            2 | 3 => PathSpacing::Nodes {
                segment_centers: s.spacing == 3,
            },
            _ => PathSpacing::Count(s.n),
        };
        return checked_path_placements(&offset_guide(path, s.offset), spacing, 0., s.n);
    }
    let spiral = SpiralSpec {
        gap: (s.r - s.inner) / s.turns,
        decay: 0.,
        clockwise: !s.reverse,
        reversed: false,
    };
    let paths = match s.mode {
        1 => concentric_guides(e, RingSpacing::Count(s.parts.min(s.n)), 0.)?,
        2 => vec![spiral_guide(e, spiral, &[])?],
        3 => vec![polygonal_guide(
            e,
            PolygonalSpec {
                spiral,
                sides: s.parts,
                bending: s.bend,
                spinning: 0.,
                corner: 0.,
            },
        )?],
        4 => swirling_guides(
            e,
            s.parts.min(s.n),
            s.turns * std::f64::consts::TAU * if s.reverse { -1. } else { 1. },
            s.bend,
        )?,
        _ => vec![wave_guide(-s.r, s.r, 0., s.height, s.turns, s.mode == 6)],
    };
    let mut out = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        let n = s.n / paths.len() + usize::from(i < s.n % paths.len());
        out.extend(checked_path_placements(path, PathSpacing::Count(n), 0., n)?);
    }
    Some(out)
}
// VectorCraft repeater/hex_layout.rs follow_hex (MIT, LICENSE-VectorCraft).
// Size the grid for the largest copy, so a scale ramp has a stable pitch.
fn hex(b: Rect, s: Params) -> Option<Vec<PathPlacement>> {
    let rows = s.mode == 13;
    let (a, h) = if rows {
        (b.width(), b.height())
    } else {
        (b.height(), b.width())
    };
    let factor = s.scale.max(s.end) / 100.;
    let step = a * factor + s.gap;
    let dy = (h * factor * 0.75).max(a * factor * 0.8660254037844386) + s.gap * 0.8660254037844386;
    if step <= 0. || dy <= 0. || s.parts == 0 || s.n == 0 || s.n > 512 {
        return None;
    }
    let width = s.parts.min(s.n);
    let lines = s.n.div_ceil(width);
    Some(
        (0..s.n)
            .map(|i| {
                let row = i / width;
                let x = ((i % width) as f64 + (row % 2) as f64 * 0.5
                    - (width - 1) as f64 * 0.5
                    - if lines > 1 { 0.25 } else { 0. })
                    * step;
                let y = ((lines - 1) as f64 * 0.5 - row as f64) * dy;
                PathPlacement {
                    at: if rows {
                        Point::new(x, y)
                    } else {
                        Point::new(y, x)
                    },
                    angle: 0.,
                }
            })
            .collect(),
    )
}
fn matrices(src: &Shape, s: Params, guide: Option<&BezPath>) -> Option<Vec<Affine>> {
    let positions = if s.mode > 12 {
        hex(src.bounds(), s)?
    } else {
        layout(s, guide)?
    };
    let n = positions.len();
    if n == 0 || n > 512 || src.page_path().elements().len().saturating_mul(n) > MAX_REPEATER_CELLS
    {
        return None;
    }
    let origin = Affine::translate(-src.bounds().center().to_vec2());
    Some(
        positions
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let scale = (s.scale + (s.end - s.scale) * i as f64 / (n - 1).max(1) as f64) / 100.;
                Affine::translate(p.at.to_vec2())
                    * Affine::rotate(s.spin.to_radians() + if s.follow { p.angle } else { 0. })
                    * Affine::scale(scale)
                    * origin
            })
            .collect(),
    )
}
fn insert(app: &mut App, src: &Shape, transforms: &[Affine], shift: Affine, mode: usize) -> bool {
    let Some(layer) = app.active_layer() else {
        return false;
    };
    let children = transforms
        .iter()
        .map(|m| {
            let mut copy = src.with_fresh_ids(&mut || app.engine.new_shape_id());
            copy.transform = shift * *m * copy.transform;
            copy
        })
        .collect();
    let id = app.engine.new_shape_id();
    let mut shape = Shape::new(id, ShapeKind::Group { children });
    shape.name = Some(tr(MODES[mode]));
    app.run(Command::AddShape { layer, shape });
    if app.doc().shape(id).is_err() {
        return false;
    }
    app.select(vec![id]);
    true
}
type Stamp = (u64, PageId, u64, Vec<ShapeId>);
fn stamp(app: &App) -> Stamp {
    (
        app.engine.instance(),
        app.page,
        app.engine.revision(),
        app.selection.clone(),
    )
}
struct Preview {
    matrices: Vec<Affine>,
    image: TextureHandle,
    left: f64,
}
fn preview(ctx: &Context, src: &Shape, s: Params, guide: Option<&BezPath>) -> Option<Preview> {
    let matrices = matrices(src, s, guide)?;
    let path = src.page_path();
    let bounds = matrices
        .iter()
        .map(|m| m.transform_rect_bbox(path.bounding_box()))
        .reduce(|a, b| a.union(b))?;
    let k = (600. / bounds.width()).min(330. / bounds.height());
    if !k.is_finite() {
        return None;
    }
    let view = Affine::translate((320., 180.))
        * Affine::scale_non_uniform(k, -k)
        * Affine::translate(-bounds.center().to_vec2());
    let mut pm = tiny_skia::Pixmap::new(640, 360)?;
    pm.fill(tiny_skia::Color::WHITE);
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(16, 91, 140, 255);
    let stroke = tiny_skia::Stroke {
        width: 1.8,
        ..Default::default()
    };
    for m in &matrices {
        let sk = tracedraw_render::to_sk_path_in(view * *m, &path)?;
        pm.stroke_path(&sk, &paint, &stroke, tiny_skia::Transform::identity(), None);
    }
    let image = ctx.load_texture(
        "vector-repeat",
        egui::ColorImage::from_rgba_premultiplied([640, 360], pm.data()),
        Default::default(),
    );
    Some(Preview {
        matrices,
        image,
        left: bounds.x0,
    })
}
#[derive(Clone)]
struct Window {
    src: Arc<Shape>,
    guide: Option<Arc<BezPath>>,
    stamp: Stamp,
    s: Params,
    beside: bool,
    output: Option<Option<Arc<Preview>>>,
}
fn key() -> Id {
    Id::new("cd-vector-repeat")
}
pub(super) fn menu(app: &mut App, ui: &mut egui::Ui) {
    for (mode, k) in MODES.iter().enumerate() {
        if !super::menus::item(
            ui,
            k,
            "",
            app.has_document()
                && app.pixel_edit.is_none()
                && app.selection.len() == if mode == 12 { 2 } else { 1 },
        ) {
            continue;
        }
        let Some(src) = app.doc().shape_on_page(app.selection[0]) else {
            continue;
        };
        if !matches!(
            src.kind,
            ShapeKind::Rect { .. } | ShapeKind::Ellipse { .. } | ShapeKind::Path { .. }
        ) {
            app.status = tr("repeat.invalid");
            continue;
        }
        let guide = app
            .selection
            .get(1)
            .and_then(|id| app.doc().shape_on_page(*id))
            .map(|g| Arc::new(g.page_path()));
        if guide.as_ref().is_some_and(|g| g.elements().len() > 10000) {
            app.status = tr("repeat.invalid");
            continue;
        }
        let b = src.bounds();
        let r = (b.width().max(b.height()) * 6.).clamp(1., 10000.);
        let state = Window {
            src: Arc::new(src),
            guide,
            stamp: stamp(app),
            s: Params {
                mode,
                r,
                inner: r / 10.,
                height: r / 2.,
                ..Default::default()
            },
            beside: true,
            output: None,
        };
        ui.ctx().data_mut(|d| d.insert_temp(key(), state));
    }
}
pub(crate) fn show(app: &mut App, ctx: &Context) {
    let Some(mut w) = ctx.data(|d| d.get_temp::<Window>(key())) else {
        return;
    };
    if !app.has_document() || stamp(app) != w.stamp {
        ctx.data_mut(|d| d.remove::<Window>(key()));
        app.status = tr("repeat.changed");
        return;
    }
    let mut open = true;
    let mut done = false;
    egui::Window::new(tr("menu.studio.patterns"))
        .id(key().with("dialog"))
        .open(&mut open)
        .default_height((ctx.content_rect().height() - 48.).clamp(160., 640.))
        .resizable(false)
        .collapsible(false)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.set_width(322.);
            let s = &mut w.s;
            let old = *s;
            if w.guide.is_none() {
                egui::ComboBox::from_id_salt("repeat_mode")
                    .width(320.)
                    .selected_text(tr(MODES[s.mode]))
                    .show_ui(ui, |ui| {
                        for (i, k) in MODES.iter().enumerate() {
                            if i == 12 {
                                continue;
                            }
                            ui.selectable_value(&mut s.mode, i, tr(k));
                        }
                    });
            } else {
                ui.label(tr(MODES[12]));
                ui.horizontal_wrapped(|ui| {
                    for (i, k) in [
                        "repeat.count",
                        "repeat.distance",
                        "repeat.nodes",
                        "repeat.mids",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.selectable_value(&mut s.spacing, i, tr(k));
                    }
                });
            }
            egui::Grid::new("repeat_fields")
                .num_columns(2)
                .show(ui, |ui| {
                    macro_rules! field {
                        ($k:expr,$v:ident,$range:expr,$unit:expr) => {{
                            ui.label(tr($k));
                            ui.add(egui::DragValue::new(&mut s.$v).range($range).suffix($unit));
                            ui.end_row();
                        }};
                    }
                    field!(
                        if s.spacing == 0 {
                            "repeat.count"
                        } else {
                            "repeat.limit"
                        },
                        n,
                        1..=512,
                        ""
                    );
                    if s.mode > 12 {
                        field!("repeat.span", parts, 1..=512, "");
                        field!("repeat.space", gap, 0.0..=10000., " mm");
                    } else if s.mode != 12 {
                        field!(
                            if s.mode < 5 {
                                "repeat.radius"
                            } else {
                                "repeat.width"
                            },
                            r,
                            0.01..=10000.,
                            " mm"
                        );
                    } else {
                        field!("repeat.offset", offset, -10000.0..=10000., " mm");
                    }
                    if s.mode < 5 {
                        field!("repeat.inner", inner, 0.0..=10000., " mm");
                        field!("repeat.phase", phase, -360.0..=360., "°");
                    }
                    if (5..12).contains(&s.mode) {
                        field!(
                            if s.mode < 7 {
                                "repeat.amplitude"
                            } else {
                                "repeat.height"
                            },
                            height,
                            0.01..=10000.,
                            " mm"
                        );
                    }
                    if matches!(s.mode, 1 | 3 | 4) {
                        field!(
                            match s.mode {
                                1 => "repeat.layers",
                                3 => "repeat.sides",
                                _ => "repeat.arms",
                            },
                            parts,
                            3..=64,
                            ""
                        );
                    }
                    if (2..=6).contains(&s.mode) {
                        field!("repeat.turns", turns, 0.1..=50., "");
                    }
                    if s.mode == 0 {
                        field!("repeat.density", density, 0.125..=8.0, "");
                    }
                    if matches!(s.mode, 3 | 4) {
                        field!("repeat.bend", bend, 0.0..=1.0, "");
                    }
                    if (7..12).contains(&s.mode) {
                        field!("repeat.seed", seed, 0..=999999, "");
                        field!("repeat.gap", gap, 0.0..=10000., " mm");
                    }
                    if s.spacing == 1 {
                        field!("repeat.distance", gap, 0.01..=10000., " mm");
                    }
                    field!("repeat.scale", scale, 0.1..=1000., "%");
                    field!("repeat.end", end, 0.1..=1000., "%");
                    field!("screen.angle", spin, -360.0..=360., "°");
                });
            if (2..=4).contains(&s.mode) {
                ui.checkbox(&mut s.reverse, tr("repeat.reverse"));
            }
            if s.mode < 13 {
                ui.checkbox(&mut s.follow, tr("repeat.follow"));
            }
            if old != *s || w.output.is_none() {
                w.output = Some(preview(ctx, &w.src, *s, w.guide.as_deref()).map(Arc::new));
            }
            if let Some(Some(p)) = &w.output {
                ui.image((p.image.id(), egui::vec2(320., 180.)));
                ui.label(format!("{} · {}", p.matrices.len(), tr("repeat.copies")));
                if s.mode != 12 {
                    ui.checkbox(&mut w.beside, tr("screen.beside"));
                }
                if ui.button(tr("repeat.create")).clicked() {
                    let b = w.src.bounds();
                    let shift = if s.mode == 12 {
                        Affine::IDENTITY
                    } else if w.beside {
                        Affine::translate((b.x1 + 5. - p.left, b.center().y))
                    } else {
                        Affine::translate(b.center().to_vec2())
                    };
                    done = insert(app, &w.src, &p.matrices, shift, s.mode);
                    if !done {
                        app.status = tr("repeat.invalid");
                    }
                }
            } else {
                ui.label(tr("repeat.invalid"));
            }
        });
    ctx.data_mut(|d| {
        if open && !done {
            d.insert_temp(key(), w);
        } else {
            d.remove::<Window>(key());
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_sunflower_uses_full_disk() {
        let s = Params::default();
        let p = layout(s, None).unwrap();
        assert!(
            p.iter()
                .filter(|a| a.at.to_vec2().hypot() > s.r / 2.)
                .count()
                > 30
        );
    }
    #[test]
    fn hex_equal_neighbours() {
        let p = hex(
            Rect::new(0., 0., 10., 10.),
            Params {
                mode: 13,
                parts: 3,
                gap: 2.,
                ..Default::default()
            },
        )
        .unwrap();
        for i in [0, 3, 4] {
            assert!((p[1].at.distance(p[i].at) - 12.).abs() < 1e-8)
        }
    }
    #[test]
    fn all_modes_group_undo() {
        let mut app = App::headless();
        let id = app
            .new_shape_styled(
                ShapeKind::Rect {
                    rect: Rect::new(10., 10., 14., 16.),
                    radius: 0.,
                    corners: None,
                },
                |_| {},
            )
            .unwrap();
        let src = app.doc().shape_on_page(id).unwrap();
        let path = src.page_path();
        for mode in 0..MODES.len() {
            let ms = matrices(
                &src,
                Params {
                    mode,
                    ..Default::default()
                },
                Some(&path),
            )
            .unwrap_or_else(|| panic!("mode {mode}"));
            assert_eq!(ms.len(), 48, "mode {mode}");
            assert!(insert(&mut app, &src, &ms, Affine::IDENTITY, mode));
            let out = app.selection[0];
            let ShapeKind::Group { children } = &app.doc().shape(out).unwrap().1.kind else {
                panic!()
            };
            assert_eq!(children.len(), 48);
            assert!(children.iter().all(|c| c.id != id));
            app.undo();
            assert!(app.doc().shape(out).is_err());
            assert_eq!(app.doc().shape(id).unwrap().1.page_path(), path);
            app.redo();
            assert!(app.doc().shape(out).is_ok());
        }
    }
}
