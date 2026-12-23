//! Embedded SVG artwork rendered once per physical size and theme.
use egui::{Color32, Painter, Pos2, Rect};

macro_rules! artwork {
    ($($name:literal),+ $(,)?) => {
        #[cfg(test)]
        pub(crate) const NAMES: &[&str] = &[$($name),+];

        fn source(name: &str) -> Option<&'static str> {
            match name {
                $($name => Some(include_str!(concat!("../../../../assets/icons/reference-bar/", $name, ".svg"))),)+
                _ => None,
            }
        }
    };
}

artwork! {
    "orientacao-vertical",
    "orientacao-horizontal",
    "todas-paginas",
    "pagina-atual",
    "largura-pagina",
    "altura-pagina",
    "passo-movimento",
    "duplicacao-x",
    "duplicacao-y",
    "area-preenchida",
    "alinhamento-esquerda",
    "alinhamento-centro",
    "alinhamento-direita",
    "alinhamento-justificado",
    "editar-texto",
    "contorno-texto",
    "texto-horizontal",
    "texto-vertical",
    "painel-lateral",
    "modelos",
    "entrelinhas",
    "recuo-esquerdo",
    "recuo-direito",
    "recuo-primeira-linha",
    "espaco-antes",
    "espaco-depois",
    "abrir",
    "capitular",
    "captura",
    "colar",
    "colunas",
    "configuracoes",
    "copiar",
    "desfazer",
    "espelhar-horizontal",
    "espelhar-vertical",
    "exportar",
    "girar",
    "importar",
    "imprimir",
    "inicio",
    "italico",
    "lista",
    "negrito",
    "novo",
    "pdf",
    "recortar",
    "refazer",
    "salvar",
    "sublinhado",
    "texto",
    "zoom-altura",
    "zoom-largura",
    "zoom-mais",
    "zoom-menos",
    "zoom-pagina",
    "zoom-selecao",
    "zoom-todos",
    "excluir",
    "tela-cheia",
    "reguas",
    "grade",
    "guias",
    "iniciar",
}

fn raster(name: &str, side: u32, color: Color32, accents: bool) -> Option<egui::ColorImage> {
    // Tint before antialiasing to keep edges clean on light and dark backgrounds.
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let plain = format!("#{r:02x}{g:02x}{b:02x}");
    let mut svg = source(name)?.replace("#ffffff", "currentColor");
    for (token, accent) in [
        ("#00ff00", "#1e9e3c"),
        ("#00ffff", "#149abd"),
        ("#ff0000", "#cf5950"),
    ] {
        svg = svg.replace(token, if accents { accent } else { "currentColor" });
    }
    let svg = svg.replace("currentColor", &plain);
    let tree = resvg::usvg::Tree::from_str(&svg, &Default::default()).ok()?;
    let mut pixels = tiny_skia::Pixmap::new(side, side)?;
    let scale = side as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    Some(egui::ColorImage::from_rgba_premultiplied(
        [side as usize; 2],
        pixels.data(),
    ))
}

/// Cache both a successfully loaded texture and a failed load.
/// Keeping None prevents a malformed resource being parsed on every frame.
pub(super) fn cached_texture(
    ctx: &egui::Context,
    key: egui::Id,
    load: impl FnOnce() -> Option<egui::TextureHandle>,
) -> Option<egui::TextureHandle> {
    if let Some(cached) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(key)) {
        return cached;
    }
    let texture = load();
    ctx.data_mut(|d| d.insert_temp(key, texture.clone()));
    texture
}

/// Render at physical display resolution, with optional accents only when enabled.
pub fn draw(painter: &Painter, rect: Rect, name: &'static str, color: Color32) -> bool {
    let ctx = painter.ctx();
    let dpi = ctx.pixels_per_point();
    let side = (rect.width().min(rect.height()) * dpi)
        .round()
        .clamp(8.0, 256.0) as u32;
    // An integer origin and extent avoid a second interpolation on the GPU.
    let size = egui::Vec2::splat(side as f32 / dpi);
    let origin = ((rect.center() - size * 0.5).to_vec2() * dpi).round() / dpi;
    let rect = Rect::from_min_size(origin.to_pos2(), size);
    let accents = super::icons_cd::colored() && color == crate::theme::Tokens::icon();
    let key = egui::Id::new(("reference_bar_svg_v3", name, side, color, accents));
    let texture = cached_texture(ctx, key, || {
        raster(name, side, color, accents).map(|image| {
            ctx.load_texture(
                format!("reference_bar_{name}_{side}"),
                image,
                egui::TextureOptions::LINEAR,
            )
        })
    });
    let Some(texture) = texture else {
        return false;
    };
    painter.image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
        Color32::from_white_alpha(color.a()),
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_reference_icon_renders_with_transparent_background() {
        for name in NAMES {
            for side in [12, 16, 18, 20, 24, 30, 36, 48] {
                let image = raster(name, side, Color32::WHITE, false).expect(name);
                assert!(image.pixels.iter().any(|p| p.a() > 0), "{name}");
                assert!(image.pixels.iter().any(|p| p.a() == 0), "{name}");
            }
        }
    }
    #[test]
    fn failed_rasterization_is_cached() {
        let ctx = egui::Context::default();
        let key = egui::Id::new("missing_icon");
        let mut attempts = 0;
        for _ in 0..4 {
            assert!(cached_texture(&ctx, key, || {
                attempts += 1;
                None
            })
            .is_none());
        }
        assert_eq!(attempts, 1);
    }

    #[test]
    fn theme_tint_and_optional_accents_reach_the_rendered_pixels() {
        let plain = Color32::from_rgb(80, 80, 80);
        for name in ["novo", "lista", "captura", "colunas"] {
            let mono = raster(name, 48, plain, false).expect(name);
            assert!(
                mono.pixels
                    .iter()
                    .filter(|p| p.a() > 0)
                    .all(|p| p.r() == p.g() && p.g() == p.b()),
                "{name}"
            );
            let colored = raster(name, 48, plain, true).expect(name);
            assert!(
                colored.pixels.iter().any(|p| p.a() > 0 && p.r() != p.g()),
                "{name}"
            );
            assert_ne!(mono.pixels, colored.pixels, "{name}");
        }
        assert!(raster("not_an_icon", 24, plain, false).is_none());
    }
}
