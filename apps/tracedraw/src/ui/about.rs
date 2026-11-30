//! Help > About CD Draw: a deep blue banner with the application icon,
//! the name, the tagline and the version over a few faint curves with a
//! selected node (see `brand.rs`), then the CD Draw artwork, a short
//! description and the facts (author, license, source code, how it is
//! built) as a two-column list,
//! the copyright line and a Close button.

use crate::i18n::{tr, trf};
use crate::theme::Tokens;
use crate::ui::brand;
use crate::ui::tips::RichTip;
use egui::{
    Color32, Context, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Ui,
    Vec2,
};

/// Banner height in points, including the body margin it covers.
const BANNER_H: f32 = 136.0;
/// The body's top margin, which the banner covers so it meets the title bar.
const BODY_TOP: f32 = 12.0;
/// The body's side margin plus the white edge, which the banner covers so
/// it meets the window border.
const BLEED: f32 = 14.0 + crate::ui::chrome::EDGE;
const ABOUT_ART_TEXTURE: &str = "about_art_texture";

fn about_art(ctx: &Context) -> Option<TextureHandle> {
    let id = egui::Id::new(ABOUT_ART_TEXTURE);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let bytes = include_bytes!("../../../../assets/about/cd-draw.jpg");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .ok()?
        .to_rgb8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgb(size, image.as_raw());
    let texture = ctx.load_texture("about_art", color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

/// The banner across the top of the dialog body.
fn banner(ui: &mut Ui, icon: Option<&TextureHandle>) {
    let (slot, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), BANNER_H - BODY_TOP),
        Sense::hover(),
    );
    let rect = Rect::from_min_max(
        Pos2::new(slot.left() - BLEED, slot.top() - BODY_TOP),
        Pos2::new(slot.right() + BLEED, slot.bottom()),
    );
    let painter = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(rect);
    brand::gradient(&painter, rect);
    brand::curves(&painter, rect, 1.0, &[0.5]);

    let icon_size = 76.0;
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 26.0, rect.center().y - icon_size / 2.0),
        Vec2::splat(icon_size),
    );
    brand::paint_icon(&painter, icon, icon_rect);

    let name = brand::name_galley(&painter, 29.0);
    let tagline = painter.layout_no_wrap(
        tr("dialog.about_tagline"),
        FontId::proportional(14.5),
        brand::TAGLINE,
    );
    let version = painter.layout_no_wrap(
        format!("{} {}", tr("dialog.version"), env!("CARGO_PKG_VERSION")),
        FontId::proportional(11.5),
        Color32::from_rgb(0xE4, 0xEC, 0xF8),
    );
    let chip = version.size() + Vec2::new(16.0, 6.0);
    let block_h = name.size().y + 2.0 + tagline.size().y + 10.0 + chip.y;
    let left = icon_rect.right() + 20.0;
    let mut y = rect.center().y - block_h / 2.0;
    let name_h = name.size().y;
    painter.galley(Pos2::new(left, y), name, Color32::WHITE);
    y += name_h + 2.0;
    let tagline_h = tagline.size().y;
    painter.galley(Pos2::new(left + 1.0, y), tagline, brand::TAGLINE);
    y += tagline_h + 10.0;
    let chip_rect = Rect::from_min_size(Pos2::new(left + 1.0, y), chip);
    painter.rect(
        chip_rect,
        CornerRadius::same(10),
        Color32::from_white_alpha(26),
        Stroke::new(1.0, Color32::from_white_alpha(60)),
        egui::StrokeKind::Inside,
    );
    painter.galley(chip_rect.min + Vec2::new(8.0, 3.0), version, Color32::WHITE);
    // The ALPHA badge beside the version, its meaning on hover.
    let alpha = painter.layout_no_wrap(
        tr("dialog.alpha"),
        FontId::proportional(11.5),
        Color32::WHITE,
    );
    let badge = Rect::from_min_size(
        Pos2::new(chip_rect.right() + 8.0, chip_rect.top()),
        Vec2::new(alpha.size().x + 16.0, chip.y),
    );
    painter.rect(
        badge,
        CornerRadius::same(10),
        Color32::from_rgb(0x2E, 0xA0, 0x43),
        Stroke::NONE,
        egui::StrokeKind::Inside,
    );
    painter.galley(badge.min + Vec2::new(8.0, 3.0), alpha, Color32::WHITE);
    ui.interact(badge, ui.id().with("about_alpha"), Sense::hover())
        .rich_tip(tr("dialog.alpha_tip"));
}

/// One row of the facts list: a dim label and its value.
fn fact(ui: &mut Ui, label: &str, value: impl FnOnce(&mut Ui)) {
    ui.label(RichText::new(label).color(Tokens::text_dim()));
    value(ui);
    ui.end_row();
}

/// Draw the About box; sets `close` when it should close.
pub fn about_dialog(ctx: &Context, close: &mut bool) {
    let icon = brand::icon(ctx);
    crate::ui::chrome::window(tr("dialog.about")).show(ctx, |ui| {
        ui.set_width(480.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        banner(ui, icon.as_ref());
        ui.add_space(16.0);
        if let Some(art) = about_art(ui.ctx()) {
            let size = art.size_vec2();
            ui.image((art.id(), size * (ui.available_width() / size.x)));
            ui.add_space(12.0);
        }
        ui.add(
            egui::Label::new(
                RichText::new(tr("dialog.about_text"))
                    .size(13.5)
                    .line_height(Some(20.0)),
            )
            .wrap(),
        );
        ui.add_space(12.0);
        let (line, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(
            line.x_range(),
            line.center().y,
            Stroke::new(1.0, Color32::from_gray(0xD6)),
        );
        ui.add_space(12.0);
        egui::Grid::new("about_facts")
            .num_columns(2)
            .spacing([22.0, 10.0])
            .show(ui, |ui| {
                fact(ui, &tr("dialog.about_author"), |ui| {
                    ui.label(env!("CARGO_PKG_AUTHORS"));
                });
                fact(ui, &tr("dialog.about_license"), |ui| {
                    ui.label(tr("dialog.about_license_value"));
                });
                fact(ui, &tr("dialog.about_source_label"), |ui| {
                    ui.label(env!("CARGO_PKG_REPOSITORY"));
                });
                fact(ui, &tr("dialog.about_built"), |ui| {
                    ui.add(egui::Label::new(tr("dialog.about_ai")).wrap());
                });
            });
        ui.add_space(14.0);
        ui.label(
            RichText::new(trf(
                "dialog.about_copyright",
                &[("name", env!("CARGO_PKG_AUTHORS"))],
            ))
            .size(12.0)
            .color(Tokens::text_dim()),
        );
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(tr("dialog.about_trademark"))
                    .size(11.0)
                    .color(Tokens::text_dim()),
            )
            .wrap(),
        );
        if crate::ui::chrome::button_row(ui, &[&tr("dialog.close")], false).is_some() {
            *close = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_about_box_draws_on_the_welcome_screen() {
        let ctx = crate::theme::ui_context();
        let mut close = false;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1600.0, 1000.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            about_dialog(ui.ctx(), &mut close);
        });
        out.textures_delta.clear();
        assert!(!close);
        let size = ctx.data(|data| {
            data.get_temp::<TextureHandle>(egui::Id::new(ABOUT_ART_TEXTURE))
                .map(|texture| texture.size())
        });
        assert_eq!(size, Some([1600, 909]));
    }
}
