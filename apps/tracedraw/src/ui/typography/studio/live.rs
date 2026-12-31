//! Compiled OpenType proof and glyph-local anchors in 1000 UPM, Y up.
use super::*;
use std::{sync::Mutex, time::Duration};

// Unicode 15 combining classes used by build_family.mark_side.
pub(super) fn side(c: char) -> Option<&'static str> {
    match c as u32 {
        0x300..=0x315
        | 0x31a
        | 0x33d..=0x344
        | 0x346
        | 0x34a..=0x34c
        | 0x350..=0x352
        | 0x357..=0x358
        | 0x35b
        | 0x35d..=0x35e
        | 0x360..=0x361
        | 0x363..=0x36f
        | 0x483..=0x487
        | 0x592..=0x595
        | 0x597..=0x599
        | 0x59c..=0x5a1
        | 0x5a8..=0x5a9
        | 0x5ab..=0x5ac
        | 0x5ae..=0x5af
        | 0x5c4
        | 0x610..=0x619
        | 0x64b..=0x64c
        | 0x64e..=0x64f
        | 0x651..=0x654
        | 0x657..=0x65b
        | 0x65d..=0x65e
        | 0x670
        | 0x6d6..=0x6dc
        | 0x6df..=0x6e2
        | 0x6e4
        | 0x6e7..=0x6e8
        | 0x6eb..=0x6ec
        | 0x730
        | 0x732..=0x733
        | 0x735..=0x736
        | 0x73a
        | 0x73d
        | 0x73f..=0x741
        | 0x743
        | 0x745
        | 0x747
        | 0x749..=0x74a
        | 0x7eb..=0x7f1
        | 0x7f3
        | 0x816..=0x819
        | 0x81b..=0x823
        | 0x825..=0x827
        | 0x829..=0x82d
        | 0x898
        | 0x89c..=0x89f
        | 0x8ca..=0x8ce
        | 0x8d4..=0x8e1
        | 0x8e4..=0x8e5
        | 0x8e7..=0x8e8
        | 0x8ea..=0x8ec
        | 0x8f0..=0x8f1
        | 0x8f3..=0x8f5
        | 0x8f7..=0x8f8
        | 0x8fb..=0x8ff
        | 0x951
        | 0x953..=0x954
        | 0x9fe
        | 0xf82..=0xf83
        | 0xf86..=0xf87
        | 0x135d..=0x135f
        | 0x17dd
        | 0x18a9
        | 0x193a
        | 0x1a17
        | 0x1a75..=0x1a7c
        | 0x1ab0..=0x1ab4
        | 0x1abb..=0x1abc
        | 0x1ac1..=0x1ac2
        | 0x1ac5..=0x1ac9
        | 0x1acb..=0x1ace
        | 0x1b6b
        | 0x1b6d..=0x1b73
        | 0x1cd0..=0x1cd2
        | 0x1cda..=0x1cdb
        | 0x1ce0
        | 0x1cf4
        | 0x1cf8..=0x1cf9
        | 0x1dc0..=0x1dc1
        | 0x1dc3..=0x1dc9
        | 0x1dcb..=0x1dcd
        | 0x1dd1..=0x1df8
        | 0x1dfb
        | 0x1dfe
        | 0x20d0..=0x20d1
        | 0x20d4..=0x20d7
        | 0x20db..=0x20dc
        | 0x20e1
        | 0x20e7
        | 0x20e9
        | 0x20f0
        | 0x2cef..=0x2cf1
        | 0x2de0..=0x2dff
        | 0x302b..=0x302c
        | 0xa66f
        | 0xa674..=0xa67d
        | 0xa69e..=0xa69f
        | 0xa6f0..=0xa6f1
        | 0xa8e0..=0xa8f1
        | 0xaab0
        | 0xaab2..=0xaab3
        | 0xaab7..=0xaab8
        | 0xaabe..=0xaabf
        | 0xaac1
        | 0xfe20..=0xfe26
        | 0xfe2e..=0xfe2f
        | 0x10376..=0x1037a
        | 0x10a0f
        | 0x10a38
        | 0x10ae5
        | 0x10d24..=0x10d27
        | 0x10eab..=0x10eac
        | 0x10f48..=0x10f4a
        | 0x10f4c
        | 0x10f82
        | 0x10f84
        | 0x11100..=0x11102
        | 0x11366..=0x1136c
        | 0x11370..=0x11374
        | 0x1145e
        | 0x16b30..=0x16b36
        | 0x1d185..=0x1d189
        | 0x1d1aa..=0x1d1ad
        | 0x1d242..=0x1d244
        | 0x1e000..=0x1e006
        | 0x1e008..=0x1e018
        | 0x1e01b..=0x1e021
        | 0x1e023..=0x1e024
        | 0x1e026..=0x1e02a
        | 0x1e08f
        | 0x1e130..=0x1e136
        | 0x1e2ae
        | 0x1e2ec..=0x1e2ef
        | 0x1e4ec..=0x1e4ed
        | 0x1e4ef
        | 0x1e944..=0x1e949 => Some("above"),
        0x316..=0x319
        | 0x31c..=0x333
        | 0x339..=0x33c
        | 0x347..=0x349
        | 0x34d..=0x34e
        | 0x353..=0x356
        | 0x359..=0x35a
        | 0x35c
        | 0x35f
        | 0x362
        | 0x591
        | 0x596
        | 0x59a..=0x59b
        | 0x5a2..=0x5a7
        | 0x5aa
        | 0x5ad
        | 0x5c5
        | 0x61a
        | 0x64d
        | 0x650
        | 0x655..=0x656
        | 0x65c
        | 0x65f
        | 0x6e3
        | 0x6ea
        | 0x6ed
        | 0x731
        | 0x734
        | 0x737..=0x739
        | 0x73b..=0x73c
        | 0x73e
        | 0x742
        | 0x744
        | 0x746
        | 0x748
        | 0x7f2
        | 0x7fd
        | 0x859..=0x85b
        | 0x899..=0x89b
        | 0x8cf..=0x8d3
        | 0x8e3
        | 0x8e6
        | 0x8e9
        | 0x8ed..=0x8ef
        | 0x8f2
        | 0x8f6
        | 0x8f9..=0x8fa
        | 0x952
        | 0xf18..=0xf19
        | 0xf35
        | 0xf37
        | 0xfc6
        | 0x108d
        | 0x1939
        | 0x193b
        | 0x1a18
        | 0x1a7f
        | 0x1ab5..=0x1aba
        | 0x1abd
        | 0x1abf..=0x1ac0
        | 0x1ac3..=0x1ac4
        | 0x1aca
        | 0x1b6c
        | 0x1cd5..=0x1cd9
        | 0x1cdc..=0x1cdf
        | 0x1ced
        | 0x1dc2
        | 0x1dca
        | 0x1dcf..=0x1dd0
        | 0x1df9..=0x1dfa
        | 0x1dfc..=0x1dfd
        | 0x1dff
        | 0x20e8
        | 0x20ec..=0x20ef
        | 0x302a
        | 0x302d
        | 0xa92b..=0xa92d
        | 0xaab4
        | 0xfe27..=0xfe2d
        | 0x101fd
        | 0x102e0
        | 0x10a0d
        | 0x10a3a
        | 0x10ae6
        | 0x10efd..=0x10eff
        | 0x10f46..=0x10f47
        | 0x10f4b
        | 0x10f4d..=0x10f50
        | 0x10f83
        | 0x10f85
        | 0x1d17b..=0x1d182
        | 0x1d18a..=0x1d18b
        | 0x1e4ee
        | 0x1e8d0..=0x1e8d6 => Some("below"),
        _ => None,
    }
}
pub(super) type Anchor = (&'static str, (usize, bool));
const COMPONENTS: [&str; 24] = [
    "above", "below", "above2", "below2", "above3", "below3", "above4", "below4", "above5",
    "below5", "above6", "below6", "above7", "below7", "above8", "below8", "above9", "below9",
    "above10", "below10", "above11", "below11", "above12", "below12",
];
fn keys(c: char, layout: (usize, bool)) -> &'static [&'static str] {
    if layout.0 > 1 {
        return &COMPONENTS[..layout.0.min(12) * 2];
    }
    match side(c) {
        Some("above") => &["attach", "above"],
        Some(_) => &["attach", "below"],
        None if c.is_alphabetic() => &["above", "below"],
        _ => &[],
    }
}
pub(super) fn valid_key(c: char, k: &str) -> bool {
    keys(c, (1, false)).contains(&k) || (side(c).is_none() && COMPONENTS.contains(&k))
}
fn position(c: char, g: &Glyph, key: &str, layout: (usize, bool)) -> [i16; 2] {
    if let Some(&xy) = g.anchors.get(key) {
        return xy;
    }
    let w = board::advance(g).round_ties_even() as i32;
    let x = if side(c).is_some() {
        g.left + (g.bounds[2] * g.height as f64 / g.bounds[3] / 2.).round_ties_even() as i32
    } else if layout.0 > 1 {
        let n = layout.0 as i64;
        let i = COMPONENTS.iter().position(|&k| k == key).unwrap_or(0) as i64 / 2;
        let slot = if layout.1 { n - 1 - i } else { i };
        (i64::from(w) * (2 * slot + 1) / (2 * n)) as i32
    } else {
        w / 2
    };
    let y = g.baseline
        + match key {
            "attach" if side(c) == Some("above") => 0,
            "attach" => g.height,
            k if k.starts_with("above") => g.height + 30,
            _ => -30,
        };
    [x.clamp(-32768, 32767) as i16, y.clamp(-32768, 32767) as i16]
}
pub(super) fn controls(
    ui: &mut egui::Ui,
    c: char,
    g: &mut Glyph,
    choice: &mut usize,
    enabled: &mut bool,
    layout: (usize, bool),
) -> Option<Anchor> {
    let options = keys(c, layout);
    if options.is_empty() {
        return None;
    }
    if *choice > options.len() {
        *choice = 1;
    }
    let mut editing = *choice != 0;
    ui.horizontal_wrapped(|ui| {
        if ui.checkbox(&mut editing, tr("otproof.anchors")).changed() {
            *choice = usize::from(editing);
        }
        if !editing {
            return;
        }
        if !*enabled {
            ui.checkbox(enabled, tr("otproof.enable"));
            return;
        }
        if layout.0 > 1 {
            let mut number = (*choice - 1) / 2 + 1;
            ui.label(tr("rules.part"));
            if ui
                .add(egui::DragValue::new(&mut number).range(1..=layout.0))
                .changed()
            {
                *choice = (number - 1) * 2 + (*choice - 1) % 2 + 1;
            }
            ui.label(format!("/ {}", layout.0));
        }
        let start = (*choice - 1) / 2 * 2;
        for (i, &key) in options.iter().enumerate().skip(start).take(2) {
            let title = tr(&format!(
                "otproof.{}",
                key.trim_end_matches(|c: char| c.is_ascii_digit())
            ));
            ui.selectable_value(choice, i + 1, title);
        }
        if let Some(&key) = options.get(choice.saturating_sub(1)) {
            let mut xy = position(c, g, key, layout);
            let mut changed = false;
            for (axis, v) in ["X", "Y"].into_iter().zip(&mut xy) {
                ui.label(axis);
                changed |= ui.add(egui::DragValue::new(v)).changed();
            }
            if changed {
                g.anchors.insert(key.into(), xy);
            }
            if ui.button(tr("otproof.reset")).clicked() {
                g.anchors.remove(key);
            }
        }
    });
    if editing && *enabled {
        options
            .get(choice.saturating_sub(1))
            .copied()
            .map(|key| (key, layout))
    } else {
        None
    }
}
pub(super) fn handle(
    ui: &mut egui::Ui,
    r: egui::Rect,
    c: char,
    g: &mut Glyph,
    key: &str,
    x: f64,
    y: f64,
    k: f64,
    layout: (usize, bool),
) {
    let screen =
        |[a, b]: [i16; 2]| r.min + egui::vec2((x + a as f64 * k) as f32, (y - b as f64 * k) as f32);
    let at = screen(position(c, g, key, layout));
    let hit = ui
        .interact(
            egui::Rect::from_center_size(at, egui::Vec2::splat(22.)).intersect(r),
            ui.id().with(("anchor", c, key)),
            egui::Sense::drag(),
        )
        .on_hover_cursor(egui::CursorIcon::Move);
    if hit.dragged() {
        if let Some(pos) = hit.interact_pointer_pos() {
            let d = pos - r.min;
            g.anchors.insert(
                key.into(),
                [
                    ((d.x as f64 - x) / k).round() as i16,
                    ((y - d.y as f64) / k).round() as i16,
                ],
            );
        }
    }
    let painter = ui.painter_at(r);
    for &name in keys(c, layout) {
        let p = screen(position(c, g, name, layout));
        let color = if key == name {
            egui::Color32::from_rgb(196, 53, 20)
        } else {
            egui::Color32::from_rgb(13, 105, 145)
        };
        painter.circle_filled(p, if key == name { 7. } else { 4. }, color);
        if key == name {
            for delta in [egui::vec2(4., 0.), egui::vec2(0., 4.)] {
                painter.line_segment(
                    [p - delta, p + delta],
                    egui::Stroke::new(1.5, egui::Color32::WHITE),
                );
            }
        }
    }
}

type Pending = Arc<Mutex<Option<Result<Arc<Source>, String>>>>;
#[derive(Default, Clone)]
pub(super) struct Preview {
    pub(super) enabled: bool,
    style: u8,
    snapshot: Option<Arc<Project>>,
    deadline: f64,
    pending: Option<Pending>,
    stale: bool,
    result: Option<Result<Arc<Source>, String>>,
    rendered: Option<(String, f32, f32, TextureHandle, String)>,
}
pub(super) fn build(p: &Project) -> Result<Arc<Source>, String> {
    let data = serde_json::to_vec(&serde_json::json!({"project":p,"format":"ttf"}))
        .map_err(|e| e.to_string())?;
    if data.len() > LIMIT + 64 {
        return Err(tr("fs.error"));
    }
    let bytes = files::convert(&data, &serde_json::json!({"studio":true}))?;
    Face::parse(&bytes, 0).map_err(|_| tr("fs.error"))?;
    Ok(Arc::new(Source {
        name: p.family.clone(),
        index: 0,
        bytes: Arc::new(bytes),
    }))
}
fn render(
    ctx: &Context,
    src: &Source,
    text: &str,
    size: f32,
    w: f32,
    style: u8,
) -> Option<(TextureHandle, String)> {
    let proof = compose_with_style(
        src,
        &Sample {
            text: text.to_owned(),
            pt: size as f64 * 72. / 25.4,
            ..Default::default()
        },
        style,
    )?;
    let h = (size * 1.75 + 16.).ceil();
    let mut pix = tiny_skia::Pixmap::new(w as u32, h as u32)?;
    pix.fill(tiny_skia::Color::WHITE);
    let t = Affine::translate((10., size as f64 * 1.3 + 6.)) * Affine::scale_non_uniform(1., -1.);
    if let Some(sk) = tracedraw_render::to_sk_path_in(t, &proof.path) {
        let mut brush = tiny_skia::Paint::default();
        brush.set_color_rgba8(22, 32, 45, 255);
        pix.fill_path(
            &sk,
            &brush,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
    }
    Some((
        ctx.load_texture(
            "compiled-proof",
            egui::ColorImage::from_rgba_premultiplied(
                [pix.width() as usize, pix.height() as usize],
                pix.data(),
            ),
            Default::default(),
        ),
        proof.missing,
    ))
}
impl Preview {
    pub(super) fn set_style(&mut self, n: u8) {
        if self.style != n {
            self.style = n;
            self.rendered = None;
        }
    }
    pub(super) fn styles(&mut self, ui: &mut egui::Ui, p: &Project) {
        let choices: std::collections::BTreeSet<_> =
            p.substitutions.iter().filter_map(|r| r.style()).collect();
        if !choices.contains(&self.style) {
            self.set_style(0);
        }
        if choices.is_empty() {
            return;
        }
        let mut n = self.style;
        egui::ComboBox::from_id_salt("preview-ss")
            .selected_text(if n == 0 {
                tr("rules.normal")
            } else {
                format!("ss{n:02}")
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut n, 0, tr("rules.normal"));
                for i in choices {
                    ui.selectable_value(&mut n, i, format!("ss{i:02}"));
                }
            });
        self.set_style(n);
    }

    #[cfg(test)]
    pub(super) fn example(&mut self, p: &Project) {
        self.enabled = true;
        self.snapshot = Some(Arc::new(p.clone()));
        self.result = Some(Ok(build(p).unwrap()));
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, p: &Project, text: &str, size: f32) -> bool {
        let now = ui.input(|i| i.time);
        if !self.enabled || p.glyphs.is_empty() {
            self.snapshot = None;
            self.result = None;
            self.rendered = None;
            self.stale = true;
            return false;
        }
        if self.snapshot.as_deref() != Some(p) {
            self.stale = true;
            self.snapshot = Some(Arc::new(p.clone()));
            self.deadline = now + 0.25;
            self.result = None;
            self.rendered = None;
        }
        if let Some(pending) = &self.pending {
            let done = pending.lock().ok().and_then(|mut slot| slot.take());
            if let Some(value) = done {
                self.pending = None;
                if !self.stale {
                    self.result = Some(value);
                }
            }
        }
        if let Some(result) = &self.result {
            match result {
                Err(e) => {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        e.chars().take(300).collect::<String>(),
                    );
                    if ui.button(tr("otproof.retry")).clicked() {
                        self.snapshot = None;
                    }
                }
                Ok(src) => {
                    let w = ui.available_width().floor().clamp(100., 1500.);
                    if self.rendered.as_ref().is_none_or(|(old, s, width, _, _)| {
                        old != text || *s != size || *width != w
                    }) {
                        self.rendered = render(ui.ctx(), src, text, size, w, self.style)
                            .map(|(t, m)| (text.into(), size, w, t, m));
                    }
                    if let Some((_, _, _, tex, missing)) = &self.rendered {
                        ui.image((tex.id(), tex.size_vec2()));
                        if !missing.is_empty() {
                            ui.weak(format!("{} {}", tr("lab.missing"), missing));
                        }
                    } else {
                        ui.label(tr("fs.error"));
                    }
                }
            }
            return true;
        }
        ui.vertical_centered(|ui| {
            ui.set_min_height((size * 1.75 + 16.).ceil());
            ui.spinner();
            ui.weak(tr("otproof.busy"));
        });
        if self.pending.is_some() {
            return true;
        }
        if now < self.deadline || ui.input(|i| i.pointer.any_down()) {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
            return true;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.result = Some(Err(tr("fs.deps")));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(project) = self.snapshot.clone() {
            let pending = Pending::default();
            self.pending = Some(pending.clone());
            self.stale = false;
            let ctx = ui.ctx().clone();
            if let Err(err) = std::thread::Builder::new().spawn(move || {
                let result = build(&project);
                if let Ok(mut slot) = pending.lock() {
                    *slot = Some(result);
                }
                ctx.request_repaint();
            }) {
                self.pending = None;
                self.result = Some(Err(err.to_string()));
                ui.ctx().request_repaint();
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typography_preview_stale_result() {
        let ctx = crate::theme::ui_context();
        let mut p = Project::default();
        assign(&mut p, "A", vec![BezPath::from_svg("M0 0H2V3Z").unwrap()]).unwrap();
        let mut preview = Preview {
            enabled: true,
            snapshot: Some(Arc::new(p.clone())),
            pending: Some(Arc::new(Mutex::new(Some(Err("obsolete".into()))))),
            ..Default::default()
        };
        p.auto_layout = true;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            preview.show(ui, &p, "A", 64.);
        });
        out.textures_delta.clear();
        assert!(preview.pending.is_none() && preview.result.is_none());
        assert!(preview.snapshot.as_deref() == Some(&p));
    }
    #[test]
    fn typography_anchor_drag() {
        let ctx = crate::theme::ui_context();
        let mut g = glyph(BezPath::from_svg("M0 0H2V3Z").unwrap()).unwrap();
        g.anchors.insert("above".into(), [200, 700]);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600., 600.));
        let start = egui::pos2(200., 150.);
        let end = egui::pos2(225., 125.);
        let mut pan = egui::Vec2::ZERO;
        let mut frame = |events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let drag = ui.interact(rect, ui.id().with("glyph-pan"), egui::Sense::drag());
                    if drag.dragged() {
                        pan += drag.drag_delta();
                    }
                    handle(ui, rect, 'A', &mut g, "above", 100., 500., 0.5, (1, false));
                },
            );
            out.textures_delta.clear();
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(vec![]);
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(end)]);
        frame(vec![button(end, false)]);
        assert_eq!(pan, egui::Vec2::ZERO);
        assert_eq!(g.anchors["above"], [250, 750]);
    }
    #[test]
    fn typography_component_positions() {
        let mut g = glyph(BezPath::from_svg("M0 0H2V3Z").unwrap()).unwrap();
        let layout = (12, false);
        let reverse = (12, true);
        let c = '\u{e001}';
        assert_eq!(keys(c, layout).len(), 24);
        assert!(position(c, &g, "above", layout)[0] < position(c, &g, "above12", layout)[0]);
        assert_eq!(
            position(c, &g, "above", reverse),
            position(c, &g, "above12", layout)
        );
        g.anchors.insert("below12".into(), [495, -50]);
        assert_eq!(position(c, &g, "below12", layout), [495, -50]);
    }
    #[test]
    fn typography_anchor_project() {
        let mut s = State::default();
        let p = Arc::make_mut(&mut s.project);
        assign(p, "ﻻ", vec![BezPath::from_svg("M0 0H2V3Z").unwrap()]).unwrap();
        let g = p.glyphs.get_mut(&'ﻻ').unwrap();
        assert!(position('ﻻ', g, "above", (2, true))[0] > position('ﻻ', g, "above2", (2, true))[0]);
        g.anchors.insert("above2".into(), [121, 707]);
        let saved = load_studio(&save_studio(&s).unwrap()).unwrap();
        assert_eq!(saved.base.glyphs[&'ﻻ'].anchors["above2"], [121, 707]);
        assert!(!valid_key('A', "above13"));
    }
    #[test]
    #[ignore = "Desktop Python and FontTools"]
    fn typography_compiled_anchor() {
        let mut p = Project::default();
        p.auto_layout = true;
        for c in ['A', '\u{301}'] {
            assign(
                &mut p,
                &c.to_string(),
                vec![BezPath::from_svg("M0 0H2V3Z").unwrap()],
            )
            .unwrap();
        }
        let sample = Sample {
            text: "A\u{301}".into(),
            pt: 72. / 25.4 * 1000.,
            ..Default::default()
        };
        let a = compose(&build(&p).unwrap(), &sample).unwrap();
        p.glyphs
            .get_mut(&'A')
            .unwrap()
            .anchors
            .insert("above".into(), [300, 830]);
        let b = compose(&build(&p).unwrap(), &sample).unwrap();
        assert!((b.path.bounding_box().y1 - a.path.bounding_box().y1 - 100.).abs() < 0.01);
    }
}
