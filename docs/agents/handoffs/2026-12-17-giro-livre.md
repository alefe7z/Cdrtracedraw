# RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Girar a seleção por uma posição arbitrária da peça mantendo o eixo escolhido.
- **Escopo Afetado:** CD Draw, seleção Pick e FreeformPick. Base 6f1af8377, branch local codex/free-rotation, commit f27d7e76c. Apenas o relatório foi compartilhado.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** apps/tracedraw/src/interaction.rs, App::grab_turn_point. **Ação:** MODIFICADO. **Mudança:** nós, pontos médios e quadrantes → mantém prioridade desses encaixes e aceita borda ou interior atingido por over_selection, inclusive sem encaixe em objetos.
- **Alvo:** apps/tracedraw/src/ui/cursors.rs. **Ação:** MODIFICADO. **Mudança:** comentário sobre nós → seleção. O cursor já usa grab_turn_point.
- **Alvo:** apps/tracedraw/src/pick_drag_tests.rs. **Ação:** MODIFICADO. **Mudança:** the_pointer_shows_what_a_press_would_do e a_node_dragged_in_rotate_mode_turns_the_selection_onto_a_line agora verificam o giro fora dos nós. Incluídos rotate_plain_edge_onto_guide e rotate_from_fill_without_object_snapping_and_undo.
- **Alvo:** docs/agents/handoffs/2026-12-17-giro-livre.md. **Ação:** CRIADO. **Mudança:** registro da implementação. Índice docs/agents/handoffs/README.md e log docs/agents/CONTEXT.md atualizados. docs/agents/STATUS.md regenerado pelo hook.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** reutilizar Drag::Rotate e snap_turn_grab preserva o raio e o histórico.
- **Alternativas descartadas:** usar toda a caixa delimitadora capturaria cliques no vazio.
- **Invariantes/Restrições:** PIVOT_PX = 8 em coordenadas de tela. Pivô e alças têm prioridade. O modo normal continua movendo.

### 4. Verificação e Evidências
- **Validado:** git diff --check. `cargo --config 'profile.dev.package."*".opt-level=0' test -j2 -p tracedraw --lib -- --test-threads=1 rotate rotation pivot turn_ cursor the_pointer_shows_what_a_press_would_do` → 76 passaram, 0 falharam. Na primeira execução com 75 testes, o destino (1,46) falhou. O teste isolado passou a usar pivô (25,10), destino (16,31) e snap.page = false.
- **Não validado:** uso manual, desempenho em documentos grandes e causa exata da divergência junto à margem. A checagem exploratória de rustfmt com edição 2024 mostrou diferenças. O projeto usa 2021.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** arrastar o corpo no modo de giro antes movia a seleção. Agora gira.
- **Pendências/Bloqueios:** código local. Verificar o caso junto à margem.
- **Próximo passo recomendado:** comparar a mesma pegada (46,19) com pivô (10,10) e destino (1,46), alternando apenas snap.page.
