//! Render in font units. Source paths and the board use positive Y downwards.
use super::*;
use kurbo::{PathEl, Point};

fn nodes(el: &mut PathEl) -> Vec<&mut Point> {
    match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
        PathEl::QuadTo(a, b) => vec![a, b],
        PathEl::CurveTo(a, b, c) => vec![a, b, c],
        PathEl::ClosePath => vec![],
    }
}
fn paint(ui: &mut egui::Ui, r: egui::Rect, inks: &[(BezPath, Affine)]) {
    let Some(mut pix) = tiny_skia::Pixmap::new((r.width() * 2.) as u32, (r.height() * 2.) as u32)
    else {
        return;
    };
    pix.fill(tiny_skia::Color::WHITE);
    let mut pen = tiny_skia::Paint::default();
    pen.set_color_rgba8(26, 36, 48, 255);
    for (path, t) in inks {
        if let Some(sk) = tracedraw_render::to_sk_path_in(Affine::scale(2.) * *t, path) {
            pix.fill_path(
                &sk,
                &pen,
                tiny_skia::FillRule::Winding,
                tiny_skia::Transform::identity(),
                None,
            );
        }
    }
    let texture = ui.ctx().load_texture(
        "font-board",
        egui::ColorImage::from_rgba_premultiplied(
            [pix.width() as usize, pix.height() as usize],
            pix.data(),
        ),
        Default::default(),
    );
    ui.painter().image(
        texture.id(),
        r,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
        egui::Color32::WHITE,
    );
}
fn layout(g: &Glyph, x: f64, y: f64, scale: f64) -> Affine {
    let [left, top, _, height] = g.bounds;
    let k = scale * g.height as f64 / height;
    Affine::translate((
        x + g.left as f64 * scale - left * k,
        y - g.baseline as f64 * scale - (top + height) * k,
    )) * Affine::scale(k)
}
fn advance(g: &Glyph) -> f64 {
    (g.left + g.right) as f64 + g.bounds[2] * g.height as f64 / g.bounds[3]
}
pub(super) fn edit(ui: &mut egui::Ui, c: char, g: &mut Glyph, show: bool) {
    let Ok(mut path) = BezPath::from_svg(&g.path) else {
        return;
    };
    let (r, _) = ui.allocate_exact_size(egui::vec2(636., 224.), egui::Sense::hover());
    let scale = (190. / (g.height as f64).max(1000.)).min(550. / (advance(g).abs() + 1.));
    let x = (636. - advance(g) * scale) / 2.;
    let y = 112. + (g.baseline as f64 + g.height as f64 / 2.) * scale;
    let t = layout(g, x, y, scale);
    paint(ui, r, &[(path.clone(), t)]);
    let painter = ui.painter_at(r);
    for v in [-200, 0, 500, 700] {
        let pos = r.top() + (y - v as f64 * scale) as f32;
        let color = if v == 0 {
            egui::Color32::from_rgb(24, 102, 180)
        } else {
            egui::Color32::from_rgb(172, 201, 226)
        };
        painter.line_segment(
            [egui::pos2(r.left(), pos), egui::pos2(r.right(), pos)],
            egui::Stroke::new(1., color),
        );
        painter.text(
            egui::pos2(r.left() + 6., pos - 1.),
            egui::Align2::LEFT_BOTTOM,
            v.to_string(),
            egui::FontId::monospace(10.),
            egui::Color32::DARK_GRAY,
        );
    }
    for a in [x, x + advance(g) * scale] {
        let left = r.left() + a as f32;
        painter.line_segment(
            [egui::pos2(left, r.top()), egui::pos2(left, r.bottom())],
            egui::Stroke::new(1., egui::Color32::LIGHT_GRAY),
        );
    }
    if !show {
        return;
    }
    let mut changed = false;
    for (i, el) in path.elements_mut().iter_mut().enumerate() {
        for (j, point) in nodes(el).into_iter().enumerate() {
            let q = t * *point;
            let at = r.min + egui::vec2(q.x as f32, q.y as f32);
            if !r.contains(at) {
                continue;
            }
            let hit = ui.interact(
                egui::Rect::from_center_size(at, egui::vec2(9., 9.)),
                ui.id().with(("font-node", c, i, j)),
                egui::Sense::drag(),
            );
            painter.circle_filled(
                at,
                if hit.hovered() { 4. } else { 2.5 },
                egui::Color32::from_rgb(0, 134, 235),
            );
            if hit.dragged() {
                let d = hit.drag_delta();
                let k = scale * g.height as f64 / g.bounds[3];
                point.x += d.x as f64 / k;
                point.y += d.y as f64 / k;
                changed = true;
            }
        }
    }
    if changed {
        if let Some(new) = glyph(path) {
            let [a, b, w, h] = g.bounds;
            let [na, nb, nw, nh] = new.bounds;
            let k = g.height as f64 / h;
            let limit = |v: f64| v.round().clamp(-2000., 2000.) as i32;
            g.left = limit(g.left as f64 + (na - a) * k);
            g.right = limit(g.right as f64 + (a + w - na - nw) * k);
            g.baseline = limit(g.baseline as f64 + (b + h - nb - nh) * k);
            g.height = (nh * k).round().clamp(1., 4000.) as i32;
            g.path = new.path;
            g.bounds = new.bounds;
        }
    }
}
fn pair_value(rules: &str, pair: &str) -> i32 {
    rules
        .split_whitespace()
        .filter_map(|v| v.split_once('='))
        .find(|(k, _)| *k == pair)
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0)
}
fn set_pair(p: &mut Project, pair: &str, n: i32) {
    let mut rules: Vec<_> = p
        .kern
        .split_whitespace()
        .filter(|v| v.split_once('=').is_none_or(|(k, _)| k != pair))
        .map(str::to_string)
        .collect();
    rules.push(format!("{pair}={}", n.clamp(-2000, 2000)));
    p.kern = rules.join(" ");
}
pub(super) fn proof(ui: &mut egui::Ui, p: &mut Project, text: &mut String, pair: &mut String) {
    ui.horizontal(|ui| {
        field(ui, "lab.pair", pair);
        ui.weak(tr("lab.drag"));
    });
    if pair.chars().count() == 2 && pair.chars().all(|c| p.glyphs.contains_key(&c)) {
        let (r, resp) = ui.allocate_exact_size(egui::vec2(636., 130.), egui::Sense::drag());
        let mut n = pair_value(&p.kern, pair);
        if resp.dragged() {
            n += (resp.drag_delta().x * 10.).round() as i32;
            set_pair(p, pair, n);
        }
        let mut x = 160.;
        let mut inks = vec![];
        for c in pair.chars() {
            if let Some(g) = p.glyphs.get(&c) {
                if let Ok(path) = BezPath::from_svg(&g.path) {
                    inks.push((path, layout(g, x, 96., 0.1)));
                }
                x += (advance(g) + n as f64) * 0.1;
            }
        }
        paint(ui, r, &inks);
        ui.label(format!("{pair} = {n}"));
    }
    ui.add(
        egui::TextEdit::multiline(text)
            .desired_rows(2)
            .desired_width(630.)
            .char_limit(512),
    );
    let mut x = 8.;
    let mut y = 34.;
    let mut prev = None;
    let mut inks = vec![];
    let mut missing = String::new();
    for c in text.chars().take(512) {
        if c == '\n' {
            x = 8.;
            y += 44.;
            prev = None;
            continue;
        }
        if let Some(g) = p.glyphs.get(&c) {
            if let Some(a) = prev {
                x += 0.032 * pair_value(&p.kern, &format!("{a}{c}")) as f64;
            }
            if x + advance(g) * 0.032 > 628. {
                x = 8.;
                y += 44.;
            }
            if let Ok(path) = BezPath::from_svg(&g.path) {
                inks.push((path, layout(g, x, y, 0.032)));
            }
            x += advance(g) * 0.032;
            prev = Some(c);
        } else {
            if !c.is_whitespace() && !missing.contains(c) {
                missing.push(c);
            }
            x += 10.;
            prev = None;
        }
    }
    egui::ScrollArea::vertical()
        .id_salt("paragraph")
        .max_height(190.)
        .show(ui, |ui| {
            let (r, _) =
                ui.allocate_exact_size(egui::vec2(636., y as f32 + 14.), egui::Sense::hover());
            paint(ui, r, &inks);
        });
    if !missing.is_empty() {
        ui.label(format!("{} {missing}", tr("lab.missing")));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_replaces_only_matching_rule() {
        let mut p = Project {
            kern: "AV=-12 AA=10".into(),
            ..Default::default()
        };
        set_pair(&mut p, "AV", -90);
        assert_eq!(pair_value(&p.kern, "AV"), -90);
        assert_eq!(pair_value(&p.kern, "AA"), 10);
        assert_eq!(p.kern.split_whitespace().count(), 2);
    }
}

pub(super) fn toggle_hint(rules: &mut String, c: char, axis: char, index: usize) {
    let mut keep = Vec::new();
    let mut selected = Vec::new();
    for rule in rules.split_whitespace() {
        if let Some((name, points)) = rule.split_once('=') {
            if name == c.to_string() {
                selected.extend(points.split(',').map(str::to_owned));
                continue;
            }
        }
        keep.push(rule.to_owned());
    }
    let key = format!("{axis}{index}");
    if selected.contains(&key) {
        selected.retain(|v| v != &key);
    } else {
        selected.push(key);
    }
    if !selected.is_empty() {
        keep.push(format!("{c}={}", selected.join(",")));
    }
    *rules = keep.join(" ");
}

pub(super) fn hint_grid(
    ui: &mut egui::Ui,
    c: char,
    g: &Glyph,
    coords: &[[f64; 2]],
    hints: &mut String,
    vertical: bool,
) {
    let Ok(path) = BezPath::from_svg(&g.path) else {
        return;
    };
    let (r, _) = ui.allocate_exact_size(egui::vec2(636., 280.), egui::Sense::hover());
    let scale = (235. / g.height as f64).min(550. / (g.bounds[2] * g.height as f64 / g.bounds[3]));
    let x = (636. - advance(g) * scale) / 2.;
    let y = 140. + (g.baseline as f64 + g.height as f64 / 2.) * scale;
    paint(ui, r, &[(path, layout(g, x, y, scale))]);
    let axis = if vertical { 'y' } else { 'x' };
    let enabled: std::collections::HashSet<_> = hints
        .split_whitespace()
        .filter_map(|v| v.split_once('='))
        .filter(|(k, _)| *k == c.to_string())
        .flat_map(|(_, v)| v.split(','))
        .filter_map(|v| v.strip_prefix(axis)?.parse::<usize>().ok())
        .collect();
    for (i, [a, b]) in coords.iter().enumerate() {
        let at = r.min + egui::vec2((x + a * scale) as f32, (y - b * scale) as f32);
        if !r.contains(at) {
            continue;
        }
        let hit = ui.interact(
            egui::Rect::from_center_size(at, egui::vec2(9., 9.)),
            ui.id().with(("point", c, i)),
            egui::Sense::click(),
        );
        let active = enabled.contains(&i);
        if active || hit.hovered() {
            let (start, end) = if vertical {
                (egui::pos2(r.left(), at.y), egui::pos2(r.right(), at.y))
            } else {
                (egui::pos2(at.x, r.top()), egui::pos2(at.x, r.bottom()))
            };
            ui.painter().line_segment(
                [start, end],
                egui::Stroke::new(1., egui::Color32::from_rgb(255, 139, 27)),
            );
        }
        ui.painter().circle_filled(
            at,
            if active { 4. } else { 2.8 },
            if active {
                egui::Color32::from_rgb(255, 139, 27)
            } else {
                egui::Color32::from_rgb(36, 136, 210)
            },
        );
        if hit.on_hover_text(format!("#{i}   X {a}   Y {b}")).clicked() {
            toggle_hint(hints, c, axis, i);
        }
    }
}

#[test]
fn graphical_hints_preserve_other_points() {
    let mut rules = "B=y0 A=x3".to_string();
    toggle_hint(&mut rules, 'A', 'y', 5);
    assert_eq!(rules, "B=y0 A=x3,y5");
    toggle_hint(&mut rules, 'A', 'x', 3);
    assert_eq!(rules, "B=y0 A=y5");
}
