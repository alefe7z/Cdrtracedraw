# RELATÓRIO DE HANDOFF — Integração de quatro branches do Codex (17/12)

## 1. Metadados
- Data: 2026-12-17
- Agente: Claude
- Branch: `claude/dazzling-gauss-f5ilgt`
- Pedido do dono: "confira os updates de codex".
- Branches mescladas, cada uma com 1 commit de código:
  - `codex/area-fill`: o Preenchimento de área preenche ao pressionar e isola as paredes próximas antes de recortar a região.
  - `codex/bspline-input`: a B-Spline coloca cada ponto de controle ao pressionar; a prévia tracejada é cortada antes da tesselação.
  - `codex/color-precision`: as prévias do seletor de cor seguem o modelo de cor guardado; o estado de prova e o ao vivo ficam visíveis.
  - `codex/free-rotation`: no modo de giro, arrastar qualquer ponto da peça selecionada gira em vez de mover.
- Relatórios do Codex: `2026-12-17-area-fill.md`, `-bspline.md`, `-precisao-cores.md`, `-giro-livre.md`, `-publicacao.md`.

## 2. Alterações Executadas (Diff Lógico)
- Mesclagens: `area-fill`, `color-precision` e `free-rotation` entraram sem conflito.
- `bspline-input` teve conflito em `apps/tracedraw/src/pick_drag_tests.rs`, porque os dois lados acrescentaram testes no fim do arquivo. Mantive os dois:
  - `area_fill_on_press_stays_in_the_clicked_region_and_undoes_once`
  - os dois testes `bspline_*`
- Nenhuma mudança minha no código do Codex.

## 3. Decisões Técnicas e Invariantes
- Nenhum código novo usa rede.

## 4. Verificação e Evidências
- O Codex não tinha rodado a suíte completa em nenhuma das quatro.
- App, suíte completa após as quatro mesclagens: 5202 ok, 0 falhas, 89 ignorados.
- `tracedraw-core`, porque o `shaping.rs` mudou: 821 ok, 0 falhas.
- Não validado: uso manual na tela, Windows, latência real, e cores e prova no documento Visual 2 do dono.

## 5. Riscos, Pendências e Próxima Ação
- Efeitos apontados pelo Codex:
  - Preenchimento de área: começar um arraste já preenche.
  - B-Spline: o duplo clique pede mira mais precisa.
  - Giro: arrastar o corpo no modo de giro agora gira, em vez de mover.
  - Cores: os controles ocupam mais espaço vertical.
- Giro livre e precisão de cores estão PARCIAIS nos relatórios do Codex. Falta conferir o giro perto da margem (snap da página) e as cores no Visual 2.
