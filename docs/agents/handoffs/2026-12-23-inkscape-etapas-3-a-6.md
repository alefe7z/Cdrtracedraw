# RELATÓRIO DE HANDOFF — Funções do Inkscape, etapas 3 a 6

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** pincel de cor, efeitos de caminho editáveis, formatos, página web por fatias, criação de fontes e vista girada. Só acréscimos.
- **Branch:** `claude/dazzling-gauss-f5ilgt`

## 2. Alterações Executadas (Diff Lógico)

- **`object_brush.rs`:** pincel que muda os objetos sob a ponta (cor, claro/escuro, mover, juntar, crescer, girar, copiar, apagar e outros). Alt faz o contrário.
- **`crates/core/src/path_fx.rs`:** código puro dos efeitos de caminho saiu do app; `Effect::LivePath` em `live.rs`. Cinco efeitos novos: simplificar, suavizar pelos nós, intermediárias, nó e prolongar.
- **`ui/path_fx_dialog.rs`, `ui/effects_docker.rs`:** "Manter editável" (desligado de início) e valores no painel Efeitos.
- **`crates/io`:** `flat.rs` (XAML, FXG, Synfig, página canvas), `xcf.rs`, `slim_svg.rs` (SVG menor e SVGZ), `cgm.rs` e `fig.rs` (leitura), `font_file.rs` (TrueType e fonte SVG).
- **`web_page.rs`:** Arquivo > Exportar para > página web pelas fatias.
- **`font_maker.rs`, `ui/font_maker_dialog.rs`:** Texto > Fonte a partir de objetos.
- **`turned_view.rs`, `ui/mod.rs`, `vendor/egui` (`PointerState::map_positions`):** Exibir > Girar a visão.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Nenhum código do Inkscape copiado ou traduzido; origem dos formatos em `CLEANROOM.md`.
- Vista girada: `View` continua reta. As formas pintadas giram no fim e o ponteiro é convertido no começo. Com a vista reta nada disso roda. O que solta algo na página vindo de painel usa `App::page_at`.
- Formatos de exportação novos vão no fim de `EXPORT_FORMATS`: as configurações guardam o índice.
- Estado grande novo em `App` vai em `Box` (pilha dos testes).

## 4. Verificação e Evidências

- `cargo test -p tracedraw --lib` (completa): 5363 ok, 0 falhas, 90 ignorados.
- `--lib`: `tracedraw-core` 838 ok, `tracedraw-io` 425 ok, `tracedraw-cdr` 507 ok.
- A completa rodou antes de três retoques: faixa das réguas, texto do botão da vista e `more_formats_tests.rs`. Depois deles: `more_formats` 3, `turned` 34, `rulers` 9, `window_bars` 15, `tip_audit` 4, `i18n` 21 e `glyph` 17, sem falhas.
- Na tela (Xvfb, pt-BR): vista girada e espelhada, janelas "Tremer nós" e "Fonte a partir de objetos", pincel variando cores e tremor editável no objeto. O painel Efeitos foi conferido por teste, não na tela.
- Fora do programa: página canvas igual ao SVG no Chromium; `.sif` desenhado pelo Synfig; `.xcf` lido pelo ImageMagick; `.ttf` lido pelo `fc-scan`; XAML, FXG e SIF válidos no `xmllint`.
- `offline_check.sh`: nenhum socket de rede.

## 5. Riscos, Pendências e Próxima Ação

- Não testado no Windows, no GIMP nem em programas que abrem XAML e FXG.
- XAML, FXG e Synfig saem sem fotos, desfoques e filtros. CGM só no formato binário.
- Vista girada: réguas somem; a rolagem na borda e o zoom de ajustar contam a janela reta; cursores de redimensionar não giram.
- Fontes sem kerning e sem hinting.
- Textos novos em inglês em 22 idiomas (`# mt`).
- **Próxima ação:** o dono avaliar o ícone do pincel e o botão de canto da vista girada; `.exe` só quando ele pedir.
