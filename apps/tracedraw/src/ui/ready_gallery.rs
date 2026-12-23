//! The Ready Effects gallery: a window with a picture of every ready
//! effect (`ready_effects.rs`); a click gives it to the selection.

use crate::app::App;
use crate::i18n::tr;
use crate::ready_effects::{picture, Ready, GROUPS};
use crate::theme::Tokens;
use crate::ui::tips::RichTip;
use egui::{Context, Sense, Vec2};

const THUMB: f32 = 72.0;
const TILE: Vec2 = Vec2::new(98.0, 112.0);
/// Pictures made per frame, so the window opens at once.
const PER_FRAME: usize = 2;

#[derive(Debug, Clone, Default)]
pub struct ReadyGallery {
    pub open: bool,
    search: String,
    /// The group shown; `None` for all.
    group: Option<usize>,
}

fn texture(ctx: &Context, r: &Ready, made: &mut usize) -> Option<egui::TextureHandle> {
    let px = (THUMB * ctx.pixels_per_point()).round() as u32;
    let id = egui::Id::new(("ready_effect", r.key, px));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    if *made >= PER_FRAME {
        ctx.request_repaint();
        return None;
    }
    *made += 1;
    let (rgba, w, h) = picture(r, px)?;
    let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], &rgba);
    let t = ctx.load_texture(r.key, image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

pub fn show(app: &mut App, ctx: &Context) {
    if !app.ready_gallery.open {
        return;
    }
    let has = !app.selection.is_empty();
    let mut st = std::mem::take(&mut app.ready_gallery);
    let mut open = true;
    let mut chosen = None;
    egui::Window::new(tr("menu.ready.gallery"))
        .id(egui::Id::new("ready_gallery"))
        .open(&mut open)
        .default_size([560.0, 480.0])
        .default_pos(egui::pos2(240.0, 150.0))
        .min_width(260.0)
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut st.search)
                        .hint_text(tr("menu.ready.search"))
                        .desired_width(180.0),
                );
                let label = st.group.and_then(|i| GROUPS.get(i)).map_or("menu.ready.all", |g| g.0);
                crate::ui::keynav::ComboBox::from_id_salt("ready_gallery_group")
                    .selected_text(tr(label))
                    .width(180.0)
                    .height(400.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut st.group, None, tr("menu.ready.all"));
                        for (i, (key, _)) in GROUPS.iter().enumerate() {
                            ui.selectable_value(&mut st.group, Some(i), tr(key));
                        }
                    });
            });
            ui.label(egui::RichText::new(tr("menu.ready.hint")).color(Tokens::text_dim()).size(11.0));
            ui.separator();
            let find = st.search.trim().to_lowercase();
            let mut made = 0;
            let mut any = false;
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for (i, (group, list)) in GROUPS.iter().enumerate() {
                    if st.group.is_some_and(|g| g != i) {
                        continue;
                    }
                    let group = tr(group);
                    let whole = group.to_lowercase().contains(&find);
                    let list: Vec<&Ready> = list
                        .iter()
                        .filter(|r| whole || tr(r.key).to_lowercase().contains(&find))
                        .collect();
                    if list.is_empty() {
                        continue;
                    }
                    any = true;
                    ui.strong(&group);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for r in list {
                            if tile(ui, r, has, &mut made).clicked() {
                                chosen = Some(r);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                if !any {
                    ui.label(egui::RichText::new(tr("menu.ready.none")).color(Tokens::text_dim()));
                }
            });
        });
    st.open = open;
    app.ready_gallery = st;
    if let Some(r) = chosen {
        app.apply_ready_effect(r);
    }
}

fn tile(ui: &mut egui::Ui, r: &Ready, has: bool, made: &mut usize) -> egui::Response {
    let sense = if has { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(TILE, sense);
    let name = tr(r.key);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if resp.hovered() && has {
            painter.rect_filled(rect, 4.0, Tokens::tool_hover());
        }
        let middle = egui::pos2(rect.center().x, rect.min.y + 4.0 + THUMB / 2.0);
        let pic = egui::Rect::from_center_size(middle, Vec2::splat(THUMB));
        if let Some(t) = texture(ui.ctx(), r, made) {
            let size = t.size_vec2();
            let fit = THUMB / size.x.max(size.y).max(1.0);
            let tint = if has { egui::Color32::WHITE } else { egui::Color32::from_white_alpha(140) };
            let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            painter.image(t.id(), egui::Rect::from_center_size(middle, size * fit), uv, tint);
        }
        let ink = if has { Tokens::text() } else { Tokens::text_dim() };
        let text = painter.layout(name.clone(), egui::FontId::proportional(11.0), ink, TILE.x - 4.0);
        let at = egui::pos2(rect.center().x - text.size().x / 2.0, pic.max.y + 3.0);
        painter.galley(at, text, ink);
    }
    resp.rich_tip(name)
}
