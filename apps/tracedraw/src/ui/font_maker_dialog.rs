//! The dialog of Font from Objects (see [`crate::font_maker`]).

use crate::app::App;
use crate::font_maker::FontMaker;
use crate::i18n::{tr, trf};
use crate::ui::dialogs::{ok_cancel, window};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;

pub fn dialog(app: &mut App, ctx: &Context, st: &mut FontMaker, close: &mut bool) {
    let mut ok = false;
    let (read, left) = app.font_maker_reading(st);
    let title = tr("menu.text.font_maker");
    window(ctx, title.trim_end_matches('.').to_string())
        .beside_drawing()
        .show(ctx, |ui| {
            ui.set_width(360.0);
            egui::Grid::new("font_maker_fields")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tr("font_maker.family"));
                    ui.add(
                        egui::TextEdit::singleline(&mut st.family)
                            .hint_text(tr("font_maker.my_font"))
                            .desired_width(220.0),
                    )
                    .rich_tip(keyed("font_maker.family"));
                    ui.end_row();
                    ui.label(tr("font_maker.characters"));
                    ui.add(
                        egui::TextEdit::multiline(&mut st.characters)
                            .desired_rows(3)
                            .desired_width(220.0),
                    )
                    .rich_tip(keyed("font_maker.characters"));
                    ui.end_row();
                    ui.label(tr("font_maker.gap"));
                    ui.add(NumField::new(&mut st.gap).range(-50.0..=200.0).suffix(" %"))
                        .rich_tip(keyed("font_maker.gap"));
                    ui.end_row();
                    ui.label(tr("font_maker.space"));
                    ui.add(NumField::new(&mut st.space).range(1.0..=500.0).suffix(" %"))
                        .rich_tip(keyed("font_maker.space"));
                    ui.end_row();
                    ui.label(tr("font_maker.file"));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut st.svg, false, tr("font_maker.ttf"))
                            .rich_tip(keyed("font_maker.ttf"));
                        ui.selectable_value(&mut st.svg, true, tr("font_maker.svg"))
                            .rich_tip(keyed("font_maker.svg"));
                    });
                    ui.end_row();
                });
            ui.add_enabled(!st.svg, egui::Checkbox::new(&mut st.install, tr("font_maker.install")))
                .rich_tip(keyed("font_maker.install"));
            ui.add_space(4.0);
            ui.label(trf("font_maker.reading", &[("n", &read.chars().count().to_string())]));
            ui.add(egui::Label::new(egui::RichText::new(&read).monospace()).wrap());
            if left > 0 {
                ui.label(trf("font_maker.left_out", &[("n", &left.to_string())]));
            }
            ui.add_space(4.0);
            ok = ok_cancel(ui, close);
        });
    if ok {
        app.last_font_maker = Some(Box::new(st.clone()));
        app.save_font_from_selection(st);
    }
}
