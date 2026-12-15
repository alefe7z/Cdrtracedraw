# RELATÓRIO DE HANDOFF — Guias puxadas da régua com as guias ocultas

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** corrigir o problema relatado pelo dono em vídeo: guias puxadas da régua (unidade em quilômetros) não apareciam.
- **Escopo:** `apps/tracedraw/src/guides.rs`, `apps/tracedraw/src/canvas.rs`.
- **Branch:** `claude/dazzling-gauss-f5ilgt`
- **Revisão base:** 540b586f7

## 2. Alterações Executadas (Diff Lógico)

- `App::finish_guide_drag` (`guides.rs`) — MODIFICADO: antes, com as guias ocultas, a guia era criada e selecionada mas não aparecia. Agora, ao soltar, as guias ficam visíveis: `show_guides` e o olho do conjunto editado (`set_guides_shown`).
- `draw_new_guide` (`canvas.rs`) — CRIADO: a prévia da guia sendo puxada aparece sempre. Antes, `draw_guides` saía cedo com as guias desligadas e não desenhava a prévia.
- Teste `a_ruler_guideline_shows_hidden_guidelines` — CRIADO.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Diagnóstico pelo vídeo** (quadro em 1280×730): após soltar, a barra mostra "Vertical x: 0.001 km", logo a guia existe, mas nada é desenhado nem durante o arraste. Isso só acontece com `show_guides` desligado ou com o olho do conjunto fechado. Com as guias visíveis, o mesmo arraste em quilômetros funciona no Xvfb.
- **Unidade não é a causa:** não tem relação com as unidades novas. Quilômetros já existiam.
- **Desfazer:** abrir o olho do conjunto é um passo de desfazer próprio (`SetGuidesShown`), como já era no painel Objetos.

## 4. Verificação e Evidências

- `cargo test -p tracedraw --lib -- guide ruler`: 130 ok.
- **Xvfb, guias visíveis, quilômetros:** a prévia tracejada aparece e a guia fica após soltar.
- **Não validado:** o arquivo do dono ("adidas…"), nem o menu Exibir > Guias no programa aberto. O caso foi coberto pelo teste.

## 5. Riscos, Pendências e Próxima Ação

- **Observação:** em quilômetros, o campo de posição da guia mostra só 3 casas ("0.0 km" para 20 cm), por causa da precisão dos campos. É o mesmo limite das unidades grandes.
- **Próxima ação:** o dono testar no próprio arquivo. Se ainda falhar, enviar o arquivo.
