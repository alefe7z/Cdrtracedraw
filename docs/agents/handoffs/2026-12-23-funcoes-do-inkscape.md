# RELATÓRIO DE HANDOFF — Funções do Inkscape 1.4.4, etapa 1

## 1. Metadados

- **Status:** CONCLUÍDO (etapa 1)
- **Objetivo:** acrescentar ao CD Draw o que o Inkscape 1.4.4 tem e ele não tinha, sem mudar nada do que já existe (pedido do dono em 2026-12-23).
- **Referência:** código da etiqueta `INKSCAPE_1_4_4` (`dcaf3e7d9`) e das extensões, do GitLab do projeto; usado para listar funções e tirar as fontes. Não está no repositório.
- **Branch:** `claude/dazzling-gauss-f5ilgt`

## 2. Alterações Executadas (Diff Lógico)

- **`shape_gen_tech.rs`:** 6 geradores no Gerador de formas: engrenagens, poliedros, esfera de linhas, caixa dobrável, grades, capa de livro.
- **`path_fx.rs`, `ui/path_fx_dialog.rs`, `dialog_preview.rs`:** Efeitos > Efeitos de caminho (15), Efeitos > Cores rápidas (14), 8 comandos de arrumação em Objeto > Alinhar e distribuir; Texto > maiúsculas ao acaso e Braille.
- **`single_line.rs`, `assets/fonts/single-line/`:** Texto de traço único, 7 fontes.
- **`zoom_trail.rs`:** Exibir > Zoom anterior e Próximo zoom.
- **`ui/menus.rs`, `ui/dialogs.rs`, `help.rs`, `i18n.rs`, `app.rs`, `lib.rs`:** ligações. **`lang/*.toml`:** chaves novas nos 24 idiomas.
- **Documentos:** `docs/behavior/path-effects.md`, `shape-generator.md`, `docs/features.md`, `ATTRIBUTION.md`.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- O dono autorizou mudar a licença se fosse necessário. Não foi: nenhum código do Inkscape (GPL) foi copiado ou portado; a licença continua MIT OR Apache-2.0. As fontes têm licenças próprias (OFL e Hershey) que permitem o uso.
- Itens novos não têm letra de acesso (`access::without`), para as letras antigas não mudarem.
- `ShapeGenSettings.tech` é `Box` (limite de pilha de `App`).

## 4. Verificação e Evidências

- Testes ligados (`path_fx`, `single_line`, `shape_gen`, `i18n`, `tip_audit`, `keynav`, `dialogs`, `ui::menus`): 235 ok, 0 falhas.
- Na tela (Xvfb, pt-BR): fractalizar e régua com prévia e resultado, texto de traço único, menu Efeitos, os 6 geradores no painel, Zoom anterior e próximo, Braille, remover sobreposições, distribuir em círculo e numerar nós.
- Raio automático de Distribuir em círculo corrigido (os cantos encostavam) depois de visto na tela; teste novo; `path_fx` 14 ok.
- `cargo test -p tracedraw --lib` (bateria completa, código final): 5348 ok, 0 falhas, 90 ignorados.
- `scripts/linux/offline_check.sh`: desenha, continua aberto, nenhum socket de rede (rodado antes de Zoom anterior e próximo).

## 5. Riscos, Pendências e Próxima Ação

- O Braille usa uma fonte do sistema que tenha os sinais; sem nenhuma, não aparece.
- Não testado no Windows. Não vistos na tela, só em testes: as demais arrumações, as cores rápidas e os demais efeitos de caminho.
- Textos novos em inglês nos 22 idiomas que não são inglês nem português (`# mt`).
- **Já existiam no CD Draw (não repetidos):** entre outros, espirógrafo, L-system, árvore, gráficos de função, Voronoi, nó celta, QR e Data Matrix, calendário, envelope, perspectiva, mistura, sombra longa, deformações ao vivo, spray, atrair e repelir nós, construtor de formas, conectores, trocar cor de preenchimento e contorno.
- **Ainda faltam:** girar e espelhar a vista da folha; galeria de filtros prontos; ferramenta de pintar cor com pincel (Tweak); exportar HTML5 canvas, XAML, FXG, Synfig, XCF e SVG otimizado; importar CGM e XFIG; fatias para web; criação de fontes SVG; efeitos de caminho novos em modo editável (hoje são aplicados de vez). Não serve a um programa offline sem navegador: JessyInk e JavaScript para web.
- **Próxima ação:** etapa 2 com a lista acima, na ordem que o dono escolher. Instalador só sob ordem.
