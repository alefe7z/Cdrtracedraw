//! Single-ink vector screening. Only commit a new path on explicit confirmation.
use super::field::NumField;
use crate::{app::App, i18n::tr};
use egui::{Context, Id, TextureHandle};
use std::sync::Arc;
use tracedraw_core::{
    geometry::{Affine, Point, Rect},
    BezPath, Color, Fill, PageId, ShapeId, ShapeKind,
};

const OPEN: &str = "menu.studio.vector_screen";
const LIMIT: usize = 24000;
const FORMS: [&str; 5] = [
    "screen.round",
    "screen.square",
    "screen.diamond",
    "screen.ellipse",
    "screen.lines",
];
#[derive(Clone, Copy, PartialEq)]
struct Settings {
    pitch: f64,
    angle: f64,
    form: usize,
    minimum: f64,
    hybrid: bool,
    invert: bool,
    ink: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            pitch: 2.,
            angle: 45.,
            form: 0,
            minimum: 6.,
            hybrid: false,
            invert: false,
            ink: 3,
        }
    }
}
impl Settings {
    fn color(self) -> Color {
        let mut ink = [0; 4];
        ink[self.ink] = 255;
        Color::cmyk8(ink[0], ink[1], ink[2], ink[3])
    }
}
// Adapted from VectorCraft hybrid_threshold / hybrid_tones (MIT, see
// LICENSE-VectorCraft). Here one plate is generated per invocation.
fn highlight(t: f64, min: f64, i: i64, j: i64, plate: usize) -> f64 {
    if t <= 0. || t >= min {
        return t;
    }
    let threshold = (i as f64 * 0.754_877_666_246_692_8
        + j as f64 * 0.569_840_290_998_053_3
        + plate as f64 * 0.25)
        .rem_euclid(1.);
    if threshold < t / min {
        min
    } else {
        0.
    }
}

struct Source {
    bounds: Rect,
    pixels: tiny_skia::Pixmap,
}
impl Source {
    fn capture(app: &App) -> Option<Self> {
        let bounds = app.selection_bounds()?;
        let (w, h) = (bounds.width(), bounds.height());
        if !(w > 1e-7 && h > 1e-7 && w.is_finite() && h.is_finite()) {
            return None;
        }
        let doc = super::save_as::selection_save_document(app.doc(), &app.selection);
        let zoom = 1536. / w.max(h);
        let height = (h * zoom).ceil().max(1.) as u32;
        let pixels = tracedraw_render::render_page(
            &doc,
            app.page,
            &tracedraw_render::RenderOptions {
                width: (w * zoom).ceil().max(1.) as u32,
                height,
                view: tracedraw_render::ViewTransform {
                    zoom,
                    origin_x: -bounds.x0 * zoom,
                    origin_y: height as f64 + bounds.y0 * zoom,
                    stretch_y: 1.,
                },
                ..Default::default()
            },
        )?;
        Some(Self { bounds, pixels })
    }
    fn tone(&self, p: Point, invert: bool) -> f64 {
        let b = self.bounds;
        if !b.contains(p) {
            return 0.;
        }
        let w = self.pixels.width() as usize;
        let h = self.pixels.height() as usize;
        let scale = 1536. / b.width().max(b.height());
        let x = (((p.x - b.x0) * scale) as usize).min(w - 1);
        let y = (((p.y - b.y0) * scale) as usize).min(h - 1);
        let px = self.pixels.pixels()[(h - 1 - y) * w + x];
        // Premultiplied components keep transparent pixels empty even in negative mode.
        let l = 0.2126 * px.red() as f64 + 0.7152 * px.green() as f64 + 0.0722 * px.blue() as f64;
        (if invert { l } else { px.alpha() as f64 - l } / 255.).clamp(0., 1.)
    }
}

// Area-preserving spot in [-1,1]^2. In the shadows rounded corners shrink
// until even a circular screen can reach full coverage without overlapping.
fn spot(path: &mut BezPath, m: Affine, t: f64, form: usize) {
    let point = |x, y| m * Point::new(x, y);
    let polygon = |path: &mut BezPath, pts: &[(f64, f64)]| {
        path.move_to(point(pts[0].0, pts[0].1));
        for &(x, y) in &pts[1..] {
            path.line_to(point(x, y));
        }
        path.close_path();
    };
    let rect = |p: &mut BezPath, x: f64, y: f64| polygon(p, &[(-x, -y), (x, -y), (x, y), (-x, y)]);
    if t >= 1. - 1e-9 {
        rect(path, 1., 1.);
        return;
    }
    match form {
        1 => rect(path, t.sqrt(), t.sqrt()),
        2 if t <= 0.5 => {
            let r = (2. * t).sqrt();
            polygon(path, &[(0., -r), (r, 0.), (0., r), (-r, 0.)]);
        }
        2 => {
            let k = 1. - (2. * (1. - t)).sqrt();
            polygon(
                path,
                &[
                    (-k, -1.),
                    (k, -1.),
                    (1., -k),
                    (1., k),
                    (k, 1.),
                    (-k, 1.),
                    (-1., k),
                    (-1., -k),
                ],
            );
        }
        4 => rect(path, 1., t),
        _ => {
            let area = std::f64::consts::FRAC_PI_4;
            let product = (t / area).min(1.);
            let x = (product * if form == 3 { 2. } else { 1. }).sqrt().min(1.);
            let y = product / x;
            let r = ((1. - t) / (1. - area)).sqrt().min(1.);
            let a = x * (1. - r);
            let b = y * (1. - r);
            let u = a + 0.552_284_749_830_793_6 * r * x;
            let v = b + 0.552_284_749_830_793_6 * r * y;
            path.move_to(point(a, -y));
            path.curve_to(point(u, -y), point(x, -v), point(x, -b));
            if b > 0. {
                path.line_to(point(x, b));
            }
            path.curve_to(point(x, v), point(u, y), point(a, y));
            if a > 0. {
                path.line_to(point(-a, y));
            }
            path.curve_to(point(-u, y), point(-x, v), point(-x, b));
            if b > 0. {
                path.line_to(point(-x, -b));
            }
            path.curve_to(point(-x, -v), point(-u, -y), point(-a, -y));
            path.close_path();
        }
    }
}
fn build(src: &Source, s: Settings) -> Result<(BezPath, usize), &'static str> {
    let b = src.bounds;
    let center = b.center();
    let (sin, cos) = s.angle.to_radians().sin_cos();
    let nx = ((b.width() * cos.abs() + b.height() * sin.abs()) / (2. * s.pitch)).ceil();
    let ny = ((b.width() * sin.abs() + b.height() * cos.abs()) / (2. * s.pitch)).ceil();
    if !((2. * nx + 1.) * (2. * ny + 1.) <= 100_000.) {
        return Err("screen.dense");
    }
    let grid = Affine::translate(center.to_vec2())
        * Affine::rotate(s.angle.to_radians())
        * Affine::scale(s.pitch);
    let mut path = BezPath::new();
    let mut count = 0;
    for j in -(ny as i64)..=ny as i64 {
        for i in -(nx as i64)..=nx as i64 {
            let cell = grid * Affine::translate((i as f64, j as f64));
            if !b.contains(cell * Point::new(0., 0.)) {
                continue;
            }
            let mut tone = 0.;
            for dy in [-0.375, -0.125, 0.125, 0.375] {
                for dx in [-0.375, -0.125, 0.125, 0.375] {
                    tone += src.tone(cell * Point::new(dx, dy), s.invert) / 16.;
                }
            }
            if s.hybrid {
                tone = highlight(tone, s.minimum / 100., i, j, s.ink);
            }
            if tone < 1e-6 {
                continue;
            }
            count += 1;
            if count > LIMIT {
                return Err("screen.dense");
            }
            spot(&mut path, cell * Affine::scale(0.5), tone, s.form);
        }
    }
    if count == 0 {
        return Err("screen.empty");
    }
    Ok((path, count))
}
fn preview(ctx: &Context, b: Rect, path: &BezPath, ink: usize) -> Option<TextureHandle> {
    let mut pm = tiny_skia::Pixmap::new(640, 380)?;
    pm.fill(tiny_skia::Color::WHITE);
    let k = (600. / b.width()).min(340. / b.height());
    let m = Affine::translate((320., 190.))
        * Affine::scale_non_uniform(k, -k)
        * Affine::translate(-b.center().to_vec2());
    let sk = tracedraw_render::to_sk_path_in(m, path)?;
    let mut paint = tiny_skia::Paint::default();
    let [r, g, blue] = [[0, 163, 216], [220, 0, 113], [255, 222, 0], [24, 24, 24]][ink];
    paint.set_color_rgba8(r, g, blue, 255);
    pm.fill_path(
        &sk,
        &paint,
        tiny_skia::FillRule::Winding,
        tiny_skia::Transform::identity(),
        None,
    );
    Some(ctx.load_texture(
        "vector-screen",
        egui::ColorImage::from_rgba_premultiplied([640, 380], pm.data()),
        Default::default(),
    ))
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
#[derive(Clone)]
struct Window {
    source: Arc<Source>,
    stamp: Stamp,
    settings: Settings,
    beside: bool,
    output: Option<Result<(Arc<BezPath>, usize, TextureHandle), &'static str>>,
}
fn key() -> Id {
    Id::new("cd-draw-silk-vector-screen")
}
pub(super) fn menu(app: &mut App, ui: &mut egui::Ui) {
    if super::menus::item(
        ui,
        OPEN,
        "",
        app.has_document() && !app.selection.is_empty() && app.pixel_edit.is_none(),
    ) {
        if let Some(src) = Source::capture(app) {
            let mut settings = Settings::default();
            settings.pitch = settings
                .pitch
                .max(src.bounds.width().max(src.bounds.height()) / 115.)
                .min(src.bounds.width().min(src.bounds.height()) / 4.)
                .clamp(0.1, 100.);
            let window = Window {
                source: Arc::new(src),
                stamp: stamp(app),
                settings,
                beside: true,
                output: None,
            };
            ui.ctx().data_mut(|d| d.insert_temp(key(), window));
        } else {
            app.status = tr("screen.invalid");
        }
    }
}
fn insert(app: &mut App, path: &BezPath, settings: Settings, offset: f64) -> bool {
    let Some(layer) = app.active_layer() else {
        return false;
    };
    let id = app.engine.new_shape_id();
    let mut shape = tracedraw_core::Shape::new(
        id,
        ShapeKind::Path {
            path: Affine::translate((offset, 0.)) * path,
            closed: true,
        },
    );
    shape.stroke = None;
    shape.fill = Fill::Solid(settings.color());
    shape.name = Some(format!(
        "{} · {:.2} mm · {:.1}°",
        tr(OPEN),
        settings.pitch,
        settings.angle
    ));
    app.run(tracedraw_core::Command::AddShape { layer, shape });
    if app.doc().shape(id).is_err() {
        return false;
    }
    app.select(vec![id]);
    true
}
pub(crate) fn show(app: &mut App, ctx: &Context) {
    let Some(mut state) = ctx.data(|d| d.get_temp::<Window>(key())) else {
        return;
    };
    if !app.has_document() || state.stamp != stamp(app) {
        ctx.data_mut(|d| d.remove::<Window>(key()));
        app.status = tr("screen.changed");
        return;
    }
    let mut open = true;
    let mut done = false;
    egui::Window::new(tr(OPEN))
        .id(key().with("dialog"))
        .open(&mut open)
        .default_height((ctx.content_rect().height() - 48.).clamp(160., 640.))
        .resizable(false)
        .collapsible(false)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.set_width(322.);
            let s = &mut state.settings;
            let old = *s;
            ui.horizontal_wrapped(|ui| {
                for (i, k) in FORMS.iter().enumerate() {
                    ui.selectable_value(&mut s.form, i, tr(k));
                }
            });
            egui::Grid::new("screen_fields")
                .num_columns(2)
                .spacing([10., 7.])
                .show(ui, |ui| {
                    ui.label(tr("screen.pitch"));
                    ui.add(
                        NumField::new(&mut s.pitch)
                            .width(110.)
                            .range(0.1..=100.)
                            .suffix(" mm"),
                    );
                    ui.end_row();
                    ui.label(tr("screen.frequency"));
                    let mut lpi = 25.4 / s.pitch;
                    if ui
                        .add(
                            NumField::new(&mut lpi)
                                .width(110.)
                                .range(0.254..=254.)
                                .suffix(" LPI"),
                        )
                        .changed()
                    {
                        s.pitch = 25.4 / lpi;
                    }
                    ui.end_row();
                    ui.label(tr("screen.angle"));
                    ui.add(
                        NumField::new(&mut s.angle)
                            .width(110.)
                            .range(-180.0..=180.)
                            .suffix("°"),
                    );
                    ui.end_row();
                    ui.label(tr("screen.ink"));
                    ui.horizontal(|ui| {
                        for (i, k) in ["C", "M", "Y", "K"].iter().enumerate() {
                            ui.selectable_value(&mut s.ink, i, *k);
                        }
                    });
                    ui.end_row();
                });
            ui.horizontal(|ui| {
                ui.checkbox(&mut s.invert, tr("screen.invert"));
                ui.checkbox(&mut s.hybrid, tr("screen.hybrid"));
            });
            if s.hybrid {
                ui.horizontal(|ui| {
                    ui.label(tr("screen.minimum"));
                    ui.add(
                        NumField::new(&mut s.minimum)
                            .width(90.)
                            .range(1.0..=50.)
                            .suffix("%"),
                    );
                });
            }
            if state.output.is_none() || old != *s {
                state.output = Some(build(&state.source, *s).and_then(|(path, n)| {
                    let texture =
                        preview(ctx, state.source.bounds, &path, s.ink).ok_or("screen.invalid")?;
                    Ok((Arc::new(path), n, texture))
                }));
            }
            ui.separator();
            if let Some(Ok((path, n, image))) = &state.output {
                ui.image((image.id(), egui::vec2(320., 190.)));
                ui.label(format!("{n}  ·  {}", tr("screen.count")));
                ui.checkbox(&mut state.beside, tr("screen.beside"));
                ui.weak(tr("screen.note"));
                if ui.button(tr("screen.create")).clicked() {
                    let shift = if state.beside {
                        state.source.bounds.width() + 2. * s.pitch + 2.
                    } else {
                        0.
                    };
                    done = insert(app, path, *s, shift);
                    if !done {
                        app.status = tr("screen.invalid");
                    }
                }
            } else if let Some(Err(e)) = &state.output {
                ui.label(tr(e));
            }
        });
    ctx.data_mut(|d| {
        if open && !done {
            d.insert_temp(key(), state);
        } else {
            d.remove::<Window>(key());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::Shape as _;
    #[test]
    fn spot_area_tracks_tone() {
        for form in 0..5 {
            for n in 1..=100 {
                let mut path = BezPath::new();
                let t = n as f64 / 100.;
                spot(&mut path, Affine::IDENTITY, t, form);
                assert!((path.area().abs() / 4. - t).abs() < 0.0004, "{form} {n}");
                let b = path.bounding_box();
                assert!(b.width() <= 2.000001 && b.height() <= 2.000001);
            }
        }
    }
    #[test]
    fn hybrid_stable_highlights() {
        let mut total = 0.;
        for i in -50..50 {
            for j in -50..50 {
                let t = highlight(0.025, 0.1, i, j, 0);
                assert!(t == 0. || t == 0.1);
                total += t;
            }
        }
        assert!((total / 10000. - 0.025).abs() < 0.0002);
        assert_eq!(highlight(0.6, 0.1, 1, 1, 0), 0.6);
    }
    #[test]
    fn transparent_pixels_stay_clear_and_dense_jobs_stop() {
        let src = Source {
            bounds: Rect::new(0., 0., 100., 100.),
            pixels: tiny_skia::Pixmap::new(2, 2).unwrap(),
        };
        let mut s = Settings {
            invert: true,
            ..Default::default()
        };
        assert_eq!(build(&src, s).unwrap_err(), "screen.empty");
        s.pitch = 0.1;
        assert_eq!(build(&src, s).unwrap_err(), "screen.dense");
    }
    #[test]
    fn only_selected_ink_one_undo() {
        let mut app = App::headless();
        let mut draw = |color| {
            app.new_shape_styled(
                ShapeKind::Rect {
                    rect: Rect::new(10., 10., 40., 40.),
                    corners: None,
                    radius: 0.,
                },
                |obj| {
                    obj.stroke = None;
                    obj.fill = Fill::Solid(color);
                },
            )
            .unwrap()
        };
        let id = draw(Color::rgb8(64, 64, 64));
        let white = draw(Color::rgb8(255, 255, 255));
        app.select(vec![id]);
        let before = app.doc().shape(id).unwrap().1.page_path();
        let src = Source::capture(&app).unwrap();
        assert!(src.tone(Point::new(25., 25.), false) > 0.6);
        let s = Settings {
            ink: 0,
            ..Default::default()
        };
        let (path, count) = build(&src, s).unwrap();
        assert!(count > 20);
        assert!(insert(&mut app, &path, s, 40.));
        let out = app.selection[0];
        assert_ne!(id, out);
        let created = app.doc().shape(out).unwrap().1;
        assert!(matches!(created.kind, ShapeKind::Path { closed: true, .. }));
        assert_eq!(created.fill, Fill::Solid(Color::cmyk8(255, 0, 0, 0)));
        assert!(created.bounds().x0 > 40.);
        app.undo();
        assert!(app.doc().shape(out).is_err() && app.doc().shape(white).is_ok());
        assert_eq!(app.doc().shape(id).unwrap().1.page_path(), before);
        app.redo();
        assert!(app.doc().shape(out).is_ok());
    }
}
