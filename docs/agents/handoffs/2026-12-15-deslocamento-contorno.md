## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Alternar livremente entre contorno interno e externo no mesmo arraste e aceitar distância por etapa ou total.
- **Escopo Afetado:** CD Draw, branch local `codex/contour-offset`, base `0d9747fc88e6fc78490c4039324a3fc90cbb67d1`, commit `fc65af77156ad4ee4120b94f573fe682262f5f14`. Apenas o relatório e os registros de coordenação estão publicados nesta etapa.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** `apps/tracedraw/src/contour_tool.rs` · `App::contour_input`, `ContourHandles::dragged` e `App::contour_handle_at`
  - **Ação:** MODIFICADO
  - **Mudança:** Distância radial e prioridade fixa das etapas → medição pela borda de vetores fechados nos modos Inside/Outside, escolha da alça mais próxima e confirmação na soltura.
- **Alvo:** `apps/tracedraw/src/contour_tool.rs` · `ContourPreview`, `App::free_contour_at`, `App::preview_contour`, `App::commit_contour_preview`, `App::cancel_contour_preview`, `ContourSettings::{total_mm,set_total_mm}`, `ContourHandles::step_grip`
  - **Ação:** CRIADO
  - **Mudança:** Escrita durante o gesto → estado temporário com caminhos calculados pelo motor, conversão total/etapas e alça separada quando há sobreposição.
- **Alvo:** `apps/tracedraw/src/app.rs` · `App`, `App::set_tool`
  - **Ação:** MODIFICADO
  - **Mudança:** Alça com indicador de edição → alça e prévia temporária independente, limpa ao trocar de ferramenta.
- **Alvo:** `apps/tracedraw/src/canvas.rs` · `draw_contour_handles`
  - **Ação:** MODIFICADO
  - **Mudança:** Linha com quadrado branco → limite azul durante o gesto, losango, seta quando há espaço, quadrado na cor final e distância na unidade do documento.
- **Alvo:** `apps/tracedraw/src/ui/contour_bar.rs` · `contour_controls_in`
  - **Ação:** MODIFICADO
  - **Mudança:** Deslocamento por etapa → leitura da prévia e campo adicional Total com mais de uma etapa, exceto Até o centro. Enter e Aplicar já existiam. Contornos existentes seguem a edição ao vivo.

- **Alvo:** `docs/agents/handoffs/2026-12-15-deslocamento-contorno.md`
  - **Ação:** CRIADO
  - **Mudança:** Sem registro → relatório de implementação e validação.
- **Alvo:** `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md`
  - **Ação:** MODIFICADO
  - **Mudança:** Reserva de tarefa → registro no log e no índice, com STATUS atualizado pelo hook.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** A distância ao caminho e a regra de preenchimento determinam o lado, inclusive ao sair pela borda oposta. Uma etapa de referência evita calcular todas as faixas na prévia.
- **Alternativas descartadas:** Usar apenas a distância ao centro para vetores fechados faria o resultado depender de onde o arraste começou.
- **Invariantes/Restrições:** Preservar Effect::Contour, 1–999 etapas, 0,001–1000 mm por etapa, Shift para ajuste fino e encaixe em objetos vizinhos sem Shift. Grupos, bitmaps e caminhos abertos mantêm cálculo alternativo. Até o centro representa o espaçamento. Esc cancela a prévia no manipulador da ferramenta.

### 4. Verificação e Evidências
- **Validado:** `git diff --cached --check` sem erros. `cargo --config 'profile.dev.package."*".opt-level=0' test -j2 -p tracedraw --lib -- --test-threads=1 contour every_language_covers` com CARGO_PROFILE_DEV_DEBUG=0 e CARGO_INCREMENTAL=0. 31 passaram, 0 falharam, 1 ignorado (pick_drag_tests::frame_times_of_a_contour_drag), 5208 filtrados. Passaram contour_free_motion_crosses_both_sides_repeatedly, contour_one_step_square_is_accessible_and_crosses_the_edge, contour_preview_is_transient_and_commits_once e enter_in_a_box_of_the_panel_applies_the_contour. A conversão 7,5 / 3 foi testada em código. A digitação no novo campo Total não foi simulada.
- **Não validado:** Sessão manual no Windows, latência em arquivos grandes e equivalência visual em efeitos combinados.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** A guia continua horizontal à direita. A prévia simplificada pode diferir da composição final com outros efeitos. O campo Total ocupa largura adicional na barra.
- **Pendências/Bloqueios:** Publicação do código depende de pedido específico. Não há instalador nesta entrega.
- **Próximo passo recomendado:** Em um retângulo de 20 × 20 mm, arrastar para fora, para dentro e para fora pela outra borda sem soltar. Conferir Esc, soltura, Ctrl+Z, três etapas com Total de 7,5 mm e a alça de etapa única em zoom baixo.
