//! Theme-aware PNG artwork and cached icon textures.
use egui::{Color32, Painter, Pos2, Rect};

#[cfg(test)]
pub(crate) const NAMES: &[&str] = &[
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
];

fn source(name: &str) -> Option<&'static [u8]> {
    match name {
        "orientacao-vertical" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/orientacao-vertical.png"
        )),
        "orientacao-horizontal" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/orientacao-horizontal.png"
        )),
        "todas-paginas" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/todas-paginas.png"
        )),
        "pagina-atual" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/pagina-atual.png"
        )),
        "largura-pagina" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/largura-pagina.png"
        )),
        "altura-pagina" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/altura-pagina.png"
        )),
        "passo-movimento" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/passo-movimento.png"
        )),
        "duplicacao-x" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/duplicacao-x.png"
        )),
        "duplicacao-y" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/duplicacao-y.png"
        )),
        "area-preenchida" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/area-preenchida.png"
        )),
        "alinhamento-esquerda" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/alinhamento-esquerda.png"
        )),
        "alinhamento-centro" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/alinhamento-centro.png"
        )),
        "alinhamento-direita" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/alinhamento-direita.png"
        )),
        "alinhamento-justificado" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/alinhamento-justificado.png"
        )),
        "editar-texto" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/editar-texto.png"
        )),
        "contorno-texto" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/contorno-texto.png"
        )),
        "texto-horizontal" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/texto-horizontal.png"
        )),
        "texto-vertical" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/texto-vertical.png"
        )),
        "painel-lateral" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/painel-lateral.png"
        )),
        "modelos" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/modelos.png"
        )),
        "entrelinhas" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/entrelinhas.png"
        )),
        "recuo-esquerdo" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/recuo-esquerdo.png"
        )),
        "recuo-direito" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/recuo-direito.png"
        )),
        "recuo-primeira-linha" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/recuo-primeira-linha.png"
        )),
        "espaco-antes" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/espaco-antes.png"
        )),
        "espaco-depois" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/espaco-depois.png"
        )),
        "abrir" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/abrir.png"
        )),
        "capitular" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/capitular.png"
        )),
        "captura" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/captura.png"
        )),
        "colar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/colar.png"
        )),
        "colunas" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/colunas.png"
        )),
        "configuracoes" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/configuracoes.png"
        )),
        "copiar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/copiar.png"
        )),
        "desfazer" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/desfazer.png"
        )),
        "espelhar-horizontal" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/espelhar-horizontal.png"
        )),
        "espelhar-vertical" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/espelhar-vertical.png"
        )),
        "exportar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/exportar.png"
        )),
        "girar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/girar.png"
        )),
        "importar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/importar.png"
        )),
        "imprimir" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/imprimir.png"
        )),
        "inicio" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/inicio.png"
        )),
        "italico" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/italico.png"
        )),
        "lista" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/lista.png"
        )),
        "negrito" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/negrito.png"
        )),
        "novo" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/novo.png"
        )),
        "pdf" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/pdf.png"
        )),
        "recortar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/recortar.png"
        )),
        "refazer" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/refazer.png"
        )),
        "salvar" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/salvar.png"
        )),
        "sublinhado" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/sublinhado.png"
        )),
        "texto" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/texto.png"
        )),
        "zoom-altura" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-altura.png"
        )),
        "zoom-largura" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-largura.png"
        )),
        "zoom-mais" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-mais.png"
        )),
        "zoom-menos" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-menos.png"
        )),
        "zoom-pagina" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-pagina.png"
        )),
        "zoom-selecao" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-selecao.png"
        )),
        "zoom-todos" => Some(include_bytes!(
            "../../../../assets/icons/reference-bar/png/zoom-todos.png"
        )),
        _ => None,
    }
}

fn raster(name: &str, side: u32, color: Color32, accents: bool) -> Option<egui::ColorImage> {
    let mut icon = image::load_from_memory_with_format(source(name)?, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let plain = [r, g, b];
    for pixel in icon.pixels_mut() {
        let [r, g, b, alpha] = pixel.0;
        let [r, g, b] = if accents {
            match (r >= 128, g >= 128, b >= 128) {
                (false, true, false) => [0x1e, 0x9e, 0x3c],
                (false, true, true) => [0x14, 0x9a, 0xbd],
                (true, false, false) => [0xcf, 0x59, 0x50],
                _ => plain,
            }
        } else {
            plain
        };
        pixel.0 = [r, g, b, alpha];
    }
    let pixels = image::imageops::resize(&icon, side, side, image::imageops::FilterType::Lanczos3);
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [side as usize; 2],
        pixels.as_raw(),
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
    let side = (rect.width() * ctx.pixels_per_point())
        .ceil()
        .clamp(8.0, 256.0) as u32;
    let accents = super::icons_cd::colored() && color == crate::theme::Tokens::icon();
    let key = egui::Id::new(("reference_bar_vector_v2", name, side, color, accents));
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
            for side in [16, 24, 48] {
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
