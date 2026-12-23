//! Immutable frame evaluation. Transforms are relative to the original page.
use crate::{app::App, i18n::tr};
use egui::{Context, Ui};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracedraw_core::{
    geometry::{Affine, Point, Vec2},
    Command, Document, PageId, ShapeId,
};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
struct Pose {
    x: f64,
    y: f64,
    deg: f64,
    scale: f64,
    alpha: f64,
    smooth: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0.,
            y: 0.,
            deg: 0.,
            scale: 100.,
            alpha: 100.,
            smooth: false,
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
struct Track {
    keys: BTreeMap<u32, Pose>,
    pivot: Option<Point>,
    parent: Option<ShapeId>,
    gear: Option<ShapeId>,
    limits: Option<[f64; 2]>,
    path: Option<ShapeId>,
    teeth: [u32; 2],
}
impl Track {
    fn at(&self, f: u32) -> Pose {
        let Some((&l, &a)) = self.keys.range(..=f).next_back() else {
            return self.keys.values().next().copied().unwrap_or_default();
        };
        let Some((&r, &b)) = self.keys.range(f..).next() else {
            return a;
        };
        if l == r {
            return a;
        }
        let mut t = (f - l) as f64 / (r - l) as f64;
        if a.smooth {
            t = t * t * (3. - 2. * t)
        }
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Pose {
            x: mix(a.x, b.x),
            y: mix(a.y, b.y),
            deg: mix(a.deg, b.deg),
            scale: mix(a.scale, b.scale),
            alpha: mix(a.alpha, b.alpha),
            smooth: a.smooth,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Clip {
    fps: u32,
    end: u32,
    repeat: bool,
    tracks: Vec<(ShapeId, Track)>,
}
impl Default for Clip {
    fn default() -> Self {
        Self {
            fps: 30,
            end: 90,
            repeat: true,
            tracks: vec![],
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
struct Project {
    pages: Vec<(PageId, Clip)>,
}
impl Clip {
    fn track(&self, id: ShapeId) -> Option<&Track> {
        self.tracks.iter().find(|x| x.0 == id).map(|x| &x.1)
    }
    fn track_mut(&mut self, id: ShapeId) -> &mut Track {
        if let Some(i) = self.tracks.iter().position(|x| x.0 == id) {
            return &mut self.tracks[i].1;
        }
        self.tracks.push((
            id,
            Track {
                teeth: [20, 40],
                ..Default::default()
            },
        ));
        &mut self.tracks.last_mut().unwrap().1
    }
    fn evaluate(
        &self,
        doc: &Document,
        id: ShapeId,
        f: u32,
        stack: &mut Vec<ShapeId>,
    ) -> Option<(Affine, f64)> {
        if stack.len() >= 64 || stack.contains(&id) {
            return None;
        }
        let shape = doc.shape(id).ok()?.1;
        let Some(track) = self.track(id) else {
            return Some((Affine::IDENTITY, 0.));
        };
        stack.push(id);
        let mut pose = track.at(f);
        let center = shape.bounds().center();
        let pivot = track.pivot.unwrap_or(center);
        let mut base = Affine::IDENTITY;
        if let Some(parent) = track.parent {
            base = self.evaluate(doc, parent, f, stack)?.0;
        }
        if let Some(driver) = track.gear {
            let angle = self.evaluate(doc, driver, f, stack)?.1;
            pose.deg -= angle * track.teeth[0] as f64 / track.teeth[1].max(1) as f64;
        }
        if let Some([lo, hi]) = track.limits {
            pose.deg = pose.deg.clamp(lo.min(hi), hi.max(lo))
        }
        let mut delta = Vec2::new(pose.x, pose.y);
        if let Some(path) = track.path {
            use kurbo::{ParamCurve, ParamCurveArclen};
            let curve = doc.shape(path).ok()?.1.page_path();
            let mut d =
                tracedraw_core::shaping::path_length(&curve) * f as f64 / self.end.max(1) as f64;
            for seg in curve.segments() {
                let len = seg.arclen(0.001);
                if len > 0. {
                    delta = Vec2::new(pose.x, pose.y)
                        + (seg.eval(seg.inv_arclen(d.min(len), 0.001)) - center);
                }
                if d <= len {
                    break;
                }
                d -= len;
            }
        }
        stack.pop();
        Some((
            base * Affine::translate(pivot.to_vec2() + delta)
                * Affine::rotate(pose.deg.to_radians())
                * Affine::scale(pose.scale / 100.)
                * Affine::translate(-pivot.to_vec2()),
            pose.deg,
        ))
    }
    fn frame(&self, doc: &Document, page: PageId, f: u32) -> Option<Document> {
        let mut copy = doc.clone();
        for layer in &doc.page(page).ok()?.layers {
            for s in &layer.shapes {
                if let Some(t) = self.track(s.id) {
                    let (matrix, _) = self.evaluate(doc, s.id, f, &mut vec![])?;
                    let out = copy.shape_mut(s.id).ok()?;
                    out.transform = matrix * s.transform;
                    out.opacity = s.opacity * (t.at(f).alpha / 100.).clamp(0., 1.);
                }
            }
        }
        Some(copy)
    }
}
#[derive(Default)]
pub struct Player {
    copied: Option<Pose>,
    open: bool,
    playing: bool,
    frame: u32,
    clock: f64,
    owner: Option<(u64, PageId)>,
    texture: Option<(u64, u32, egui::TextureHandle)>,
    job: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
}
fn read(app: &App) -> Option<Project> {
    match &app.doc().metadata.animation_v1 {
        Some(v) => serde_json::from_str(v).ok(),
        None => Some(Project::default()),
    }
}
fn save(app: &mut App, mut project: Project, clip: Clip) {
    project.pages.retain(|x| x.0 != app.page);
    project.pages.push((app.page, clip));
    let mut metadata = app.doc().metadata.clone();
    let Ok(json) = serde_json::to_string(&project) else {
        return;
    };
    metadata.animation_v1 = Some(json);
    app.run(Command::SetMetadata { metadata });
    app.motion.texture = None;
}
fn sync(app: &mut App) {
    let id = (app.engine.instance(), app.page);
    if app.motion.owner != Some(id) {
        app.motion.owner = Some(id);
        app.motion.frame = 0;
        app.motion.playing = false;
        app.motion.texture = None;
        app.motion.clock = 0.;
    }
}
fn encode(doc: &Document, page: PageId, c: &Clip, file: std::fs::File) -> Result<(), String> {
    use image::codecs::gif::{GifEncoder, Repeat};
    let mut enc = GifEncoder::new_with_speed(file, 10);
    if c.repeat {
        enc.set_repeat(Repeat::Infinite)
            .map_err(|e| e.to_string())?
    }
    for f in 0..=c.end {
        let frame = c.frame(doc, page, f).ok_or_else(|| tr("anim.invalid"))?;
        let pm = tracedraw_render::render_whole_page_image(&frame, page, 800.)
            .ok_or_else(|| tr("anim.invalid"))?;
        let (w, h) = (pm.width(), pm.height());
        let mut pix = pm.take();
        for rgba in pix.chunks_exact_mut(4) {
            let white = 255 - rgba[3];
            for k in 0..3 {
                rgba[k] = rgba[k].saturating_add(white)
            }
            rgba[3] = 255;
        }
        let buf = image::RgbaImage::from_raw(w, h, pix).ok_or_else(|| tr("anim.invalid"))?;
        let ticks = |i: u32| (100 * i + c.fps / 2) / c.fps;
        enc.encode_frame(image::Frame::from_parts(
            buf,
            0,
            0,
            image::Delay::from_numer_denom_ms((ticks(f + 1) - ticks(f)) * 10, 1),
        ))
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn export(app: &mut App, c: &Clip) {
    #[cfg(not(target_os = "android"))]
    if app.motion.job.is_none() {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("GIF", &["gif"])
            .set_file_name("animation.gif")
            .save_file()
        else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        app.motion.job = Some(rx);
        let doc = app.doc().clone();
        let page = app.page;
        let clip = c.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .map_err(|e| e.to_string())?;
                let result = encode(&doc, page, &clip, file);
                if result.is_err() {
                    let _ = std::fs::remove_file(path);
                }
                result
            })();
            let _ = tx.send(result);
        });
    }
}
pub(crate) fn command(app: &mut App, key: &str) {
    if !app.has_document() {
        return;
    }
    sync(app);
    app.motion.open = true;
    let Some(project) = read(app) else {
        app.status = tr("anim.invalid");
        return;
    };
    let mut c = project
        .pages
        .iter()
        .find(|x| x.0 == app.page)
        .map(|x| x.1.clone())
        .unwrap_or_default();
    if !(1..=60).contains(&c.fps) || !(1..=3600).contains(&c.end) {
        app.status = tr("anim.invalid");
        return;
    }
    let f = app.motion.frame.min(c.end);
    match key {
        "menu.anim.open" => return,
        "menu.anim.play" => {
            app.motion.playing = !app.motion.playing;
            if f == c.end {
                app.motion.frame = 0
            }
            return;
        }
        "menu.anim.stop" => {
            app.motion.playing = false;
            app.motion.frame = 0;
            return;
        }
        "menu.anim.export" => {
            if !cfg!(test) {
                export(app, &c);
            }
            return;
        }
        _ => {}
    }
    let Some(&id) = app.selection.first() else {
        app.status = tr("anim.select");
        return;
    };
    if key == "menu.anim.check" {
        let Some(&b) = app.selection.get(1) else {
            app.status = tr("anim.pair");
            return;
        };
        app.motion.playing = false;
        app.status = match c
            .frame(app.doc(), app.page, f)
            .and_then(|d| overlap(&d, id, b))
        {
            Some(area) => format!("{} {:.4} mm²", tr("menu.anim.check"), area),
            None => tr("anim.invalid"),
        };
        return;
    }
    let end = c.end;
    let t = c.track_mut(id);
    match key {
        "menu.anim.copy" => {
            app.motion.copied = Some(t.at(f));
            return;
        }
        "menu.anim.paste" => {
            if let Some(p) = app.motion.copied {
                t.keys.insert(f, p);
            } else {
                return;
            }
        }
        "menu.anim.key" => {
            t.keys.insert(f, t.at(f));
        }
        "menu.anim.remove" => {
            t.keys.remove(&f);
        }
        "menu.anim.clear" => {
            c.tracks.retain(|x| x.0 != id);
        }
        "menu.anim.spin" => {
            let a = t.at(0);
            t.keys.insert(0, a);
            t.keys.insert(
                end,
                Pose {
                    deg: a.deg + 360.,
                    ..a
                },
            );
        }
        "menu.anim.unlink" => {
            t.gear = None;
            t.parent = None;
            t.path = None;
        }
        _ => {
            let Some(&other) = app.selection.get(1) else {
                app.status = tr("anim.pair");
                return;
            };
            match key {
                "menu.anim.parent" => {
                    t.parent = Some(other);
                    t.gear = None;
                }
                "menu.anim.gear" => {
                    t.gear = Some(other);
                    t.parent = None;
                }
                "menu.anim.path" => t.path = Some(other),
                _ => return,
            }
            if c.evaluate(app.doc(), id, f, &mut vec![]).is_none() {
                app.status = tr("anim.invalid");
                return;
            }
        }
    }
    save(app, project, c)
}
pub fn menu(app: &mut App, ui: &mut Ui) {
    for key in [
        "menu.anim.open",
        "menu.anim.play",
        "menu.anim.stop",
        "menu.anim.key",
        "menu.anim.remove",
        "menu.anim.copy",
        "menu.anim.paste",
        "menu.anim.check",
        "menu.anim.spin",
        "menu.anim.parent",
        "menu.anim.gear",
        "menu.anim.path",
        "menu.anim.unlink",
        "menu.anim.clear",
        "menu.anim.export",
    ] {
        if cfg!(target_os = "android") && key == "menu.anim.export" {
            continue;
        }
        if super::menus::item(ui, key, "", app.has_document()) {
            command(app, key)
        }
    }
}
fn values(ui: &mut Ui, label: &str, values: &mut [&mut f64]) {
    ui.horizontal(|ui| {
        ui.label(tr(label));
        for val in values {
            ui.add(egui::DragValue::new(*val).speed(0.2).range(-1e6..=1e6));
        }
    });
}
fn overlap(doc: &Document, a: ShapeId, b: ShapeId) -> Option<f64> {
    use tracedraw_core::shaping::{filled_area, overlay, FillRule, Op};
    let path = |id| {
        let s = doc.shape(id).ok()?.1;
        crate::cut_tools::cuttable(s).then(|| crate::ops::shaping_area(s))
    };
    Some(filled_area(
        &overlay(&path(a)?, &path(b)?, Op::Intersect),
        FillRule::EvenOdd,
    ))
}
fn editor(app: &mut App, ui: &mut Ui, c: &mut Clip) {
    let p = &mut app.motion;
    ui.horizontal_wrapped(|ui| {
        if ui.button(if p.playing { "Ⅱ" } else { "▶" }).clicked() {
            if p.frame >= c.end {
                p.frame = 0
            }
            p.playing = !p.playing
        }
        if ui.button("■").clicked() {
            p.playing = false;
            p.frame = 0
        }
        ui.label("FPS");
        ui.add(egui::DragValue::new(&mut c.fps).range(1..=60));
        ui.label(tr("anim.end"));
        ui.add(egui::DragValue::new(&mut c.end).range(1..=3600));
        ui.checkbox(&mut c.repeat, tr("anim.loop"));
    });
    p.frame = p.frame.min(c.end);
    if p.playing {
        p.clock += ui.input(|i| i.stable_dt) as f64 * c.fps as f64;
        let advance = p.clock.floor() as u32;
        p.clock -= advance as f64;
        p.frame += advance;
        if p.frame > c.end {
            if c.repeat {
                p.frame %= c.end + 1
            } else {
                p.playing = false;
                p.frame = c.end
            }
        }
        ui.ctx().request_repaint();
    }
    if ui
        .add(egui::Slider::new(&mut p.frame, 0..=c.end).text(tr("anim.frame")))
        .changed()
    {
        p.playing = false
    }
    let f = p.frame;
    let revision = app.engine.revision();
    if p.texture.as_ref().map(|t| (t.0, t.1)) != Some((revision, f)) {
        let image = c
            .frame(app.doc(), app.page, f)
            .and_then(|d| tracedraw_render::render_whole_page_image(&d, app.page, 520.));
        app.motion.texture = image.map(|pm| {
            let pixels = egui::ColorImage::from_rgba_premultiplied(
                [pm.width() as usize, pm.height() as usize],
                pm.data(),
            );
            (
                revision,
                f,
                ui.ctx()
                    .load_texture("animation", pixels, Default::default()),
            )
        });
    }
    if let Some((_, _, tex)) = &app.motion.texture {
        ui.vertical_centered(|ui| {
            ui.image((tex.id(), tex.size_vec2() * 0.55));
        });
    } else {
        ui.label(tr("anim.invalid"));
    }
    for (id, t) in &c.tracks {
        if let Ok((_, s)) = app.doc().shape(*id) {
            let label = s.name.clone().unwrap_or_else(|| format!("#{}", id.0));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(app.selection.contains(id), label)
                    .clicked()
                {
                    app.select(vec![*id]);
                }
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width().max(40.), 20.),
                    egui::Sense::click_and_drag(),
                );
                let r = rect.shrink(6.);
                let y = r.center().y;
                let at = |k: u32| r.left() + r.width() * k as f32 / c.end as f32;
                let col = if app.selection.contains(id) {
                    egui::Color32::LIGHT_BLUE
                } else {
                    egui::Color32::GOLD
                };
                ui.painter().hline(r.x_range(), y, (1., col));
                for &k in t.keys.range(..=c.end).map(|(k, _)| k) {
                    let x = at(k);
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![
                            egui::pos2(x - 5., y),
                            egui::pos2(x, y - 5.),
                            egui::pos2(x + 5., y),
                            egui::pos2(x, y + 5.),
                        ],
                        col,
                        egui::Stroke::NONE,
                    ));
                }
                ui.painter()
                    .vline(at(f), rect.y_range(), (2., egui::Color32::WHITE));
                if let Some(pos) = response.interact_pointer_pos() {
                    app.motion.frame = (((pos.x - r.left()) / r.width()).clamp(0., 1.)
                        * c.end as f32)
                        .round() as u32;
                    app.motion.playing = false;
                }
            });
        }
    }
    let Some(&id) = app.selection.first() else {
        ui.label(tr("anim.select"));
        return;
    };
    let Ok((_, shape)) = app.doc().shape(id) else {
        return;
    };
    let center = shape.bounds().center();
    let mut pose = c.track(id).map_or_else(Pose::default, |t| t.at(f));
    let old = pose;
    ui.separator();
    ui.horizontal(|ui| {
        ui.strong(format!("#{}   /   {f}", id.0));
        if ui.button(tr("menu.anim.key")).clicked() {
            c.track_mut(id).keys.insert(f, pose);
        }
        if ui.button(tr("menu.anim.remove")).clicked() {
            c.track_mut(id).keys.remove(&f);
        }
    });
    values(ui, "anim.xy", &mut [&mut pose.x, &mut pose.y]);
    values(ui, "anim.angle", &mut [&mut pose.deg]);
    ui.horizontal(|ui| {
        ui.label(tr("anim.scale"));
        ui.add(egui::DragValue::new(&mut pose.scale).range(0.01..=10000.));
        ui.label(tr("anim.alpha"));
        ui.add(egui::DragValue::new(&mut pose.alpha).range(0..=100));
    });
    ui.checkbox(&mut pose.smooth, tr("anim.smooth"));
    if pose != old {
        c.track_mut(id).keys.insert(f, pose);
        app.motion.playing = false
    }
    let end = c.end;
    if c.track(id).is_some() {
        let t = c.track_mut(id);
        egui::CollapsingHeader::new(tr("anim.graph"))
            .default_open(true)
            .show(ui, |ui| {
                let (r, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 72.),
                    egui::Sense::click_and_drag(),
                );
                let low = t.keys.values().map(|k| k.deg).fold(0., f64::min);
                let high = t.keys.values().map(|k| k.deg).fold(0., f64::max);
                let pts = (0..=128)
                    .map(|i| {
                        let a = i as f32 / 128.;
                        let value = t.at((a * end as f32).round() as u32).deg;
                        egui::pos2(
                            r.left() + a * r.width(),
                            r.bottom()
                                - ((value - low) / (high - low).max(0.001)) as f32 * r.height(),
                        )
                    })
                    .collect();
                ui.painter()
                    .add(egui::Shape::line(pts, (1.5, egui::Color32::GOLD)));
                let x = r.left() + r.width() * f as f32 / end as f32;
                ui.painter()
                    .vline(x, r.y_range(), (1., egui::Color32::LIGHT_BLUE));
                if let Some(pos) = response.interact_pointer_pos() {
                    app.motion.frame = (((pos.x - r.left()) / r.width()).clamp(0., 1.) * end as f32)
                        .round() as u32;
                    app.motion.playing = false;
                }
            });
        let mut pivot = t.pivot.unwrap_or(center);
        values(ui, "anim.pivot", &mut [&mut pivot.x, &mut pivot.y]);
        if pivot != center || t.pivot.is_some() {
            t.pivot = Some(pivot)
        }
        let mut limited = t.limits.is_some();
        if ui.checkbox(&mut limited, tr("anim.limits")).changed() {
            t.limits = limited.then_some([-90., 90.])
        }
        if let Some([a, b]) = &mut t.limits {
            values(ui, "anim.angle", &mut [a, b]);
        }
        if let Some(parent) = t.parent {
            ui.label(format!("{} #{}", tr("menu.anim.parent"), parent.0));
        }
        if let Some(driver) = t.gear {
            ui.horizontal(|ui| {
                ui.label(format!("{} #{}", tr("anim.teeth"), driver.0));
                for n in &mut t.teeth {
                    ui.add(egui::DragValue::new(n).range(1..=10000));
                }
            });
        }
        if let Some(path) = t.path {
            ui.label(format!("{} #{}", tr("menu.anim.path"), path.0));
        }
    }
    ui.weak(tr("anim.pair"));
}
pub fn window(app: &mut App, ctx: &Context) {
    if let Some(job) = &app.motion.job {
        match job.try_recv() {
            Ok(result) => {
                app.status = result.err().unwrap_or_else(|| tr("anim.done"));
                app.motion.job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                app.status = tr("anim.invalid");
                app.motion.job = None;
            }
            _ => ctx.request_repaint_after(std::time::Duration::from_millis(150)),
        }
    }
    if !app.motion.open || !app.has_document() {
        return;
    }
    sync(app);
    let Some(project) = read(app) else { return };
    let mut c = project
        .pages
        .iter()
        .find(|x| x.0 == app.page)
        .map(|x| x.1.clone())
        .unwrap_or_default();
    let before = c.clone();
    c.fps = c.fps.clamp(1, 60);
    c.end = c.end.clamp(1, 3600);
    let mut open = true;
    egui::Window::new(tr("menu.anim.open"))
        .open(&mut open)
        .vscroll(true)
        .default_width(425.)
        .default_height(795.)
        .show(ctx, |ui| editor(app, ui, &mut c));
    if !open {
        app.motion.playing = false;
        app.motion.open = false;
        app.motion.texture = None
    }
    if before != c {
        save(app, project, c);
        ctx.request_repaint()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{geometry::Rect, ShapeKind};
    fn rect(app: &mut App, x: f64) -> ShapeId {
        app.new_shape(ShapeKind::Rect {
            rect: Rect::new(x, 10., x + 10., 20.),
            radius: 0.,
            corners: None,
        })
        .unwrap()
    }
    #[test]
    fn interpolate_and_hold() {
        let mut t = Track::default();
        t.keys.insert(0, Pose::default());
        t.keys.insert(
            20,
            Pose {
                x: 80.,
                ..Default::default()
            },
        );
        assert_eq!(t.at(5).x, 20.);
        t.keys.get_mut(&0).unwrap().smooth = true;
        assert_eq!(t.at(5).x, 12.5);
        assert_eq!(t.at(99).x, 80.);
    }
    #[test]
    fn gear_bounds_cycles_and_source() {
        let mut app = App::headless();
        let a = rect(&mut app, 10.);
        let b = rect(&mut app, 30.);
        let mut c = Clip::default();
        c.track_mut(a).keys.insert(
            0,
            Pose {
                deg: 90.,
                ..Default::default()
            },
        );
        c.track_mut(b).gear = Some(a);
        assert_eq!(c.evaluate(app.doc(), b, 0, &mut vec![]).unwrap().1, -45.);
        c.track_mut(b).limits = Some([-20., 20.]);
        assert_eq!(c.evaluate(app.doc(), b, 0, &mut vec![]).unwrap().1, -20.);
        let orig = app.doc().shape(b).unwrap().1.transform;
        let out = c.frame(app.doc(), app.page, 0).unwrap();
        assert_ne!(out.shape(b).unwrap().1.transform, orig);
        assert_eq!(app.doc().shape(b).unwrap().1.transform, orig);
        c.track_mut(a).parent = Some(b);
        assert!(c.frame(app.doc(), app.page, 0).is_none());
    }
    #[test]
    fn spin_and_undo() {
        let mut app = App::headless();
        let a = rect(&mut app, 10.);
        app.select(vec![a]);
        command(&mut app, "menu.anim.spin");
        assert_eq!(
            read(&app).unwrap().pages[0].1.track(a).unwrap().at(45).deg,
            180.
        );
        app.undo();
        assert!(app.doc().metadata.animation_v1.is_none());
    }
    #[test]
    fn native_round_trip_and_interference() {
        let mut app = App::headless();
        let a = rect(&mut app, 10.);
        let b = rect(&mut app, 15.);
        assert!((overlap(app.doc(), a, b).unwrap() - 50.).abs() < 0.001);
        app.select(vec![a]);
        command(&mut app, "menu.anim.spin");
        let mut bytes = vec![];
        app.doc()
            .write_tdraw_version(&mut bytes, tracedraw_core::document::TDRAW_FORMAT_VERSION)
            .unwrap();
        let doc = Document::from_tdraw_bytes(&bytes).unwrap();
        let saved: Project =
            serde_json::from_str(doc.metadata.animation_v1.as_ref().unwrap()).unwrap();
        assert_eq!(saved.pages[0].1.track(a).unwrap().at(90).deg, 360.);
    }
    #[test]
    fn path_and_parent() {
        let mut app = App::headless();
        let a = rect(&mut app, 10.);
        let b = rect(&mut app, 50.);
        let mut c = Clip::default();
        c.track_mut(a).keys.insert(
            0,
            Pose {
                x: 10.,
                ..Default::default()
            },
        );
        c.track_mut(b).parent = Some(a);
        let out = c.frame(app.doc(), app.page, 0).unwrap();
        assert!((out.shape(b).unwrap().1.bounds().center().x - 65.).abs() < 0.001);
        c.track_mut(b).parent = None;
        c.track_mut(b).path = Some(a);
        let out = c.frame(app.doc(), app.page, 0).unwrap();
        let center = out.shape(b).unwrap().1.bounds().center();
        assert!((center.x - 15.).abs() <= 5.001);
    }
    #[test]
    fn animated_gif() {
        use image::AnimationDecoder;
        let mut app = App::headless();
        let a = rect(&mut app, 10.);
        let mut clip = Clip {
            end: 1,
            ..Default::default()
        };
        clip.track_mut(a).keys.insert(0, Pose::default());
        clip.track_mut(a).keys.insert(
            1,
            Pose {
                x: 30.,
                ..Default::default()
            },
        );
        let path = std::env::temp_dir().join(format!("motion-{}.gif", std::process::id()));
        let file = std::fs::File::create_new(&path).unwrap();
        encode(app.doc(), app.page, &clip, file).unwrap();
        let data = std::fs::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let frames = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(data))
            .unwrap()
            .into_frames()
            .collect_frames()
            .unwrap();
        assert_eq!(frames.len(), 2);
    }
}
