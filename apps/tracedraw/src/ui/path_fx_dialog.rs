//! The dialog of a path effect: its settings, Preview, OK and Cancel
//! (see [`crate::path_fx`]).

use crate::app::App;
use crate::i18n::tr;
use crate::path_fx::{Kind, PathFx};
use crate::ui::btn_icons::IconUi;
use crate::ui::dialogs::{ok_cancel, window};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;

pub fn dialog(app: &mut App, ctx: &Context, st: &mut PathFx, close: &mut bool) {
    let units = app.units;
    let title = tr(st.op.key());
    let mut preview = app.dialog_preview;
    let mut ok = false;
    let mut live = app.path_fx_live;
    window(ctx, title.trim_end_matches('.').to_string())
        .beside_drawing()
        .show(ctx, |ui| {
            ui.set_width(300.0);
            fields(units, ui, st);
            if st.op.can_live() {
                ui.checkbox(&mut live, tr("path_fx.keep_live"))
                    .rich_tip(keyed("path_fx.keep_live"));
            }
            ui.add_space(4.0);
            ui.checkbox(&mut preview, tr("dialog.preview"))
                .rich_tip(crate::ui::tips::pair("dialog.preview", "dialog.preview_desc"));
            ui.add_space(4.0);
            ok = ok_cancel(ui, close);
        });
    app.dialog_preview = preview;
    app.path_fx_live = live;
    if ok {
        let fx = st.clone();
        app.apply_path_fx(&fx);
    }
}

/// The settings of an effect; true when one changed.
pub fn fields(units: crate::app::Units, ui: &mut egui::Ui, fx: &mut PathFx) -> bool {
    let mut changed = false;
    // A file may hold fewer values than the effect has.
    let whole = fx.op.defaults();
    for v in whole.into_iter().skip(fx.values.len()) {
        fx.values.push(v);
    }
    egui::Grid::new("path_fx_fields")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            for (p, v) in fx.op.params().iter().zip(fx.values.iter_mut()) {
                let tip = keyed(p.key);
                if p.kind == Kind::Check {
                    ui.label("");
                    let mut on = *v >= 0.5;
                    if ui.checkbox(&mut on, tr(p.key)).rich_tip(tip).changed() {
                        changed = true;
                        *v = f64::from(u8::from(on));
                    }
                    ui.end_row();
                    continue;
                }
                ui.label(tr(p.key));
                match p.kind {
                    Kind::Length => {
                        let mut u = units.from_mm(*v);
                        let field = NumField::new(&mut u)
                            .range(units.from_mm(p.lo)..=units.from_mm(p.hi))
                            .speed(0.1)
                            .suffix(format!(" {}", units.short()));
                        if ui.add(field).rich_tip(tip).changed() {
                            *v = units.to_mm(u);
                            changed = true;
                        }
                    }
                    Kind::Choice(names) => {
                        let now = (*v as usize).min(names.len().saturating_sub(1));
                        crate::ui::keynav::ComboBox::from_id_salt(p.key)
                            .selected_text(names.get(now).map(|k| tr(k)).unwrap_or_default())
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                for (i, k) in names.iter().enumerate() {
                                    changed |= ui.selectable_value(v, i as f64, tr(k)).changed();
                                }
                            })
                            .response
                            .rich_tip(tip);
                    }
                    Kind::Seed => {
                        ui.horizontal(|ui| {
                            let mut n = *v as u32;
                            let r = ui
                                .add(NumField::new(&mut n).range(0..=999_999))
                                .rich_tip(tip);
                            if r.changed() {
                                *v = f64::from(n);
                                changed = true;
                            }
                            if ui
                                .ibutton("path_fx.another")
                                .rich_tip(keyed("path_fx.another"))
                                .clicked()
                            {
                                *v = f64::from(crate::path_fx::fresh_seed() % 1_000_000);
                                changed = true;
                            }
                        });
                    }
                    kind => {
                        let field = NumField::new(v).range(p.lo..=p.hi).speed(1.0);
                        let field = match kind {
                            Kind::Percent => field.suffix(" %"),
                            Kind::Degrees => field.suffix("\u{b0}"),
                            Kind::Size => field.suffix(" pt"),
                            _ => field.max_decimals(0),
                        };
                        changed |= ui.add(field).rich_tip(tip).changed();
                    }
                }
                ui.end_row();
            }
        });
    changed
}
