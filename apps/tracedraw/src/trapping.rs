//! Effects > Trapping: where two flat colours of the selection meet, the
//! lighter one spread a hair under the darker, as curves of their own on
//! top, so that no paper shows when the plates are a little off.

use crate::app::App;
use crate::flat_art::{areas_of_flat, by_color, strip, Area};
use crate::i18n::{tr, trf};
use crate::ui::dialogs::{ok_cancel, window, Dialog};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use tracedraw_core::{BezPath, Color, Command, Fill, Shape, ShapeKind};

/// The dialog's settings, kept for the next time it opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trap {
    /// How far the lighter colour goes, mm.
    pub width: f64,
    /// Colours that share this much of an ink need no trap, percent (a
    /// gap between them shows that ink, not paper); 100 traps them all.
    pub shared: f64,
    /// The trap in the lighter colour, set to overprint; off, in the two
    /// colours mixed (spot inks always overprint).
    pub overprint: bool,
}

impl Default for Trap {
    fn default() -> Self {
        Trap { width: 0.1, shared: 40.0, overprint: false }
    }
}

/// The inks of a colour printed in the four process inks.
fn inks(c: Color) -> Option<[f32; 4]> {
    match c {
        Color::Spot { .. } => None,
        c => match c.convert_to("CMYK") {
            Color::Cmyk { c, m, y, k } => Some([c, m, y, k]),
            _ => None,
        },
    }
}

fn is_paper(c: Color) -> bool {
    inks(c).is_some_and(|i| i.iter().all(|v| *v < 0.01))
}

/// One strip: its curve, its colour and whether it overprints.
fn traps(areas: &[Area], st: &Trap) -> Vec<(BezPath, Color, bool)> {
    let seen: Vec<Area> = by_color(areas).into_iter().filter(|a| !is_paper(a.color)).collect();
    let mut out = Vec::new();
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            let (a, b) = (&seen[i], &seen[j]);
            let (light, dark) = if a.color.luminance() >= b.color.luminance() { (a, b) } else { (b, a) };
            let pair = inks(light.color).zip(inks(dark.color));
            if let Some((l, d)) = pair {
                let common = l.iter().zip(d).map(|(x, y)| x.min(y)).fold(0.0, f32::max);
                if st.shared < 100.0 && f64::from(common) * 100.0 >= st.shared {
                    continue;
                }
            }
            let path = strip(&light.path, &dark.path, st.width);
            if path.elements().is_empty() {
                continue;
            }
            match pair.filter(|_| !st.overprint) {
                Some((l, d)) => {
                    let m = |k: usize| l[k].max(d[k]);
                    out.push((path, Color::Cmyk { c: m(0), m: m(1), y: m(2), k: m(3) }, false));
                }
                None => out.push((path, light.color, true)),
            }
        }
    }
    out
}

impl App {
    pub fn open_trapping(&mut self) {
        self.dialog = Dialog::Trapping(self.more.trap);
    }

    pub(crate) fn trapping_preview(&self, st: &Trap) -> Vec<BezPath> {
        traps(&areas_of_flat(&self.selected_shapes()), st).into_iter().map(|t| t.0).collect()
    }

    /// Lay the traps over the selection as one group; how many strips.
    pub fn make_traps(&mut self, st: &Trap) -> usize {
        self.more.trap = *st;
        let sel = self.selection.clone();
        let Some(layer) = self.active_layer() else { return 0 };
        let made = traps(&areas_of_flat(&self.selected_shapes()), st);
        let n = made.len();
        if n == 0 {
            self.status = tr("trapping.none");
            return 0;
        }
        let children: Vec<Shape> = made
            .into_iter()
            .map(|(path, color, over)| {
                let mut s = Shape::new(self.engine.new_shape_id(), ShapeKind::Path { path, closed: true });
                s.fill = Fill::Solid(color);
                s.stroke = None;
                s.overprint_fill = over;
                s
            })
            .collect();
        let id = self.engine.new_shape_id();
        let mut group = Shape::new(id, ShapeKind::Group { children });
        group.name = Some(tr("trapping.name"));
        let mut cmds = vec![Command::AddShape { layer, shape: group }];
        if let Some(top) = sel.iter().max_by_key(|id| self.z_key(**id)) {
            cmds.push(Command::PlaceBeside { shapes: vec![id], reference: *top, in_front: true });
        }
        if let Err(e) = self.engine.run_batch("Trapping", &cmds) {
            self.status = e.to_string();
            return 0;
        }
        self.select(vec![id]);
        self.status = trf("trapping.done", &[("n", &n.to_string())]);
        n
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Trap, close: &mut bool) {
    let mut ok = false;
    let title = tr("menu.effects.trapping");
    window(ctx, title.trim_end_matches('.').to_string()).beside_drawing().show(ctx, |ui| {
        ui.set_width(360.0);
        egui::Grid::new("trapping").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
            ui.label(tr("trapping.width"));
            ui.add(NumField::new(&mut st.width).range(0.01..=5.0).speed(0.01).suffix(" mm").width(70.0))
                .rich_tip(keyed("trapping.width"));
            ui.end_row();
            ui.label(tr("trapping.shared"));
            ui.add(NumField::new(&mut st.shared).range(1.0..=100.0).speed(1.0).suffix(" %"))
                .rich_tip(keyed("trapping.shared"));
            ui.end_row();
        });
        ui.checkbox(&mut st.overprint, tr("trapping.overprint")).rich_tip(keyed("trapping.overprint"));
        ui.checkbox(&mut app.dialog_preview, tr("dialog.preview")).rich_tip(keyed("dialog.preview"));
        ui.add_space(6.0);
        ok = ok_cancel(ui, close);
    });
    if ok {
        app.make_traps(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::shaping::{filled_area, FillRule};

    fn rect(app: &mut App, r: Rect, c: Color) -> tracedraw_core::ShapeId {
        app.new_shape_styled(ShapeKind::Rect { rect: r, radius: 0.0, corners: None }, |s| {
            s.fill = Fill::Solid(c);
            s.stroke = None;
        })
        .expect("rect")
    }

    #[test]
    fn the_lighter_colour_goes_under_the_darker() {
        let mut app = App::headless();
        let yellow = Color::cmyk8(0, 0, 255, 0);
        let blue = Color::cmyk8(255, 200, 0, 0);
        let a = rect(&mut app, Rect::new(0.0, 0.0, 50.0, 50.0), yellow);
        let b = rect(&mut app, Rect::new(20.0, 20.0, 30.0, 30.0), blue);
        app.select(vec![a, b]);
        assert_eq!(app.make_traps(&Trap { width: 0.5, ..Trap::default() }), 1);
        let g = app.selected_shapes().remove(0);
        let ShapeKind::Group { children } = &g.kind else { panic!("{:?}", g.kind) };
        let ShapeKind::Path { path, .. } = &children[0].kind else { panic!() };
        // A frame half a millimetre wide inside the blue square.
        assert!((filled_area(path, FillRule::EvenOdd) - 19.0).abs() < 0.05);
        match &children[0].fill {
            Fill::Solid(Color::Cmyk { c, m, y, .. }) => assert!(*c > 0.99 && *m > 0.7 && *y > 0.99),
            f => panic!("{f:?}"),
        }
        app.undo();
        assert!(app.doc().find_shape(b).is_some() && app.doc().find_shape(g.id).is_none(), "one step");
        // Colours that share an ink are left alone unless asked.
        app.select(vec![b]);
        let green = rect(&mut app, Rect::new(30.0, 20.0, 40.0, 30.0), Color::cmyk8(255, 0, 255, 0));
        app.select(vec![b, green]);
        assert_eq!(app.make_traps(&Trap::default()), 0);
        assert_eq!(app.make_traps(&Trap { shared: 100.0, overprint: true, ..Trap::default() }), 1);
        assert!(match &app.selected_shapes()[0].kind {
            ShapeKind::Group { children } => children[0].overprint_fill,
            _ => false,
        });
    }
}
