//! Object > Transformations > Vary Values: one value of the selected
//! objects, or of the objects of one selected group, going evenly from a
//! first amount to a last: their opacity, size, turn, outline width,
//! colour and so on, in one undo step.

use crate::app::App;
use crate::i18n::tr;
use crate::ui::dialogs::{ok_cancel, window, Dialog};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use std::collections::HashMap;
use tracedraw_core::color_convert::{map_shape_parts, ColorParts};
use tracedraw_core::geometry::{Affine, Rect, Vec2};
use tracedraw_core::patch::StrokeField;
use tracedraw_core::{Color, Command, Shape, ShapeId, ShapeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Opacity,
    Width,
    Height,
    Scale,
    Turn,
    MoveX,
    MoveY,
    Outline,
    FontSize,
    Hue,
    Saturation,
    Brightness,
}

/// What a value is measured in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Percent,
    Length,
    Degrees,
    Points,
}

impl Value {
    pub const ALL: [Value; 12] = [
        Value::Opacity,
        Value::Width,
        Value::Height,
        Value::Scale,
        Value::Turn,
        Value::MoveX,
        Value::MoveY,
        Value::Outline,
        Value::FontSize,
        Value::Hue,
        Value::Saturation,
        Value::Brightness,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Value::Opacity => "vary_values.opacity",
            Value::Width => "vary_values.width",
            Value::Height => "vary_values.height",
            Value::Scale => "vary_values.scale",
            Value::Turn => "vary_values.turn",
            Value::MoveX => "vary_values.move_x",
            Value::MoveY => "vary_values.move_y",
            Value::Outline => "vary_values.outline",
            Value::FontSize => "vary_values.font_size",
            Value::Hue => "vary_values.hue",
            Value::Saturation => "vary_values.saturation",
            Value::Brightness => "vary_values.brightness",
        }
    }

    fn unit(self) -> Unit {
        match self {
            Value::Opacity | Value::Scale | Value::Saturation | Value::Brightness => Unit::Percent,
            Value::Width | Value::Height | Value::MoveX | Value::MoveY | Value::Outline => Unit::Length,
            Value::Turn | Value::Hue => Unit::Degrees,
            Value::FontSize => Unit::Points,
        }
    }

    /// The least and most it can be.
    fn range(self) -> (f64, f64) {
        match self {
            Value::Opacity | Value::Saturation | Value::Brightness => (0.0, 100.0),
            Value::Width | Value::Height => (0.01, 100_000.0),
            Value::Scale => (0.1, 10_000.0),
            Value::MoveX | Value::MoveY => (-100_000.0, 100_000.0),
            Value::Turn | Value::Hue => (-3600.0, 3600.0),
            Value::Outline => (0.0, 1000.0),
            Value::FontSize => (0.1, 10_000.0),
        }
    }

    /// The amounts first offered.
    fn usual(self) -> [f64; 2] {
        match self {
            Value::Opacity => [100.0, 10.0],
            Value::Width | Value::Height => [10.0, 50.0],
            Value::Scale => [100.0, 200.0],
            Value::Turn => [0.0, 90.0],
            Value::MoveX | Value::MoveY => [0.0, 50.0],
            Value::Outline => [0.1, 2.0],
            Value::FontSize => [12.0, 48.0],
            Value::Hue => [0.0, 300.0],
            Value::Saturation | Value::Brightness => [20.0, 100.0],
        }
    }
}

/// Which object is the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// The lowest in the stack first.
    Stack,
    Across,
    Down,
    /// As they were selected.
    Picked,
}

impl Order {
    pub const ALL: [Order; 4] = [Order::Stack, Order::Across, Order::Down, Order::Picked];
    pub fn key(self) -> &'static str {
        match self {
            Order::Stack => "vary_values.order_stack",
            Order::Across => "vary_values.order_across",
            Order::Down => "vary_values.order_down",
            Order::Picked => "vary_values.order_picked",
        }
    }
}

/// The dialog's settings, kept for the next time it opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VaryValues {
    pub value: Value,
    /// The first object's amount and the last one's (lengths in mm).
    pub ends: [f64; 2],
    pub order: Order,
}

impl Default for VaryValues {
    fn default() -> Self {
        VaryValues { value: Value::Opacity, ends: Value::Opacity.usual(), order: Order::Stack }
    }
}

impl App {
    /// The objects the amounts go over: those selected, or the members of
    /// the one group that is.
    fn varied(&self) -> Vec<ShapeId> {
        match self.selected_rc().as_slice() {
            [Shape { kind: ShapeKind::Group { children }, .. }] => children.iter().map(|c| c.id).collect(),
            _ => self.selection.clone(),
        }
    }

    pub fn can_vary_values(&self) -> bool {
        self.varied().len() > 1
    }

    pub fn open_vary_values(&mut self) {
        if self.can_vary_values() {
            self.dialog = Dialog::VaryValues(self.last_vary_values);
        }
    }

    /// Give the objects the amounts of `st`, in one undo step.
    pub fn vary_values(&mut self, st: &VaryValues) {
        self.last_vary_values = *st;
        let kept = self.selection.clone();
        self.select(self.varied());
        let mut items: Vec<(Shape, Rect)> = self
            .selected_shapes()
            .into_iter()
            .zip(self.selected_bounds().iter().copied())
            .collect();
        match st.order {
            Order::Picked => {}
            Order::Across => items.sort_by(|a, b| a.1.center().x.total_cmp(&b.1.center().x)),
            Order::Down => items.sort_by(|a, b| b.1.center().y.total_cmp(&a.1.center().y)),
            Order::Stack => {
                fn walk(s: &Shape, rank: &mut HashMap<ShapeId, usize>) {
                    rank.insert(s.id, rank.len());
                    if let ShapeKind::Group { children } = &s.kind {
                        children.iter().for_each(|c| walk(c, rank));
                    }
                    if let ShapeKind::ClipFrame { contents, .. } = &s.kind {
                        contents.iter().for_each(|c| walk(c, rank));
                    }
                }
                let mut rank = HashMap::new();
                for l in self.page_layers() {
                    l.shapes.iter().for_each(|s| walk(s, &mut rank));
                }
                items.sort_by_key(|i| rank.get(&i.0.id).copied().unwrap_or(usize::MAX));
            }
        }
        let count = items.len();
        if count < 2 {
            self.select(kept);
            return;
        }
        let (lo, hi) = st.value.range();
        let mark = self.engine.begin_group();
        for (i, (s, b)) in items.iter().enumerate() {
            let t = i as f64 / (count - 1) as f64;
            let v = (st.ends[0] + (st.ends[1] - st.ends[0]) * t).clamp(lo, hi);
            self.give_value(s, *b, st.value, v);
        }
        let ids: Vec<ShapeId> = items.iter().map(|i| i.0.id).collect();
        self.apply_hinting(&ids);
        self.reflow_chains_of(&ids);
        self.engine.end_group(mark, "Vary Values");
        self.select(kept);
    }

    fn give_value(&mut self, s: &Shape, b: Rect, value: Value, v: f64) {
        let shapes = vec![s.id];
        let c = b.center().to_vec2();
        let about = |t: Affine| Affine::translate(c) * t * Affine::translate(-c);
        let part = |now: f64| if now > 1e-9 { v / now } else { 1.0 };
        let transform = match value {
            Value::Width => about(Affine::scale_non_uniform(part(b.width()), 1.0)),
            Value::Height => about(Affine::scale_non_uniform(1.0, part(b.height()))),
            Value::Scale => about(Affine::scale(v / 100.0)),
            Value::Turn => about(Affine::rotate(v.to_radians())),
            Value::MoveX => Affine::translate(Vec2::new(v, 0.0)),
            Value::MoveY => Affine::translate(Vec2::new(0.0, v)),
            Value::Opacity => {
                self.run(Command::SetOpacity { shapes, opacity: v / 100.0 });
                return;
            }
            Value::Outline => {
                if let Some(mut stroke) = s.stroke.clone() {
                    stroke.width = v;
                    self.run(Command::PatchStroke { shapes, stroke, fields: vec![StrokeField::Width] });
                }
                return;
            }
            Value::FontSize => {
                let ShapeKind::Text { mut spans, origin, frame, align, para, on_path } = s.kind.clone() else {
                    return;
                };
                spans.iter_mut().for_each(|s| s.size_pt = v);
                let kind = ShapeKind::Text { spans, origin, frame, align, para, on_path };
                self.run(Command::SetShapeKind { shape: s.id, kind });
                return;
            }
            Value::Hue | Value::Saturation | Value::Brightness => {
                // The object where it stands, in its group if it has one.
                let Some(mut own) = self.doc().find_shape(s.id).cloned() else { return };
                let paint = |c: Color| {
                    let (mut h, mut s, mut b) = c.to_hsb();
                    match value {
                        Value::Hue => h = v.rem_euclid(360.0),
                        Value::Saturation => s = v / 100.0,
                        _ => b = v / 100.0,
                    }
                    Color::from_hsb(h, s, b)
                };
                if map_shape_parts(&mut own, &paint, ColorParts::Fill) > 0 {
                    self.run(Command::ReplaceShapes { replacements: vec![(s.id, own)] });
                }
                return;
            }
        };
        self.run(Command::TransformShapes { shapes, transform });
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut VaryValues, close: &mut bool) {
    let units = app.units;
    let title = tr("menu.object.vary_values");
    let mut ok = false;
    window(ctx, title.trim_end_matches('.').to_string()).beside_drawing().show(ctx, |ui| {
        ui.set_width(320.0);
        egui::Grid::new("vary_values").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
            ui.label(tr("vary_values.value"));
            let before = st.value;
            egui::ComboBox::from_id_salt("vary_values_value")
                .selected_text(tr(st.value.key()))
                .show_ui(ui, |ui| {
                    for v in Value::ALL {
                        ui.selectable_value(&mut st.value, v, tr(v.key())).rich_tip(keyed(v.key()));
                    }
                })
                .response
                .rich_tip(keyed("vary_values.value"));
            if st.value != before {
                st.ends = st.value.usual();
            }
            ui.end_row();
            let (lo, hi) = st.value.range();
            for (v, key) in st.ends.iter_mut().zip(["vary_values.from", "vary_values.to"]) {
                ui.label(tr(key));
                let suffix = match st.value.unit() {
                    Unit::Percent => " %".to_string(),
                    Unit::Degrees => "°".to_string(),
                    Unit::Points => " pt".to_string(),
                    Unit::Length => format!(" {}", units.short()),
                };
                if st.value.unit() == Unit::Length {
                    let mut u = units.from_mm(*v);
                    let range = units.from_mm(lo)..=units.from_mm(hi);
                    if ui
                        .add(NumField::new(&mut u).range(range).speed(0.1).suffix(suffix))
                        .rich_tip(keyed(key))
                        .changed()
                    {
                        *v = units.to_mm(u);
                    }
                } else {
                    ui.add(NumField::new(v).range(lo..=hi).speed(1.0).suffix(suffix)).rich_tip(keyed(key));
                }
                ui.end_row();
            }
            ui.label(tr("vary_values.order"));
            egui::ComboBox::from_id_salt("vary_values_order")
                .selected_text(tr(st.order.key()))
                .show_ui(ui, |ui| {
                    for o in Order::ALL {
                        ui.selectable_value(&mut st.order, o, tr(o.key())).rich_tip(keyed(o.key()));
                    }
                })
                .response
                .rich_tip(keyed("vary_values.order"));
            ui.end_row();
        });
        ui.add_space(6.0);
        ok = ok_cancel(ui, close);
    });
    if ok {
        app.vary_values(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::Fill;

    fn rects(app: &mut App, xs: &[f64]) -> Vec<ShapeId> {
        xs.iter()
            .map(|x| {
                app.new_shape(ShapeKind::Rect {
                    rect: Rect::new(*x, 0.0, x + 10.0, 10.0),
                    radius: 0.0,
                    corners: None,
                })
                .expect("rect")
            })
            .collect()
    }

    fn set(app: &mut App, value: Value, ends: [f64; 2], order: Order) {
        app.vary_values(&VaryValues { value, ends, order });
    }

    #[test]
    fn amounts_go_evenly_over_the_objects_in_the_order_asked() {
        let mut app = App::headless();
        let ids = rects(&mut app, &[40.0, 0.0, 20.0]);
        app.select(vec![ids[2], ids[0], ids[1]]);
        let seen = |app: &App| ids.iter().map(|i| app.doc().find_shape(*i).expect("there").opacity).collect::<Vec<_>>();
        set(&mut app, Value::Opacity, [10.0, 100.0], Order::Stack);
        assert_eq!(seen(&app), [0.1, 0.55, 1.0]);
        set(&mut app, Value::Opacity, [10.0, 100.0], Order::Across);
        assert_eq!(seen(&app), [1.0, 0.1, 0.55]);
        app.undo();
        assert_eq!(seen(&app), [0.1, 0.55, 1.0], "one step");
        set(&mut app, Value::Width, [5.0, 15.0], Order::Stack);
        let w: Vec<f64> = ids.iter().map(|i| app.doc().find_shape(*i).expect("there").bounds().width()).collect();
        assert!(w.iter().zip([5.0, 10.0, 15.0]).all(|(a, b)| (a - b).abs() < 1e-6), "{w:?}");
    }

    #[test]
    fn a_selected_group_varies_its_members() {
        let mut app = App::headless();
        let ids = rects(&mut app, &[0.0, 20.0, 40.0]);
        for id in &ids {
            app.run(Command::SetFill { shapes: vec![*id], fill: Fill::Solid(Color::rgb8(255, 0, 0)) });
        }
        app.select(ids.clone());
        app.group_selection();
        let group = app.selection.clone();
        assert_eq!(group.len(), 1);
        set(&mut app, Value::Hue, [0.0, 240.0], Order::Stack);
        assert_eq!(app.selection, group);
        let c: Vec<[u8; 3]> = ids
            .iter()
            .map(|i| match &app.doc().find_shape(*i).expect("there").fill {
                Fill::Solid(c) => c.to_rgb8(),
                f => panic!("{f:?}"),
            })
            .collect();
        assert_eq!(c, [[255, 0, 0], [0, 255, 0], [0, 0, 255]]);
        set(&mut app, Value::Turn, [0.0, 90.0], Order::Stack);
        let b = app.doc().find_shape(ids[1]).expect("there").bounds();
        assert!((b.width() - 200f64.sqrt()).abs() < 1e-6, "{b:?}");
    }
}
