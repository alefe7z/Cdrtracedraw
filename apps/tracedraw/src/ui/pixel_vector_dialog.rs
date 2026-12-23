//! The dialog of Pixel Art to Curves (see [`crate::pixel_vector`]).

use crate::app::App;
use crate::i18n::tr;
use crate::pixel_vector::{Look, Settings};
use crate::ui::dialogs::{ok_cancel, window};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Settings, close: &mut bool) {
    let mut ok = false;
    let title = tr("menu.bitmaps.pixel_art");
    window(ctx, title.trim_end_matches('.').to_string())
        .beside_drawing()
        .show(ctx, |ui| {
            ui.set_width(330.0);
            for look in Look::ALL {
                ui.radio_value(&mut st.look, look, tr(look.key())).rich_tip(keyed(look.key()));
            }
            ui.add_space(4.0);
            egui::Grid::new("pixel_art").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                let joined = st.look != Look::Squares;
                for (key, v, most, unit, on) in [
                    ("pixel_art.even", &mut st.smooth, 100.0, " %", st.look == Look::Smooth),
                    ("pixel_art.lines", &mut st.lines, 20.0, "", joined),
                    ("pixel_art.sparse", &mut st.sparse, 20.0, "", joined),
                    ("pixel_art.islands", &mut st.islands, 50.0, "", joined),
                ] {
                    ui.label(tr(key));
                    ui.add_enabled(on, NumField::new(v).range(0.0..=most).speed(0.5).suffix(unit))
                        .rich_tip(keyed(key));
                    ui.end_row();
                }
            });
            for (key, v) in [
                ("pixel_art.by_color", &mut st.by_color),
                ("pixel_art.cover", &mut st.cover),
                ("pixel_art.delete_original", &mut st.delete_original),
            ] {
                ui.checkbox(v, tr(key)).rich_tip(keyed(key));
            }
            ui.add_space(6.0);
            ok = ok_cancel(ui, close);
        });
    if ok {
        app.pixel_art_to_curves(st);
    }
}
