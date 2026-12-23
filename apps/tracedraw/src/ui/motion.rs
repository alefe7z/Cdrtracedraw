//! Immutable frame evaluation. Transforms are relative to the original page.
mod arm;
mod physics;
mod timing;
use timing::Timing;
#[cfg(not(target_os = "android"))]
mod sequence;
#[cfg(not(target_os = "android"))]
mod video;
use crate::{app::App, i18n::tr};
use egui::Ui;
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
    #[serde(default)]
    timing: Timing,
    smooth: bool,
    #[serde(default)]
    handles: Option<[f64; 2]>,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0.,
            y: 0.,
            deg: 0.,
            scale: 100.,
            alpha: 100.,
            timing: Timing::Curve,
            smooth: false,
            handles: None,
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
struct Track {
    #[serde(default)]
    arm_tip: Option<Point>,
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
        let t = (f - l) as f64 / (r - l) as f64;
        let t = a.progress(t);
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Pose {
            x: mix(a.x, b.x),
            y: mix(a.y, b.y),
            deg: mix(a.deg, b.deg),
            scale: mix(a.scale, b.scale),
            alpha: mix(a.alpha, b.alpha),
            timing: a.timing,
            smooth: a.smooth,
            handles: a.handles,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Clip {
    #[serde(default)]
    world: physics::World,
    fps: u32,
    end: u32,
    #[serde(default)]
    ping_pong: bool,
    repeat: bool,
    tracks: Vec<(ShapeId, Track)>,
}
impl Default for Clip {
    fn default() -> Self {
        Self {
            world: Default::default(),
            fps: 30,
            end: 90,
            ping_pong: false,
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
    arm: Option<arm::Draft>,
    side: bool,
    floating: bool,
    preview: bool,
    tab: usize,
    copied: Option<Pose>,
    open: bool,
    reverse: bool,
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
        app.motion.arm = None;
        app.motion.frame = 0;
        app.motion.playing = false;
        app.motion.texture = None;
        app.motion.reverse = false;
        app.motion.clock = 0.;
    }
}
/// What every frame shows: the page, whatever moves on it.
fn camera(doc: &Document, page: PageId) -> Option<tracedraw_core::geometry::Rect> {
    let size = doc.page(page).ok()?.size;
    (size.width.is_finite() && size.height.is_finite() && size.width > 0. && size.height > 0.)
        .then(|| tracedraw_core::geometry::Rect::new(0., 0., size.width, size.height))
}
/// One frame, its longer side `long` pixels.
fn picture(doc: &Document, page: PageId, long: f64) -> Option<tiny_skia::Pixmap> {
    let area = camera(doc, page)?;
    let dpi = long * 25.4 / area.width().max(area.height());
    tracedraw_render::render_area_image(doc, page, area, dpi)
}
fn encode(doc: &Document, page: PageId, c: &Clip, file: std::fs::File) -> Result<(), String> {
    use image::codecs::gif::{GifEncoder, Repeat};
    let mut enc = GifEncoder::new_with_speed(file, 10);
    if c.repeat {
        enc.set_repeat(Repeat::Infinite)
            .map_err(|e| e.to_string())?
    }
    for (index, f) in c.sequence().enumerate() {
        let index = index as u32;
        let frame = c.frame(doc, page, f).ok_or_else(|| tr("anim.invalid"))?;
        let pm = picture(&frame, page, 800.)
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
            image::Delay::from_numer_denom_ms((ticks(index + 1) - ticks(index)) * 10, 1),
        ))
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn export(app: &mut App, c: &Clip, format: &'static str) {
    #[cfg(not(target_os = "android"))]
    if app.motion.job.is_none() {
        let doc = app.doc().clone();
        let page = app.page;
        let clip = c.clone();
        let start = move |app: &mut App, path: std::path::PathBuf| {
            if app.motion.job.is_some() {
                return;
            }
            let (tx, rx) = std::sync::mpsc::channel();
            app.motion.job = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(write_to(&doc, page, &clip, &path, format));
            });
        };
        if format == "png" {
            if let crate::files::FolderAction::PickFolder(token) =
                crate::files::FolderUse::ExportAssets.action()
            {
                let name = format!("CD-Draw-{}fps", c.fps);
                crate::files::pick_folder_with(token, None, move |app, dir| start(app, dir.join(name)));
            }
        } else {
            crate::files::Dialog::new()
                .add_filter(format.to_uppercase(), &[format])
                .set_file_name(format!("animation.{format}"))
                .save_file(app, start);
        }
    }
}
/// Written beside its place first: a file of that name stays until the
/// new one is whole.
#[cfg(not(target_os = "android"))]
fn write_to(doc: &Document, page: PageId, c: &Clip, path: &std::path::Path, format: &str) -> Result<(), String> {
    if format == "png" {
        return sequence::write(doc, page, c, path);
    }
    let part = path.with_extension(format!("{format}.part"));
    let file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let made = if format == "gif" {
        encode(doc, page, c, file)
    } else {
        video::encode(doc, page, c, file, format)
    };
    let made = made.and_then(|()| std::fs::rename(&part, path).map_err(|e| e.to_string()));
    if made.is_err() {
        let _ = std::fs::remove_file(part);
    }
    made
}
pub(crate) fn command(app: &mut App, key: &str) {
    if !app.has_document() {
        return;
    }
    sync(app);
    if !app.motion.open || key == "menu.anim.open" {
        app.motion.side = true;
        app.motion.preview = true;
    }
    if matches!(
        key,
        "menu.anim.gear" | "menu.anim.parent" | "menu.anim.path" | "menu.anim.rig"
    ) {
        app.motion.tab = 2;
        app.motion.side = true;
    }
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
        "menu.anim.open" | "menu.anim.rig" => return,
        "menu.anim.curves" | "menu.anim.keys" => {
            app.motion.tab = usize::from(key == "menu.anim.curves");
            app.motion.side = true;
            return;
        }
        "menu.anim.play" => {
            app.motion.playing = !app.motion.playing;
            if app.motion.playing && f == c.end && !c.ping_pong {
                app.motion.frame = 0
            }
            return;
        }
        "menu.anim.stop" => {
            app.motion.playing = false;
            app.motion.reverse = false;
            app.motion.clock = 0.;
            app.motion.frame = 0;
            return;
        }
        "menu.anim.arm" => {
            app.motion.tab = 4;
            app.motion.side = true;
            app.motion.playing = false;
            app.motion.preview = false;
            return;
        }
        "menu.anim.physics" => {
            app.motion.tab = 3;
            app.motion.side = true;
            app.motion.preview = false;
            app.motion.playing = false;
            return;
        }
        "menu.anim.export" | "menu.anim.png" | "menu.anim.mp4" | "menu.anim.webm" => {
            if !cfg!(test) {
                export(
                    app,
                    &c,
                    match key {
                        "menu.anim.png" => "png",
                        "menu.anim.mp4" => "mp4",
                        "menu.anim.webm" => "webm",
                        _ => "gif",
                    },
                );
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
            t.arm_tip = None;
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
        "menu.anim.keys",
        "menu.anim.curves",
        "menu.anim.rig",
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
        "menu.anim.arm",
        "menu.anim.physics",
        "menu.anim.export",
        "menu.anim.png",
        "menu.anim.mp4",
        "menu.anim.webm",
    ] {
        if cfg!(target_os = "android")
            && matches!(
                key,
                "menu.anim.export" | "menu.anim.png" | "menu.anim.mp4" | "menu.anim.webm"
            )
        {
            continue;
        }
        if matches!(
            key,
            "menu.anim.play" | "menu.anim.key" | "menu.anim.check" | "menu.anim.export"
        ) {
            super::menus::sep(ui);
        }
        if super::menus::item(ui, key, "", app.has_document()) {
            command(app, key)
        }
    }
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
use super::field::NumField;
use egui::{pos2, vec2, Align2, Color32 as C, FontId, Rect, Sense, Stroke};
const BLUE: C = C::from_rgb(45, 158, 250);
const GOLD: C = C::from_rgb(251, 183, 49);
fn ease(t: f64, h: [f64; 2]) -> f64 {
    let u = 1. - t;
    3. * u * u * t * h[0] + 3. * u * t * t * h[1] + t * t * t
}
fn icon(ui: &mut Ui, n: usize, label: &str, on: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(28., 26.), Sense::click());
    let p = ui.painter();
    let c = r.center();
    let col = ui.visuals().text_color();
    if on || res.hovered() {
        p.rect_filled(
            r,
            3.,
            if on {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().widgets.hovered.bg_fill
            },
        );
    }
    let line = |x, y, u, v| {
        p.line_segment([c + vec2(x, y), c + vec2(u, v)], (1.6, col));
    };
    match n {
        0 | 1 | 2 | 3 | 4 => {
            let d = if n < 2 { -1. } else { 1. };
            p.add(egui::Shape::convex_polygon(
                vec![
                    c + vec2(-4. * d, -6.),
                    c + vec2(5. * d, 0.),
                    c + vec2(-4. * d, 6.),
                ],
                col,
                Stroke::NONE,
            ));
            if n != 2 {
                let x = if n == 0 || n == 4 { 7. * d } else { -7. * d };
                line(x, -6., x, 6.)
            }
        }
        5 => {
            for x in [-3., 3.] {
                p.rect_filled(
                    Rect::from_center_size(c + vec2(x, 0.), vec2(3., 12.)),
                    0.,
                    col,
                );
            }
        }
        6 => {
            line(-5., -5., 5., 5.);
            line(-5., 5., 5., -5.);
        }
        7 => {
            p.circle_stroke(c, 7., (1.5, col));
            p.circle_filled(c, 3., col);
        }
        _ => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(16., 13.)),
                2.,
                (1.4, col),
                egui::StrokeKind::Inside,
            );
            line(-6., -2., 6., -2.);
        }
    }
    res.on_hover_text(tr(label)).clicked()
}
fn ruler(app: &mut App, ui: &mut Ui, c: &mut Clip) {
    let p = &mut app.motion;
    ui.horizontal_wrapped(|ui| {
        ui.strong(tr("anim.time"));
        ui.separator();
        for i in 0..5 {
            if icon(
                ui,
                if i == 2 && p.playing { 5 } else { i },
                [
                    "menu.anim.stop",
                    "anim.prev",
                    "menu.anim.play",
                    "anim.next",
                    "anim.last",
                ][i],
                i == 2 && p.playing,
            ) {
                if i == 2 {
                    if !p.playing && p.frame >= c.end && !c.ping_pong {
                        p.frame = 0
                    }
                    p.playing = !p.playing
                } else {
                    p.playing = false;
                    p.reverse = false;
                    p.clock = 0.;
                    p.frame = match i {
                        0 => 0,
                        1 => p.frame.saturating_sub(1),
                        3 => (p.frame + 1).min(c.end),
                        _ => c.end,
                    };
                }
            }
        }
        ui.add(NumField::new(&mut p.frame).range(0..=c.end).width(65.));
        ui.monospace(format!("{:.3} s", p.frame as f64 / c.fps as f64));
        ui.separator();
        ui.label("FPS");
        ui.add(NumField::new(&mut c.fps).range(1..=60).width(50.));
        ui.label(tr("anim.end"));
        ui.add(NumField::new(&mut c.end).range(1..=3600).width(68.));
        if ui.checkbox(&mut c.repeat, tr("anim.loop")).changed() {
            c.ping_pong = false;
            p.reverse = false;
        }
        if ui.checkbox(&mut c.ping_pong, tr("anim.ping")).changed() {
            p.reverse = false;
            if c.ping_pong {
                c.repeat = true;
            }
        }
        if ui.selectable_label(p.preview, tr("anim.preview")).clicked() {
            p.preview = !p.preview;
            if !p.preview {
                p.playing = false;
            }
        }
        if icon(ui, 8, "anim.panel", p.side) {
            p.side = !p.side
        }
        if icon(ui, 6, "anim.close", false) {
            p.open = false;
            p.playing = false;
            p.texture = None;
        }
    });
    if p.playing {
        p.preview = true;
        p.clock += ui.input(|i| i.stable_dt) as f64 * c.fps as f64;
        let advance = p.clock.floor() as u32;
        p.clock -= advance as f64;
        (p.frame, p.reverse, p.playing) = c.advance(p.frame, p.reverse, advance);
        ui.ctx().request_repaint();
    }
    p.frame = p.frame.min(c.end);
    ui.separator();
    let w = ui.available_width();
    let left = (w * 0.23).min(172.);
    let rows = c
        .tracks
        .iter()
        .filter_map(|(id, t)| {
            app.doc().shape(*id).ok().map(|(_, s)| {
                (
                    *id,
                    t,
                    s.name.clone().unwrap_or_else(|| format!("#{}", id.0)),
                )
            })
        })
        .collect::<Vec<_>>();
    if rows.is_empty() && app.selection.is_empty() {
        ui.label(tr("anim.select"));
    }
    egui::ScrollArea::vertical()
        .id_salt("tracks")
        .show(ui, |ui| {
            let (r, res) = ui.allocate_exact_size(
                vec2(w, 25. + 25. * rows.len() as f32),
                Sense::click_and_drag(),
            );
            let chart = Rect::from_min_max(
                pos2(r.left() + left, r.top()),
                pos2(r.right() - 18., r.bottom()),
            );
            if chart.width() < 20. {
                return;
            }
            let x = |k: u32| chart.left() + chart.width() * k as f32 / c.end as f32;
            let paint = ui.painter();
            let fg = ui.visuals().text_color();
            let faint = ui.visuals().widgets.noninteractive.bg_stroke;
            paint.text(
                r.min + vec2(8., 12.),
                Align2::LEFT_CENTER,
                tr("anim.layer"),
                FontId::proportional(12.),
                fg,
            );
            let divisions = ((chart.width() / 75.) as u32).clamp(1, 16).min(c.end);
            for i in 0..=divisions {
                let k = i * c.end / divisions;
                paint.vline(x(k), r.y_range(), faint);
                paint.text(
                    pos2(x(k), r.top() + 11.),
                    Align2::CENTER_CENTER,
                    format!("{:.1}s", k as f32 / c.fps as f32),
                    FontId::monospace(11.),
                    fg,
                );
            }
            if let Some(m) = res.interact_pointer_pos() {
                if m.x >= chart.left() - 5. {
                    app.motion.frame = (((m.x - chart.left()) / chart.width()).clamp(0., 1.)
                        * c.end as f32)
                        .round() as u32;
                    app.motion.playing = false;
                }
                if m.y >= r.top() + 25. {
                    if let Some(row) = rows.get(((m.y - r.top() - 25.) / 25.) as usize) {
                        app.select(vec![row.0]);
                    }
                }
            }
            for (i, (id, t, name)) in rows.iter().enumerate() {
                let y = r.top() + 37.5 + i as f32 * 25.;
                let col = [
                    BLUE,
                    GOLD,
                    C::from_rgb(110, 205, 138),
                    C::from_rgb(196, 137, 255),
                ][i % 4];
                if app.selection.contains(id) {
                    paint.rect_filled(
                        Rect::from_min_size(pos2(r.left(), y - 12.), vec2(left - 10., 24.)),
                        2.,
                        ui.visuals().selection.bg_fill,
                    );
                }
                paint.hline(r.x_range(), y - 12.5, faint);
                paint.circle_filled(pos2(r.left() + 10., y), 3., col);
                paint
                    .with_clip_rect(paint.clip_rect().intersect(Rect::from_min_max(
                        r.min,
                        pos2(chart.left() - 12., r.bottom()),
                    )))
                    .text(
                        pos2(r.left() + 22., y),
                        Align2::LEFT_CENTER,
                        name,
                        FontId::proportional(13.),
                        fg,
                    );
                paint.hline(chart.x_range(), y, (1.5, col));
                for &k in t.keys.keys().filter(|k| **k <= c.end) {
                    let a = pos2(x(k), y);
                    paint.add(egui::Shape::convex_polygon(
                        vec![
                            a + vec2(0., -6.),
                            a + vec2(6., 0.),
                            a + vec2(0., 6.),
                            a + vec2(-6., 0.),
                        ],
                        col,
                        (1., C::BLACK),
                    ));
                    paint.circle_filled(a, 1.6, C::WHITE);
                }
            }
            let px = x(app.motion.frame);
            paint.vline(px, r.y_range(), (2., BLUE));
            let a = pos2(px, r.top() + 18.);
            paint.add(egui::Shape::convex_polygon(
                vec![a - vec2(6., 0.), a + vec2(6., 0.), a + vec2(0., 8.)],
                BLUE,
                Stroke::NONE,
            ));
        });
}
fn graph(ui: &mut Ui, pose: &mut Pose) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 163.), Sense::hover());
    let r = rect.shrink2(vec2(16., 24.));
    let p = ui.painter().clone();
    let map = |x: f64, y: f64| {
        pos2(
            r.left() + r.width() * x as f32,
            r.bottom() - r.height() * y as f32,
        )
    };
    p.rect_filled(rect, 4., ui.visuals().extreme_bg_color);
    for i in 0..=8 {
        let a = map(i as f64 / 8., i as f64 / 8.);
        p.hline(r.x_range(), a.y, (1., C::from_gray(74)));
        p.vline(a.x, r.y_range(), (1., C::from_gray(74)));
    }
    let mut h = if pose.smooth {
        pose.handles.unwrap_or([0., 1.])
    } else {
        [1. / 3., 2. / 3.]
    };
    if pose.timing == Timing::Curve {
        for i in 0..2 {
            let a = map((i + 1) as f64 / 3., h[i]);
            let b = map(i as f64, i as f64);
            let res = ui.interact(
                Rect::from_center_size(a, vec2(20., 20.)),
                ui.id().with(("handle", i)),
                Sense::drag(),
            );
            if res.dragged() {
                if let Some(pos) = res.interact_pointer_pos() {
                    h[i] = ((r.bottom() - pos.y) / r.height()).clamp(0., 1.) as f64;
                    pose.smooth = true;
                    pose.handles = Some(h);
                }
            }
            p.line_segment([b, a], (1.2, BLUE));
            p.circle_filled(a, 4., BLUE);
            p.circle_stroke(a, 4., (1., C::WHITE));
            p.circle_filled(b, 4., GOLD);
        }
    }
    let pts = (0..=100)
        .map(|i| {
            let t = i as f64 / 100.;
            map(t, pose.progress(t))
        })
        .collect();
    p.add(egui::Shape::line(pts, (2., GOLD)));
    ui.horizontal_wrapped(|ui| {
        for (k, v) in [
            ("anim.linear", None),
            ("anim.ease", Some([0., 1.])),
            ("anim.in", Some([0., 0.33])),
            ("anim.out", Some([0.67, 1.])),
        ] {
            if ui
                .selectable_label(
                    pose.timing == Timing::Curve
                        && if pose.smooth {
                            pose.handles.or(Some([0., 1.])) == v
                        } else {
                            v.is_none()
                        },
                    tr(k),
                )
                .clicked()
            {
                pose.timing = Timing::Curve;
                pose.smooth = v.is_some();
                pose.handles = v;
            }
        }
        for (label, timing) in [
            ("anim.hold", Timing::Hold),
            ("anim.power", Timing::Power(-2.)),
            ("anim.b_in", Timing::BounceIn),
            ("anim.b_out", Timing::Bounce),
            ("anim.b_both", Timing::BounceBoth),
        ] {
            if ui
                .selectable_label(
                    std::mem::discriminant(&pose.timing) == std::mem::discriminant(&timing),
                    tr(label),
                )
                .clicked()
            {
                pose.timing = timing;
            }
        }
    });
    if let Timing::Power(c) = &mut pose.timing {
        ui.horizontal(|ui| {
            ui.label(tr("anim.factor"));
            ui.add(NumField::new(c).width(80.).range(-10.0..=10.0));
        });
        ui.weak(tr("anim.factor_help"));
    }
}
fn mechanics(ui: &mut Ui, teeth: [u32; 2], angle: f64) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 134.), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 3., C::from_rgb(245, 247, 249));
    let ratio = teeth[0] as f64 / teeth[1].max(1) as f64;
    let factor = 56. / teeth[0].max(teeth[1]).max(1) as f32;
    let radius = teeth.map(|n| (factor * n as f32).max(12.));
    for i in 0..2 {
        let center = r.center() + vec2(if i == 0 { -radius[1] } else { radius[0] }, 0.);
        let n = teeth[i].clamp(6, 72);
        let a = if i == 0 {
            -angle / ratio.max(0.001)
        } else {
            angle
        };
        let col = if i == 0 {
            C::from_rgb(0, 164, 167)
        } else {
            C::from_rgb(245, 144, 24)
        };
        for k in 0..n {
            let dir = egui::Vec2::angled(
                a.to_radians() as f32 + k as f32 * std::f32::consts::TAU / n as f32,
            );
            p.line_segment(
                [
                    center + dir * (radius[i] - 5.),
                    center + dir * (radius[i] + 2.),
                ],
                (radius[i] * 3.3 / n as f32, col),
            );
        }
        p.circle_filled(center, radius[i] - 3., col);
        p.line_segment(
            [
                center,
                center + egui::Vec2::angled(a.to_radians() as f32) * (radius[i] - 5.),
            ],
            (2., C::WHITE),
        );
        p.circle(center, 7., C::WHITE, (2., C::from_gray(70)));
    }
}
fn inspector(app: &mut App, ui: &mut Ui, c: &mut Clip) {
    let f = app.motion.frame;
    ui.horizontal(|ui| {
        ui.strong(tr("anim.properties"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon(ui, 6, "anim.close", false) {
                app.motion.side = false;
            }
            if icon(ui, 8, "anim.float", app.motion.floating) {
                app.motion.floating = !app.motion.floating;
            }
        });
    });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        for (i, key) in [
            "anim.keys",
            "anim.curves",
            "anim.rig",
            "anim.physics",
            "anim.arm",
        ]
        .iter()
        .enumerate()
        {
            if ui.selectable_label(app.motion.tab == i, tr(key)).clicked() {
                app.motion.tab = i
            }
        }
    });
    ui.separator();
    if app.motion.tab == 4 {
        arm::panel(app, ui, c);
        return;
    }
    let Some(&id) = app.selection.first() else {
        ui.label(tr("anim.select"));
        return;
    };
    let Ok((_, shape)) = app.doc().shape(id) else {
        return;
    };
    if app.motion.tab == 3 {
        physics::panel(app, ui, c, id);
        return;
    }
    let center = shape.bounds().center();
    let name = shape.name.clone().unwrap_or_else(|| format!("#{}", id.0));
    ui.horizontal(|ui| {
        ui.strong(name);
        ui.separator();
        ui.label(format!("{}  {f}", tr("anim.frame")));
    });
    let mut pose = c.track(id).map_or_else(Pose::default, |t| t.at(f));
    let old = pose;
    ui.horizontal_wrapped(|ui| {
        for (i, k) in ["anim.add", "anim.delete", "anim.copy", "anim.paste"]
            .iter()
            .enumerate()
        {
            if ui.button(tr(k)).clicked() {
                match i {
                    0 => {
                        c.track_mut(id).keys.insert(f, pose);
                    }
                    1 => {
                        c.track_mut(id).keys.remove(&f);
                    }
                    2 => app.motion.copied = Some(pose),
                    _ => {
                        if let Some(a) = app.motion.copied {
                            pose = a;
                            c.track_mut(id).keys.insert(f, a);
                        }
                    }
                }
            }
        }
    });
    ui.separator();
    if app.motion.tab == 0 {
        egui::Grid::new("pose_fields")
            .spacing([12., 10.])
            .show(ui, |ui| {
                for (label, v, suffix, min, max) in [
                    ("anim.x", &mut pose.x, " mm", -1e6, 1e6),
                    ("anim.y", &mut pose.y, " mm", -1e6, 1e6),
                    ("anim.scale", &mut pose.scale, " %", 0.01, 10000.),
                    ("anim.angle", &mut pose.deg, "°", -1e6, 1e6),
                    ("anim.alpha", &mut pose.alpha, " %", 0., 100.),
                ] {
                    ui.label(tr(label));
                    ui.add(NumField::new(v).range(min..=max).width(126.).suffix(suffix));
                    ui.end_row();
                }
            });
        ui.separator();
    }
    if app.motion.tab < 2 {
        ui.strong(tr("anim.interpolation"));
        graph(ui, &mut pose);
        if pose.timing == Timing::Curve {
            ui.weak(tr("anim.handles"));
        }
        if pose != old {
            c.track_mut(id).keys.insert(f, pose);
            app.motion.playing = false;
        }
    } else {
        let angle = c
            .evaluate(app.doc(), id, f, &mut vec![])
            .map(|v| v.1)
            .unwrap_or_default();
        let mut t = c.track(id).cloned().unwrap_or_else(|| Track {
            teeth: [20, 40],
            ..Default::default()
        });
        let before = t.clone();
        if let Some(driver) = t.gear {
            mechanics(ui, t.teeth, angle);
            ui.label(format!("{} #{}", tr("anim.teeth"), driver.0));
            ui.horizontal(|ui| {
                for n in &mut t.teeth {
                    ui.add(NumField::new(n).range(1..=10000).width(72.));
                }
                ui.strong(format!(
                    "× {:.3}",
                    -(t.teeth[0] as f64) / t.teeth[1].max(1) as f64
                ));
            });
        }
        ui.label(format!("{}   {:.2}°", tr("anim.angle"), angle));
        if let Some(parent) = t.parent {
            ui.label(format!("{} #{}", tr("menu.anim.parent"), parent.0));
        }
        if let Some(path) = t.path {
            ui.label(format!("{} #{}", tr("menu.anim.path"), path.0));
        }
        ui.separator();
        ui.strong(tr("anim.pivot"));
        let mut pivot = t.pivot.unwrap_or(center);
        ui.horizontal(|ui| {
            for (name, v) in [("X", &mut pivot.x), ("Y", &mut pivot.y)] {
                ui.label(name);
                ui.add(NumField::new(v).width(86.).suffix(" mm"));
            }
        });
        if pivot != center || t.pivot.is_some() {
            t.pivot = Some(pivot)
        }
        let mut limited = t.limits.is_some();
        if ui.checkbox(&mut limited, tr("anim.limits")).changed() {
            t.limits = limited.then_some([-90., 90.]);
        }
        if let Some([a, b]) = &mut t.limits {
            ui.horizontal(|ui| {
                ui.label("Min");
                ui.add(NumField::new(a).width(77.).suffix("°"));
                ui.label("Max");
                ui.add(NumField::new(b).width(77.).suffix("°"));
            });
        }
        if ui.button(tr("menu.anim.unlink")).clicked() {
            t.parent = None;
            t.gear = None;
            t.path = None;
            t.arm_tip = None;
        }
        if before != t {
            *c.track_mut(id) = t
        }
        ui.weak(tr("anim.pair"));
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("menu.anim.spin")).clicked() {
            let end = c.end;
            let t = c.track_mut(id);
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
        if !cfg!(target_os = "android")
            && ui
                .add_enabled(
                    app.motion.job.is_none(),
                    egui::Button::new(tr("menu.anim.export")).selected(true),
                )
                .clicked()
        {
            export(app, c, "gif");
        }
    });
}
pub fn preview(app: &mut App, ui: &mut Ui) -> bool {
    if !app.motion.open || !app.motion.preview {
        return false;
    }
    let Some(project) = read(app) else {
        return false;
    };
    let c = project
        .pages
        .into_iter()
        .find(|x| x.0 == app.page)
        .map(|x| x.1)
        .unwrap_or_default();
    let f = app.motion.frame;
    let rev = app.engine.revision();
    if app.motion.texture.as_ref().map(|v| (v.0, v.1)) != Some((rev, f)) {
        let image = c
            .frame(app.doc(), app.page, f)
            .and_then(|doc| picture(&doc, app.page, 1080.));
        app.motion.texture = image.map(|pm| {
            let pixels = egui::ColorImage::from_rgba_premultiplied(
                [pm.width() as usize, pm.height() as usize],
                pm.data(),
            );
            (
                rev,
                f,
                ui.ctx()
                    .load_texture("animation", pixels, Default::default()),
            )
        });
    }
    let r = ui.available_rect_before_wrap();
    // The bars and boxes over the drawing window are placed by it, also when
    // the preview was open before the drawing was ever shown.
    app.canvas_rect = r;
    ui.painter().rect_filled(r, 0., C::from_gray(29));
    if let Some((_, _, tex)) = &app.motion.texture {
        let size = tex.size_vec2();
        let scale = ((r.width() - 30.) / size.x)
            .min((r.height() - 30.) / size.y)
            .max(0.01);
        let paper = Rect::from_center_size(r.center(), size * scale);
        ui.painter().rect_filled(paper, 0., C::WHITE);
        ui.painter().image(
            tex.id(),
            paper,
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            C::WHITE,
        );
    } else {
        ui.label(tr("anim.invalid"));
    }
    true
}

pub fn workspace(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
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
    egui::Panel::bottom("motion_timeline")
        .resizable(true)
        .default_size(185.)
        .min_size(108.)
        .max_size((ui.available_height() * 0.55).max(108.))
        .show(ui, |ui| ruler(app, ui, &mut c));
    if app.motion.open && app.motion.side {
        if app.motion.floating || ui.available_width() < 600. {
            let mut open = true;
            egui::Window::new(tr("anim.properties"))
                .open(&mut open)
                .default_width(330.)
                .vscroll(true)
                .show(&ctx, |ui| inspector(app, ui, &mut c));
            if !open {
                app.motion.side = false;
            }
        } else {
            egui::Panel::right("motion_properties")
                .default_size(338.)
                .min_size(296.)
                .max_size(480.)
                .resizable(true)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| inspector(app, ui, &mut c));
                });
        }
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
    pub(super) fn rect(app: &mut App, x: f64) -> ShapeId {
        app.new_shape(ShapeKind::Rect {
            rect: Rect::new(x, 10., x + 10., 20.),
            radius: 0.,
            corners: None,
        })
        .unwrap()
    }
    #[test]
    fn boxes_over_the_drawing_have_a_place_in_the_preview() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        command(&mut app, "menu.anim.open");
        assert!(app.motion.preview && !app.canvas_rect.is_positive());
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(pos2(0., 0.), vec2(1400., 900.))),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| crate::ui::root(&mut app, ui)).textures_delta.clear();
        assert!(app.canvas_rect.is_positive() && app.canvas_rect.is_finite());
    }
    #[test]
    fn frames_show_the_page_while_things_move() {
        use image::AnimationDecoder;
        let mut app = App::headless();
        let id = rect(&mut app, 10.);
        let mut c = Clip { fps: 10, end: 1, ..Default::default() };
        let t = c.track_mut(id);
        t.keys.insert(0, Pose::default());
        t.keys.insert(1, Pose { x: 100., ..Default::default() });
        let path = std::env::temp_dir().join(format!("motion-page-{}.gif", std::process::id()));
        std::fs::write(&path, b"old").unwrap();
        write_to(app.doc(), app.page, &c, &path, "gif").unwrap();
        let file = std::io::BufReader::new(std::fs::File::open(&path).unwrap());
        let frames = image::codecs::gif::GifDecoder::new(file).unwrap().into_frames().collect_frames().unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(!path.with_extension("gif.part").exists());
        let page = app.doc().page(app.page).unwrap().size;
        for f in &frames {
            let (w, h) = f.buffer().dimensions();
            assert_eq!(w.max(h), 800);
            assert!((w as f64 / h as f64 - page.width / page.height).abs() < 0.01);
        }
        // The outline of the square, found where the page has it.
        let left = |i: usize| {
            let b = frames[i].buffer();
            let x = b.enumerate_pixels().filter(|(_, _, p)| p[0] < 200).map(|(x, _, _)| x).min().unwrap();
            x as f64 * page.width / b.width() as f64
        };
        assert!((left(0) - 10.).abs() < 1., "{}", left(0));
        assert!((left(1) - 110.).abs() < 1., "{}", left(1));
    }
    #[test]
    fn handles_change_sampling() {
        let mut t = Track::default();
        t.keys.insert(
            0,
            Pose {
                smooth: true,
                handles: Some([0., 0.]),
                ..Default::default()
            },
        );
        t.keys.insert(
            10,
            Pose {
                x: 80.,
                ..Default::default()
            },
        );
        assert_eq!(t.at(5).x, 10.);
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
