//! Path effects in the app: one small dialog per effect, its preview
//! drawn over the page (`dialog_preview`), applied in one undo step or
//! kept editable on the objects ([`Effect::LivePath`]). What each effect
//! makes is worked out by [`tracedraw_core::path_fx`]. See
//! docs/behavior/path-effects.md.

use crate::app::App;
use crate::i18n::{tr, trf};
use tracedraw_core::geometry::{Affine, BezPath, Rect, Shape as _};
use tracedraw_core::live::Effect;
pub use tracedraw_core::path_fx::*;
use tracedraw_core::{Command, Fill, Shape, ShapeId, ShapeKind, Stroke};

/// How the selected objects trade places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trade {
    /// Each to the next selected one's place.
    Selected,
    /// Each to the place of the one in front of it.
    Stacked,
    /// Each to the next place clockwise about their middle.
    Clockwise,
}

impl Trade {
    pub const ALL: [Trade; 3] = [Trade::Selected, Trade::Stacked, Trade::Clockwise];
    pub fn key(self) -> &'static str {
        match self {
            Trade::Selected => "menu.object.trade_selected",
            Trade::Stacked => "menu.object.trade_stacked",
            Trade::Clockwise => "menu.object.trade_clockwise",
        }
    }
}

/// An outline to work on: its object, the transformation of its curve to
/// the page and its look.
struct Leaf {
    id: ShapeId,
    to_page: Affine,
    source: Source,
    stroke: Option<Stroke>,
}

fn leaves(s: &Shape, to_page: Affine, out: &mut Vec<Leaf>) {
    let t = to_page * s.transform;
    match &s.kind {
        ShapeKind::Group { children } => children.iter().for_each(|c| leaves(c, t, out)),
        ShapeKind::Rect { .. }
        | ShapeKind::Ellipse { .. }
        | ShapeKind::Polygon { .. }
        | ShapeKind::Path { .. }
        | ShapeKind::Text { .. }
            if !s.locked && t.determinant().abs() > 1e-12 =>
        {
            let path = t * s.local_path();
            if path.elements().is_empty() || !path.is_finite() {
                return;
            }
            let dash = s
                .stroke
                .as_ref()
                .map(|k| k.dash.iter().map(|d| d * k.width).collect())
                .unwrap_or_default();
            out.push(Leaf {
                id: s.id,
                to_page: t,
                source: Source { path, dash },
                stroke: s.stroke.clone(),
            });
        }
        _ => {}
    }
}

impl App {
    fn path_fx_leaves(&self) -> Vec<Leaf> {
        let mut out = Vec::new();
        for s in self.selected_rc().iter() {
            leaves(s, Affine::IDENTITY, &mut out);
        }
        out
    }

    fn path_fx_unit(&self) -> UnitName {
        UnitName {
            name: self.units.short().to_string(),
            mm: self.units.to_mm(1.0),
        }
    }

    /// Open the effect's dialog with the settings used last; an effect
    /// without settings runs at once.
    pub fn open_path_fx(&mut self, op: Op) {
        let fx = self
            .last_path_fx
            .iter()
            .find(|f| f.op == op)
            .cloned()
            .unwrap_or_else(|| PathFx::new(op));
        if op.params().is_empty() {
            self.apply_path_fx(&fx);
        } else {
            self.dialog = crate::ui::dialogs::Dialog::PathFx(fx);
        }
    }

    /// What the page shows while the dialog is open.
    pub(crate) fn path_fx_preview(&self, fx: &PathFx) -> Vec<BezPath> {
        if fx.op == Op::SingleLine {
            return self
                .selected_rc()
                .iter()
                .filter_map(|s| {
                    let made = crate::single_line::outline(s, fx.v(0) as usize, fx.v(1) / 100.0)?;
                    Some(s.transform * made)
                })
                .collect();
        }
        if Op::ARRANGE.contains(&fx.op) {
            let boxes = self.selected_bounds();
            return moves(fx, &boxes)
                .into_iter()
                .zip(boxes.iter())
                .map(|(t, b)| t * b.to_path(1e-3))
                .collect();
        }
        let src: Vec<Source> = self.path_fx_leaves().into_iter().map(|l| l.source).collect();
        let made = compute(fx, &src, &self.path_fx_unit());
        let mut out = made.changed;
        out.extend(made.added.into_iter().map(|a| a.0));
        out
    }

    /// Run the effect on the selection, one undo step. False when there
    /// was nothing to do (the status line says so).
    pub fn apply_path_fx(&mut self, fx: &PathFx) -> bool {
        self.last_path_fx.retain(|f| f.op != fx.op);
        self.last_path_fx.push(fx.clone());
        let done = match fx.op {
            op if self.path_fx_live && op.can_live() => self.add_live_path_fx(fx),
            Op::Restack => self.restack(fx.v(0) as usize),
            Op::NoOverlap | Op::OnCircle | Op::Scatter => {
                let to = moves(fx, &self.selected_bounds());
                self.move_each(&to, fx.op.undo_name())
            }
            Op::SingleLine => self.text_to_single_line(fx),
            _ => self.apply_outline_fx(fx),
        };
        if !done {
            self.status = trf("path_fx.nothing", &[("name", &tr(fx.op.key()))]);
        }
        done
    }

    /// The effect put on each selected object, where its values can be
    /// changed later in the Effects panel.
    fn add_live_path_fx(&mut self, fx: &PathFx) -> bool {
        let fits = |s: &&Shape| {
            let mut out = Vec::new();
            leaves(s, Affine::IDENTITY, &mut out);
            !out.is_empty()
                && (fx.op != Op::Dashes || out.iter().any(|l| !l.source.dash.is_empty()))
        };
        let cmds: Vec<Command> = self
            .selected_shapes()
            .iter()
            .filter(|s| !s.locked)
            .filter(fits)
            .map(|s| {
                let mut stack = s.effect_stack();
                stack.push((Effect::LivePath(fx.clone()), true));
                let (effects, parked) = Shape::split_stack(stack);
                Command::SetEffectStack {
                    shape: s.id,
                    effects,
                    parked,
                }
            })
            .collect();
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(fx.op.undo_name(), &cmds) {
            self.status = e.to_string();
        }
        true
    }

    /// New values for the live path effect at `at` of the object's stack.
    pub(crate) fn set_live_path_fx(&mut self, shape: &Shape, at: usize, fx: PathFx) {
        let mut stack = shape.effect_stack();
        match stack.get_mut(at) {
            Some((e @ Effect::LivePath(_), _)) => *e = Effect::LivePath(fx),
            _ => return,
        }
        let (effects, parked) = Shape::split_stack(stack);
        self.run(Command::SetEffectStack {
            shape: shape.id,
            effects,
            parked,
        });
    }

    fn apply_outline_fx(&mut self, fx: &PathFx) -> bool {
        let leaves = self.path_fx_leaves();
        let src: Vec<Source> = leaves.iter().map(|l| l.source.clone()).collect();
        if src.is_empty() || (fx.op == Op::Dashes && src.iter().all(|s| s.dash.is_empty())) {
            return false;
        }
        let made = compute(fx, &src, &self.path_fx_unit());
        let mut cmds = Vec::new();
        for (l, path) in leaves.iter().zip(made.changed) {
            let dashed = fx.op == Op::Dashes;
            if path.elements().is_empty() || (dashed && l.source.dash.is_empty()) {
                continue;
            }
            let closed = runs(&path).iter().all(|r| r.1);
            cmds.push(Command::SetShapeKind {
                shape: l.id,
                kind: ShapeKind::Path {
                    path: l.to_page.inverse() * path,
                    closed,
                },
            });
            if let (true, Some(stroke)) = (dashed, &l.stroke) {
                cmds.push(Command::SetStroke {
                    shapes: vec![l.id],
                    stroke: Some(Stroke {
                        dash: Vec::new(),
                        ..stroke.clone()
                    }),
                });
            }
        }
        let added = self.path_fx_group(fx, made.added, made.labels);
        let new = added.as_ref().map(|g| g.id);
        if let (Some(shape), Some(layer)) = (added, self.active_layer()) {
            cmds.push(Command::AddShape { layer, shape });
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(fx.op.undo_name(), &cmds) {
            self.status = e.to_string();
            return true;
        }
        if let Some(id) = new {
            self.select(vec![id]);
        }
        true
    }

    /// New curves and labels as one object (a group when several).
    fn path_fx_group(
        &mut self,
        fx: &PathFx,
        added: Vec<(BezPath, bool)>,
        labels: Vec<Label>,
    ) -> Option<Shape> {
        use tracedraw_core::{Color, TextAlign, TextSpan};
        let line = self
            .default_stroke()
            .unwrap_or_else(|| Stroke::hairline(Color::BLACK));
        let solid = matches!(fx.op, Op::Numbers | Op::Handles);
        let mut kids = Vec::new();
        for (path, closed) in added {
            let mut s = Shape::new(self.engine.new_shape_id(), ShapeKind::Path { path, closed });
            let dots = solid && closed;
            s.fill = if dots { Fill::Solid(line.color) } else { Fill::None };
            s.stroke = (!dots).then(|| line.clone());
            match fx.op {
                // The outline drawn as a filled form.
                Op::CornerJoins => {
                    s.fill = Fill::Solid(line.color);
                    s.stroke = None;
                }
                Op::FillBetween => s.fill = Fill::Solid(Color::Gray { v: 0.8 }),
                _ => {}
            }
            kids.push(s);
        }
        let font = self.settings_font();
        for l in labels {
            let mut s = Shape::new(
                self.engine.new_shape_id(),
                ShapeKind::Text {
                    spans: vec![TextSpan::new(&l.text, font.clone(), l.size_pt)],
                    origin: l.at,
                    frame: None,
                    align: TextAlign::Center,
                    para: Default::default(),
                    on_path: None,
                },
            );
            s.fill = Fill::Solid(line.color);
            s.stroke = None;
            kids.push(s);
        }
        if kids.len() < 2 {
            return kids.pop();
        }
        let mut g = Shape::new(self.engine.new_shape_id(), ShapeKind::Group { children: kids });
        g.fill = Fill::None;
        g.stroke = None;
        g.name = Some(tr(fx.op.key()).trim_end_matches('.').to_string());
        Some(g)
    }

    /// The font new texts take.
    fn settings_font(&self) -> String {
        self.text_font.clone()
    }

    /// Each selected object moved by its own transformation, one step.
    fn move_each(&mut self, to: &[Affine], label: &'static str) -> bool {
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        if ids.len() < 2 || to.len() != ids.len() {
            return false;
        }
        let same = |t: &Affine| {
            t.as_coeffs()
                .iter()
                .zip(Affine::IDENTITY.as_coeffs())
                .all(|(a, b)| (a - b).abs() < 1e-9)
        };
        let cmds: Vec<Command> = ids
            .iter()
            .zip(to)
            .filter(|(_, t)| !same(t))
            .map(|(id, t)| Command::TransformShapes {
                shapes: vec![*id],
                transform: *t,
            })
            .collect();
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(label, &cmds) {
            self.status = e.to_string();
        }
        self.select(ids);
        true
    }

    /// The selected objects trade places.
    pub fn trade_places(&mut self, how: Trade) -> bool {
        let boxes = self.selected_bounds();
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        let Some(all) = boxes.iter().copied().reduce(|a, b| a.union(b)) else {
            return false;
        };
        if ids.len() < 2 || boxes.len() != ids.len() {
            return false;
        }
        let mut order: Vec<usize> = (0..ids.len()).collect();
        match how {
            Trade::Selected => {
                let at = |i: &usize| self.selection.iter().position(|s| *s == ids[*i]);
                order.sort_by_key(at);
            }
            Trade::Stacked => {
                let z = self.stacking(&ids);
                order.sort_by_key(|i| z[*i]);
            }
            Trade::Clockwise => order.sort_by(|i, j| {
                let a = |k: usize| (boxes[k].center() - all.center()).atan2();
                a(*j).total_cmp(&a(*i))
            }),
        }
        let mut to = vec![Affine::IDENTITY; ids.len()];
        for (k, &i) in order.iter().enumerate() {
            let j = order[(k + 1) % order.len()];
            to[i] = Affine::translate(boxes[j].center() - boxes[i].center());
        }
        self.move_each(&to, "Trade Places")
    }

    /// Crowded objects moved off each other a little; again for more.
    pub fn spread_out(&mut self) -> bool {
        let to: Vec<Affine> = spread(&self.selected_bounds())
            .into_iter()
            .map(Affine::translate)
            .collect();
        self.move_each(&to, "Spread Out")
    }

    /// Each object's place in the stack, the back first.
    fn stacking(&self, ids: &[ShapeId]) -> Vec<(usize, usize)> {
        let layers: Vec<_> = self
            .doc()
            .pages
            .iter()
            .flat_map(|p| p.layers.iter().map(|l| l.id))
            .collect();
        ids.iter()
            .map(|id| match self.doc().locate(*id) {
                Ok((l, i)) => (layers.iter().position(|x| *x == l).unwrap_or(usize::MAX), i),
                Err(_) => (usize::MAX, usize::MAX),
            })
            .collect()
    }

    /// The selected objects stacked by where they lie or their size.
    fn restack(&mut self, which: usize) -> bool {
        let boxes = self.selected_bounds();
        let ids: Vec<ShapeId> = self.selected_rc().iter().map(|s| s.id).collect();
        let Some(all) = boxes.iter().copied().reduce(|a, b| a.union(b)) else {
            return false;
        };
        if ids.len() < 2 || boxes.len() != ids.len() {
            return false;
        }
        let rank = |b: &Rect| {
            let c = b.center();
            match which {
                0 => c.x,
                1 => -c.x,
                2 => c.y,
                3 => -c.y,
                4 => -(c - all.center()).hypot(),
                5 => (c - all.center()).hypot(),
                _ => -b.area(),
            }
        };
        let mut order: Vec<usize> = (0..ids.len()).collect();
        order.sort_by(|i, j| rank(&boxes[*i]).total_cmp(&rank(&boxes[*j])));
        // Each right in front of the one before it.
        let cmds: Vec<Command> = order
            .windows(2)
            .map(|w| Command::OrderRelative {
                shapes: vec![ids[w[1]]],
                reference: ids[w[0]],
                in_front: true,
            })
            .collect();
        if let Err(e) = self.engine.run_batch("Restack", &cmds) {
            self.status = e.to_string();
        }
        true
    }

    /// The selected texts written with a single-line font.
    fn text_to_single_line(&mut self, fx: &PathFx) -> bool {
        use tracedraw_core::Color;
        let mut cmds = Vec::new();
        let mut made = Vec::new();
        let keep = fx.on(2);
        for s in self.selected_shapes() {
            let Some(path) = crate::single_line::outline(&s, fx.v(0) as usize, fx.v(1) / 100.0)
            else {
                continue;
            };
            let color = match &s.fill {
                Fill::Solid(c) => *c,
                _ => s.stroke.as_ref().map_or(Color::BLACK, |k| k.color),
            };
            let stroke = Some(Stroke {
                color,
                ..self
                    .default_stroke()
                    .unwrap_or_else(|| Stroke::hairline(Color::BLACK))
            });
            let kind = ShapeKind::Path { path, closed: false };
            if keep {
                let Ok((layer, _)) = self.doc().locate(s.id) else {
                    continue;
                };
                let mut n = Shape::new(self.engine.new_shape_id(), kind);
                n.transform = s.transform;
                n.fill = Fill::None;
                n.stroke = stroke;
                made.push(n.id);
                cmds.push(Command::AddShape { layer, shape: n });
            } else {
                cmds.push(Command::SetShapeKind { shape: s.id, kind });
                cmds.push(Command::SetFill {
                    shapes: vec![s.id],
                    fill: Fill::None,
                });
                cmds.push(Command::SetStroke {
                    shapes: vec![s.id],
                    stroke,
                });
            }
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(fx.op.undo_name(), &cmds) {
            self.status = e.to_string();
        } else if keep {
            self.select(made);
        }
        true
    }
}

// ----- quick colours ------------------------------------------------------

/// Colour changes that run at once, each a command of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickColor {
    Random,
    Negative,
    Gray,
    BlackWhite,
    Lighter,
    Darker,
    Livelier,
    Duller,
    HueUp,
    HueDown,
    RotateChannels,
    NoRed,
    NoGreen,
    NoBlue,
}

impl QuickColor {
    pub const ALL: [QuickColor; 14] = [
        QuickColor::Random,
        QuickColor::Negative,
        QuickColor::Gray,
        QuickColor::BlackWhite,
        QuickColor::Lighter,
        QuickColor::Darker,
        QuickColor::Livelier,
        QuickColor::Duller,
        QuickColor::HueUp,
        QuickColor::HueDown,
        QuickColor::RotateChannels,
        QuickColor::NoRed,
        QuickColor::NoGreen,
        QuickColor::NoBlue,
    ];
    pub fn key(self) -> &'static str {
        match self {
            QuickColor::Random => "menu.effects.color_random",
            QuickColor::Negative => "menu.effects.color_negative",
            QuickColor::Gray => "menu.effects.color_gray",
            QuickColor::BlackWhite => "menu.effects.color_black_white",
            QuickColor::Lighter => "menu.effects.color_lighter",
            QuickColor::Darker => "menu.effects.color_darker",
            QuickColor::Livelier => "menu.effects.color_livelier",
            QuickColor::Duller => "menu.effects.color_duller",
            QuickColor::HueUp => "menu.effects.color_hue_up",
            QuickColor::HueDown => "menu.effects.color_hue_down",
            QuickColor::RotateChannels => "menu.effects.color_rotate_rgb",
            QuickColor::NoRed => "menu.effects.color_no_red",
            QuickColor::NoGreen => "menu.effects.color_no_green",
            QuickColor::NoBlue => "menu.effects.color_no_blue",
        }
    }

    /// The colour changed, sRGB 0 to 1.
    pub fn apply(self, [r, g, b]: [f64; 3], rng: &mut Rng) -> [f64; 3] {
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let hsl = |dh: f64, ds: f64, dl: f64| {
            let [h, s, l] = to_hsl([r, g, b]);
            // Greys stay grey: they have no hue to strengthen.
            let ds = if s < 1e-6 { 0.0 } else { ds };
            from_hsl([
                (h + dh).rem_euclid(1.0),
                (s + ds).clamp(0.0, 1.0),
                (l + dl).clamp(0.0, 1.0),
            ])
        };
        match self {
            QuickColor::Random => from_hsl([
                rng.unit(),
                0.45 + 0.5 * rng.unit(),
                0.35 + 0.35 * rng.unit(),
            ]),
            QuickColor::Negative => [1.0 - r, 1.0 - g, 1.0 - b],
            QuickColor::Gray => [luma; 3],
            QuickColor::BlackWhite => [if luma >= 0.5 { 1.0 } else { 0.0 }; 3],
            QuickColor::Lighter => hsl(0.0, 0.0, 0.05),
            QuickColor::Darker => hsl(0.0, 0.0, -0.05),
            QuickColor::Livelier => hsl(0.0, 0.05, 0.0),
            QuickColor::Duller => hsl(0.0, -0.05, 0.0),
            QuickColor::HueUp => hsl(0.05, 0.0, 0.0),
            QuickColor::HueDown => hsl(-0.05, 0.0, 0.0),
            QuickColor::RotateChannels => [b, r, g],
            QuickColor::NoRed => [0.0, g, b],
            QuickColor::NoGreen => [r, 0.0, b],
            QuickColor::NoBlue => [r, g, 0.0],
        }
    }
}

pub(crate) fn to_hsl([r, g, b]: [f64; 3]) -> [f64; 3] {
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d < 1e-9 {
        return [0.0, 0.0, l];
    }
    let h = if hi == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if hi == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-9), l]
}

pub(crate) fn from_hsl([h, s, l]: [f64; 3]) -> [f64; 3] {
    let a = s * l.min(1.0 - l);
    let f = |n: f64| {
        let k = (n + h * 12.0).rem_euclid(12.0);
        (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

impl App {
    /// Every colour of the selection changed at once, each kept in the
    /// colour model it had; spot inks and registration stay.
    pub fn quick_color(&mut self, how: QuickColor, seed: u32) -> bool {
        use tracedraw_core::Color;
        let shapes: Vec<ShapeId> = self.selection.iter().copied().collect();
        let mut rng = Rng::new(seed, 0x5143);
        let pairs: Vec<(Color, Color)> = crate::ui::recolor::colors_of(self.doc(), &shapes)
            .into_iter()
            .filter(|c| !matches!(c, Color::Spot { .. } | Color::Registration))
            .filter_map(|c| {
                let rgb = c.to_rgb_f32().map(f64::from);
                let [r, g, b] = how.apply(rgb, &mut rng).map(|v| v as f32);
                let new = Color::Rgb { r, g, b };
                let new = match c {
                    Color::Rgb { .. } => new,
                    Color::Gray { .. } if (r - g).abs() + (g - b).abs() < 1e-4 => Color::Gray { v: r },
                    Color::Gray { .. } => new,
                    _ => new.convert_to(c.model_name()),
                };
                (new != c).then_some((c, new))
            })
            .collect();
        if pairs.is_empty() {
            self.status = trf("path_fx.nothing", &[("name", &tr(how.key()))]);
            return false;
        }
        let cmd = Command::ReplaceColors {
            pairs,
            shapes,
            parts: Default::default(),
        };
        if let Err(e) = self.engine.run_batch("Quick Color", &[cmd]) {
            self.status = e.to_string();
            return false;
        }
        true
    }

    /// The characters of the selected texts changed one for one by `f`,
    /// each keeping its look. One undo step.
    pub fn map_text(&mut self, label: &'static str, f: &mut dyn FnMut(char) -> String) -> bool {
        let mut cmds = Vec::new();
        for s in self.text_shapes() {
            let mut kind = s.kind.clone();
            let ShapeKind::Text { spans, .. } = &mut kind else {
                continue;
            };
            for sp in spans.iter_mut() {
                sp.text = sp.text.chars().map(&mut *f).collect();
            }
            if kind != s.kind {
                cmds.push(Command::SetShapeKind { shape: s.id, kind });
            }
        }
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch(label, &cmds) {
            self.status = e.to_string();
        }
        true
    }

    /// Text > Convert to Braille (uncontracted, six dots).
    pub fn text_to_braille(&mut self) {
        let mut figures = false;
        self.map_text("Convert to Braille", &mut |c| braille(c, &mut figures));
    }

    /// Text > Change Case at random.
    pub fn random_case(&mut self, seed: u32) {
        let mut rng = Rng::new(seed, 0x4341);
        self.map_text("Random Case", &mut |c| {
            if rng.unit() < 0.5 {
                c.to_uppercase().collect()
            } else {
                c.to_lowercase().collect()
            }
        });
    }
}

/// A seed that differs each time a command runs.
pub fn fresh_seed() -> u32 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() >> 10) as u32)
        .unwrap_or(1)
}

/// A braille cell from its raised dots, 1 to 6.
fn cell(dots: &str) -> char {
    let bits = dots
        .bytes()
        .filter(|b| (b'1'..=b'6').contains(b))
        .fold(0u32, |a, b| a | 1 << (b - b'1'));
    char::from_u32(0x2800 + bits).unwrap_or(' ')
}

/// A character in the Portuguese and international braille table;
/// `figures`: the last cell was a figure, so no number sign is needed.
pub fn braille(c: char, figures: &mut bool) -> String {
    const LETTERS: [&str; 26] = [
        "1", "12", "14", "145", "15", "124", "1245", "125", "24", "245", "13", "123", "134", "1345",
        "135", "1234", "12345", "1235", "234", "2345", "136", "1236", "2456", "1346", "13456", "1356",
    ];
    if let Some(d) = c.to_digit(10) {
        let k = cell(LETTERS[(d as usize + 9) % 10]);
        let sign = if *figures { String::new() } else { cell("3456").to_string() };
        *figures = true;
        return format!("{sign}{k}");
    }
    let was = std::mem::take(figures);
    let low = c.to_lowercase().next().unwrap_or(c);
    let dots = match low {
        'a'..='z' => LETTERS[(low as u8 - b'a') as usize],
        'á' => "12356",
        'à' => "1246",
        'â' => "16",
        'ã' => "345",
        'é' => "123456",
        'ê' => "126",
        'í' => "34",
        'ó' => "346",
        'ô' => "1456",
        'õ' => "246",
        'ú' => "23456",
        'ü' => "1256",
        'ç' => "12346",
        ',' => {
            *figures = was;
            "2"
        }
        '.' => "3",
        ';' => "23",
        ':' => "25",
        '?' => "26",
        '!' => "235",
        '-' => "36",
        '\'' => "3",
        '"' | '\u{201c}' | '\u{201d}' => "236",
        '(' => "126",
        ')' => "345",
        ' ' => return cell("").to_string(),
        _ => return c.to_string(),
    };
    if c.is_uppercase() {
        format!("{}{}", cell("46"), cell(dots))
    } else {
        cell(dots).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::{Circle, ParamCurve as _, PathSeg, Point, Vec2};
    use tracedraw_core::Color;

    fn unit() -> UnitName {
        UnitName {
            name: "mm".into(),
            mm: 1.0,
        }
    }
    fn src(path: BezPath) -> Source {
        Source {
            path,
            dash: Vec::new(),
        }
    }
    fn square() -> BezPath {
        Rect::new(0.0, 0.0, 40.0, 40.0).to_path(1e-3)
    }
    fn round() -> BezPath {
        Circle::new((20.0, 20.0), 20.0).to_path(1e-3)
    }
    fn fx(op: Op, v: &[f64]) -> PathFx {
        let mut f = PathFx::new(op);
        for (a, b) in f.values.iter_mut().zip(v) {
            *a = *b;
        }
        f
    }
    fn count(p: &BezPath) -> usize {
        runs(p).iter().map(|r| r.0.len()).sum()
    }
    fn rect(app: &mut App, r: Rect) -> ShapeId {
        app.new_shape(ShapeKind::Rect {
            rect: r,
            radius: 0.0,
            corners: None,
        })
        .expect("rect")
    }

    /// Kept editable: the curve stays, the values change later, and
    /// undo goes step by step.
    #[test]
    fn a_live_effect_keeps_the_curve_and_takes_new_values() {
        let mut app = App::headless();
        let id = rect(&mut app, Rect::new(0.0, 0.0, 40.0, 40.0));
        app.select(vec![id]);
        app.path_fx_live = true;
        assert!(app.apply_path_fx(&fx(Op::AddNodes, &[10.0])));
        assert!(app.apply_path_fx(&fx(Op::Jitter, &[1.0, 1.0, 0.0, 3.0])));
        let s = app.selected_shapes().remove(0);
        assert!(matches!(s.kind, ShapeKind::Rect { .. }));
        assert_eq!(s.effects.len(), 2);
        let count_drawn = |s: &Shape| count(&tracedraw_core::live::evaluate(s).main.local_path());
        assert_eq!(count_drawn(&s), 16);
        app.set_live_path_fx(&s, 0, fx(Op::AddNodes, &[5.0]));
        assert_eq!(count_drawn(&app.selected_shapes()[0]), 32);
        app.undo();
        app.undo();
        assert_eq!(app.selected_shapes()[0].effects.len(), 1);
        // Texts are no part of an outline: numbers are always new objects.
        assert!(app.apply_path_fx(&PathFx::new(Op::Numbers)));
        assert!(app.selected_shapes()[0].effects.is_empty());
    }

    /// Every effect, at its defaults and with nonsense, on ordinary and
    /// empty outlines: no panic, no number that is not one.
    #[test]
    fn every_effect_takes_any_value() {
        let mut open = BezPath::new();
        open.move_to((0.0, 0.0));
        open.curve_to((10.0, 30.0), (30.0, -10.0), (50.0, 20.0));
        let sets = [vec![], vec![src(BezPath::new())], vec![src(square()), src(round()), src(open)]];
        for op in Op::PATHS.into_iter().chain(Op::ARRANGE) {
            let n = op.params().len();
            for v in [op.defaults(), vec![f64::NAN; n], vec![1e30; n], vec![-1e30; n]] {
                let f = PathFx { op, values: v };
                for s in &sets {
                    let m = compute(&f, s, &unit());
                    let all = m.changed.iter().chain(m.added.iter().map(|a| &a.0));
                    assert!(all.clone().all(|p| p.is_finite()), "{op:?}");
                    let boxes: Vec<Rect> = s.iter().map(|s| s.path.bounding_box()).collect();
                    assert_eq!(moves(&f, &boxes).len(), boxes.len());
                }
            }
        }
    }

    #[test]
    fn fractal_doubles_the_segments_and_stays_closed() {
        let m = compute(&fx(Op::Fractalize, &[3.0, 30.0, 5.0]), &[src(square())], &unit());
        assert_eq!(count(&m.changed[0]), 4 * 8);
        assert!(runs(&m.changed[0])[0].1);
        let again = compute(&fx(Op::Fractalize, &[3.0, 30.0, 5.0]), &[src(square())], &unit());
        assert_eq!(m.changed[0], again.changed[0], "same seed, same result");
    }

    #[test]
    fn straight_flat_and_split() {
        let f = |op, v: &[f64], p| compute(&fx(op, v), &[src(p)], &unit()).changed.remove(0);
        let s = f(Op::Straighten, &[100.0], round());
        assert!(s.segments().all(|s| matches!(s, PathSeg::Line(_))));
        assert_eq!(count(&s), count(&round()));
        let flat = f(Op::Flatten, &[0.1], round());
        assert!(flat.segments().all(|s| matches!(s, PathSeg::Line(_))));
        assert!((flat.area().abs() - round().area().abs()).abs() < 20.0);
        // 40 mm sides in pieces of at most 15: three each; same outline.
        let more = f(Op::AddNodes, &[15.0], square());
        assert_eq!(count(&more), 12);
        assert!((more.area().abs() - 1600.0).abs() < 1e-6);
    }

    #[test]
    fn dashes_become_curves_and_the_outline_solid() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 40.0, 40.0));
        app.select(vec![a]);
        assert!(!app.apply_path_fx(&PathFx::new(Op::Dashes)), "no dashes");
        let mut stroke = Stroke::new(Color::BLACK, 1.0);
        stroke.dash = vec![5.0, 5.0];
        app.run(Command::SetStroke {
            shapes: vec![a],
            stroke: Some(stroke),
        });
        assert!(app.apply_path_fx(&PathFx::new(Op::Dashes)));
        let s = app.doc().find_shape(a).expect("shape").clone();
        assert!(s.stroke.expect("outline").dash.is_empty());
        let len = s.kind.clone();
        let ShapeKind::Path { path, .. } = len else { panic!("path") };
        assert!((path.perimeter(1e-3) - 80.0).abs() < 1e-3);
        app.undo();
        assert!(matches!(app.doc().find_shape(a).expect("a").kind, ShapeKind::Rect { .. }));
    }

    #[test]
    fn circles_and_ellipses_go_through_the_nodes() {
        let c = circle_through((5.0, 0.0).into(), (0.0, 5.0).into(), (-5.0, 0.0).into()).expect("circle");
        assert!(c.center.distance(Point::ZERO) < 1e-9 && (c.radius - 5.0).abs() < 1e-9);
        assert!(circle_through((0.0, 0.0).into(), (1.0, 0.0).into(), (2.0, 0.0).into()).is_none());
        let want = kurbo::Ellipse::new((30.0, 10.0), (20.0, 8.0), 0.5);
        let at = |k: f64| {
            Affine::translate((30.0, 10.0)) * Affine::rotate(0.5) * Point::new(20.0 * k.cos(), 8.0 * k.sin())
        };
        let e = ellipse_through(&[at(0.1), at(1.0), at(2.5), at(3.9), at(5.0)]).expect("ellipse");
        assert!(e.center().distance(want.center()) < 1e-6);
        assert!((e.radii() - want.radii()).hypot() < 1e-6, "{:?}", e.radii());
        let (a, b) = (e.bounding_box(), want.bounding_box());
        assert!((a.x1 - b.x1).abs() < 1e-6 && (a.y1 - b.y1).abs() < 1e-6, "{a:?} {b:?}");
    }

    #[test]
    fn measures_and_ruler_marks() {
        let m = compute(&PathFx::new(Op::Measure), &[src(square())], &unit());
        let t: Vec<&str> = m.labels.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(t, ["160.00 mm", "1600.00 mm\u{b2}"]);
        let mut l = BezPath::new();
        l.move_to((0.0, 0.0));
        l.line_to((50.0, 0.0));
        let r = compute(&PathFx::new(Op::Ruler), &[src(l)], &unit());
        assert_eq!(count(&r.added[0].0), 51);
        let t: Vec<&str> = r.labels.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(t, ["0", "10", "20", "30", "40", "50"]);
        let n = compute(&PathFx::new(Op::Numbers), &[src(square())], &unit());
        assert_eq!(n.labels.len(), 4);
    }

    #[test]
    fn two_curves_joined_by_rungs_and_faces() {
        let line = |y: f64, back: bool| {
            let mut p = BezPath::new();
            let (a, b) = if back { (40.0, 0.0) } else { (0.0, 40.0) };
            p.move_to((a, y));
            p.line_to((20.0, y));
            p.line_to((b, y));
            src(p)
        };
        let m = compute(&fx(Op::Ladder, &[5.0]), &[line(0.0, false), line(10.0, true)], &unit());
        // Upright rungs although the curves run opposite ways.
        assert!(m.added[0].0.segments().all(|s| (s.start().x - s.end().x).abs() < 1e-6));
        let e = compute(&fx(Op::Extrude, &[1.0]), &[line(0.0, false), line(10.0, false)], &unit());
        assert_eq!(e.added.len(), 2);
        assert!((e.added[0].0.area().abs() - 200.0).abs() < 1e-6);
    }

    #[test]
    fn overlapping_boxes_part_with_the_gap() {
        let b: Vec<Rect> = (0..12)
            .map(|i| Rect::new(f64::from(i) * 3.0, f64::from(i % 4) * 2.0, f64::from(i) * 3.0 + 10.0, 8.0 + f64::from(i % 4) * 2.0))
            .collect();
        let m = push_apart(&b, Vec2::new(1.0, 2.0));
        let to: Vec<Rect> = b.iter().zip(&m).map(|(b, m)| *b + *m).collect();
        for i in 0..to.len() {
            for j in i + 1..to.len() {
                let ox = to[i].x1.min(to[j].x1) - to[i].x0.max(to[j].x0);
                let oy = to[i].y1.min(to[j].y1) - to[i].y0.max(to[j].y0);
                assert!(ox < -0.99 || oy < -1.99, "{i} {j}: {ox} {oy}");
            }
        }
    }

    #[test]
    fn objects_trade_places_in_one_step() {
        let mut app = App::headless();
        let ids: Vec<ShapeId> = (0..3)
            .map(|i| rect(&mut app, Rect::new(f64::from(i) * 30.0, 0.0, f64::from(i) * 30.0 + 10.0, 10.0)))
            .collect();
        app.select(ids.clone());
        assert!(app.trade_places(Trade::Selected));
        let x = |app: &App, i: usize| app.doc().find_shape(ids[i]).expect("shape").bounds().x0;
        assert_eq!([x(&app, 0), x(&app, 1), x(&app, 2)], [30.0, 60.0, 0.0]);
        app.undo();
        assert_eq!([x(&app, 0), x(&app, 1), x(&app, 2)], [0.0, 30.0, 60.0]);
    }

    #[test]
    fn restack_puts_the_leftmost_on_top() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        let b = rect(&mut app, Rect::new(30.0, 0.0, 40.0, 10.0));
        let c = rect(&mut app, Rect::new(15.0, 0.0, 25.0, 10.0));
        app.select(vec![a, b, c]);
        assert!(app.apply_path_fx(&fx(Op::Restack, &[1.0])));
        let z = app.stacking(&[a, b, c]);
        assert!(z[0] > z[2] && z[2] > z[1], "{z:?}");
    }

    #[test]
    fn a_circle_of_its_own_radius_leaves_no_two_touching() {
        let boxes: Vec<Rect> =
            (0..7).map(|i| Rect::new(0.0, 0.0, 20.0 + f64::from(i), 14.0)).collect();
        for sweep in [360.0, 300.0, 90.0] {
            let mut fx = PathFx::new(Op::OnCircle);
            fx.values[2] = sweep;
            let at: Vec<Point> = moves(&fx, &boxes)
                .iter()
                .zip(&boxes)
                .map(|(m, b)| *m * b.center())
                .collect();
            for (i, a) in at.iter().enumerate() {
                for (j, b) in at.iter().enumerate().skip(i + 1) {
                    let need = (boxes[i].size().to_vec2().hypot()
                        + boxes[j].size().to_vec2().hypot())
                        / 2.0;
                    assert!(a.distance(*b) >= need - 1e-6, "{sweep}: {i} and {j}");
                }
            }
        }
    }

    #[test]
    fn on_a_circle_every_middle_is_the_radius_away() {
        let b: Vec<Rect> = (0..6).map(|i| Rect::new(f64::from(i) * 20.0, 0.0, f64::from(i) * 20.0 + 10.0, 10.0)).collect();
        let f = fx(Op::OnCircle, &[50.0]);
        let c = Point::new(55.0, 5.0);
        for (t, b) in moves(&f, &b).iter().zip(&b) {
            assert!(((*t * b.center()).distance(c) - 50.0).abs() < 1e-9);
        }
        // The first at the top.
        assert!((moves(&f, &b)[0] * b[0].center()).distance(Point::new(55.0, 55.0)) < 1e-9);
    }

    #[test]
    fn quick_colours_change_every_colour_once() {
        let mut r = Rng::new(1, 1);
        let mut go = |q: QuickColor, c| q.apply(c, &mut r);
        assert_eq!(go(QuickColor::Negative, [1.0, 0.0, 0.25]), [0.0, 1.0, 0.75]);
        assert_eq!(go(QuickColor::RotateChannels, [0.1, 0.2, 0.3]), [0.3, 0.1, 0.2]);
        assert_eq!(go(QuickColor::BlackWhite, [0.9, 0.9, 0.9]), [1.0; 3]);
        // Hue there and back again.
        let c = [0.8, 0.3, 0.2];
        let up = go(QuickColor::HueUp, c);
        let back = go(QuickColor::HueDown, up);
        assert!(back.iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-9), "{back:?}");
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        app.select(vec![a]);
        app.apply_fill(Fill::Solid(Color::rgb8(255, 0, 0)));
        assert!(app.quick_color(QuickColor::Negative, 1));
        let f = app.doc().find_shape(a).expect("a").fill.clone();
        assert_eq!(f, Fill::Solid(Color::rgb8(0, 255, 255)));
    }

    #[test]
    fn braille_has_number_and_capital_signs() {
        let mut fig = false;
        let s: String = "Ação 12".chars().map(|c| braille(c, &mut fig)).collect();
        assert_eq!(s, "⠨⠁⠯⠜⠕⠀⠼⠁⠃");
    }
}
