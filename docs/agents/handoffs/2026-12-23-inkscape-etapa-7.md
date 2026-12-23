# RELATÓRIO DE HANDOFF — Funções do Inkscape, etapa 7

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** as 11 funções do Inkscape 1.4.4 que faltavam. Só acréscimos.
- **Branch:** `claude/dazzling-gauss-f5ilgt`

## 2. Alterações Executadas (Diff Lógico)

- **`perspective_box.rs`:** ferramenta Caixa em perspectiva, no grupo do Polígono.
- **`crates/core/src/spiro.rs`, `path_fx.rs`:** curva Spiro, pontos de bordado e fractal da própria curva, nos efeitos de caminho.
- **`pixel_vector.rs`, `ui/pixel_vector_dialog.rs`:** Bitmaps > Vetorizar > Pixel art em curvas.
- **`shape_gen_tech.rs`:** triângulo por medidas no Gerador de formas.
- **`ui/vary_values.rs`:** Objeto > Transformações > Variar valores (12 valores).
- **`ui/svg_code.rs`:** Objeto > Código do objeto (SVG).
- **`sight.rs`:** Exibir > Daltonismo, só na janela de desenho.
- **`crates/io/src/visio.rs`, `visio_bin.rs`, `wpg.rs`:** abrir e importar VSD, VSDX, VDX e WPG.
- **`crates/io/src/flat_more.rs`:** exportar ODG, POV-Ray e PSTricks (`.tex`).
- Ajuda em inglês e português; páginas em `docs/behavior/`.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Nenhum código do Inkscape, libvisio ou libwpg copiado; origem em `CLEANROOM.md`.
- A caixa é um grupo comum de seis curvas: nada extra é gravado; `PageBox::read` a reconhece pelos cantos.
- Objeto novo ao lado de um membro de grupo usa `PlaceBeside`; `OrderRelative` falha dentro de grupos.
- Ajuda traduzida exige as mesmas âncoras do inglês em todos os idiomas: assunto novo em página já traduzida vai em página própria.
- Formatos de exportação novos ficam no fim de `EXPORT_FORMATS`.

## 4. Verificação e Evidências

- `cargo test -p tracedraw --lib` (completa): 5381 ok, 0 falhas, 90 ignorados.
- `--lib`: `tracedraw-core` 843 ok, `tracedraw-io` 440 ok, `tracedraw-cdr` 507 ok.
- A completa começou antes de duas correções. Depois delas passaram: `pixel_vector` 4, `more_formats` 4, `help::tests` 6, `glyph` 17 e a suíte do `tracedraw-io`.
- Na tela (Xvfb, pt-BR): caixa criada e canto arrastado, pixel art, Variar valores, daltonismo, janela do código, triângulo, arquivos VSD, VSDX e WPG.
- ODG no LibreOffice, `.pov` no POV-Ray e `.tex` no LaTeX conferem com o SVG.
- `offline_check.sh`: nenhum socket de rede.

## 5. Riscos, Pendências e Próxima Ação

- Não testado no Windows nem no Visio.
- VSD anterior à versão 6 não abre (dá aviso). Temas do VSDX: só as cores.
- POV-Ray e PSTricks saem sem fotos. A transparência do PSTricks não foi confirmada: o Ghostscript usado a mostra opaca, também num arquivo mínimo feito à mão.
- Textos novos em inglês em 22 idiomas (`# mt`).
- Fora de propósito: apresentações JessyInk, JavaScript de página e galeria on-line de extensões.
- **Próxima ação:** o dono avaliar o ícone e a cor inicial da caixa; `.exe` só quando ele pedir.
