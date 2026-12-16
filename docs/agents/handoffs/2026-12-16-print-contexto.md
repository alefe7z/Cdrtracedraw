# RELATÓRIO DE HANDOFF

### 1. Metadados

- **Status:** PARCIAL
- **Objetivo da Tarefa:** Implementar o menu contextual da prévia e aproximar a impressão por separações do fluxo de print-teste-corel.mp4.
- **Escopo Afetado:** CD Draw 0.61.0, prévia, diálogo de impressão, 24 idiomas e documentação. Base `0dc2ee01914ab26f319cfe4914f2ce9dd8a8c488`. Código publicado em [codex/print-preview-context](https://github.com/alefe7z/Cdrtracedraw/tree/28b4969237bd02fff7b81504b6a3ed60f14237d6), commit `28b4969237bd02fff7b81504b6a3ed60f14237d6`. Relatório em `claude/dazzling-gauss-f5ilgt`. Sem merge do código.

### 2. Alterações Executadas (Diff Lógico)

|Alvo|Ação|Mudança|
|---|---|---|
|apps/tracedraw/src/ui/print_preview.rs · SheetAction, SHEET_COMMANDS, sheet_shortcut, PrintPreview::sheet_menu, PrintPreview::go_to_sheet|CRIADO|Sem menu na folha → 11 ações com teclas e dois submenus. Lista completa no [inventário](2026-12-16-print-inventario.md).|
|apps/tracedraw/src/ui/print_preview.rs · show, sheet_view, sheets, PrintPreview|MODIFICADO|Botão direito na lupa reduzia zoom → abre menu. Shift + clique esquerdo reduz. Auto, cor, cinza e seleção de chapa usam apenas a vista. Ctrl+G navega por folha física. Ctrl+T usa export::print_sheet e Ctrl+P usa export::print.|
|apps/tracedraw/src/ui/print_dialog.rs · SCREENS, tab_separations, advanced_window, show|MODIFICADO|Tabela fixa 60,0 → frequência comum editável de 10 a 600 lpi, inclusão e ângulo de 0° a 180° por tinta. Novo preset 80 lpi no índice 7. Bloqueio de envio pelo diálogo pai durante a edição.|
|apps/tracedraw/src/ui/print_dialog.rs · apply_screens|CRIADO|OK transfere screens, screen_lpi, screen_angles, ex.excluded_plates, plates_off e ex.screen do rascunho. Cancelar e Escape descartam.|
|apps/tracedraw/src/ui/{print_dialog,print_preview}.rs · tests|MODIFICADO|Adicionados testes de eventos, modos, isolamento e confirmação da retícula.|
|apps/tracedraw/lang/*.toml (24 arquivos) · ppv.basics, layout, separations, prepress, go_to, full, auto_color, view_color, view_plates, print_now, tool_zoom sob ppv|MODIFICADO|Dez novas chaves e dica da lupa atualizada.|
|docs/behavior/printing.md|MODIFICADO|Instrução antiga da lupa → novos controles de prévia e retícula.|
|docs/agents/handoffs/2026-12-16-print-inventario.md e docs/agents/handoffs/2026-12-16-print-contexto.md|CRIADO|Inventário, arquitetura, instalação, roteiro Windows e este relatório.|
|docs/agents/CONTEXT.md, docs/agents/handoffs/README.md, docs/agents/STATUS.md|MODIFICADO|Reserva liberada, registro no log, índice e estado regenerado pelo hook.|

### 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem:** Manter Rust, egui/eframe 0.36.2 e kurbo 0.13.1 permite reutilizar geometria, imposição, histórico e saída PostScript.
- **Alternativas descartadas:** Outro canvas duplicaria o modelo. Alterar o trabalho ao visualizar uma tinta poderia excluir as outras na impressão.
- **Invariantes/Restrições:** Ctrl+T em Imprimir seleciona Página atual. Na prévia envia uma folha física com cópias e chapas configuradas e mantém a prévia. Preservar os índices 1–6 de SCREENS e os nomes internos das tintas. O submenu Visualizar separações e o destino de Ir para foram inferidos.

### 4. Verificação e Evidências

- **Validado:** `git diff --cached --check` passou. `cargo --config 'profile.dev.package."*".opt-level=0' test -j2 -p tracedraw --lib -- --test-threads=1 print every_language_covers each_plate_gets_its_halftone_screen` com CARGO_PROFILE_DEV_DEBUG=0 e CARGO_INCREMENTAL=0 resultou em 152 aprovados, 0 falhas, 3 ignorados e 5102 filtrados. Inclui escape_cancels_advanced_print_changes_only, advanced_print_screen_draft_is_isolated_until_applied e each_plate_gets_its_halftone_screen. `git ls-remote origin refs/heads/codex/print-preview-context` confirmou o SHA. `git merge-tree --write-tree 827d12c38 28b496923` gerou 50ac3eed42e70622019988aaf36c6fb63eb0b3d6 sem conflitos.
- **Compilação:** `cargo --config 'profile.dev.package."*".opt-level=0' build --locked -j2 -p tracedraw --bin tracedraw` gerou target/debug/tracedraw no Linux em 6 min 40 s. Saída 0 e 32 avisos da biblioteca tracedraw.
- **Verificações gerais com falhas:** `cargo fmt --all -- --check` indicou diferenças inclusive em vendor/eframe/src/native/app_bundle.rs. `cargo clippy -j2 -p tracedraw -- -D warnings` com a mesma configuração de perfil parou em 10 erros de tracedraw-core, incluindo crates/core/src/live/contour_cache.rs:135 e crates/core/src/bitmap_warp.rs:387. Esses arquivos não foram alterados.
- **Não validado:** Interface em sessão gráfica, execução no Windows, fila física RICOH, prova ICC, suíte integral e equivalência visual completa. Análise por amostragem, com 55 imagens distintas examinadas de 161 a 163,2 s. Sem leitura individual do vídeo inteiro.

### 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais:** Botão direito mudou na lupa. Uma folha pode gerar várias chapas. O driver pode ignorar a retícula PostScript.
- **Pendências/Bloqueios:** Integração, validação física e comparação do restante do editor. Tecnologias proprietárias de retícula, formatos de ponto alternativos, resolução do dispositivo e reordenação de chapas não foram implementados.
- **Próximo passo recomendado:** Conferir a revisão compartilhada, testar a integração de 28b496923 em branch de trabalho e executar o roteiro de aceitação do inventário com saída em PS antes de enviar à impressora.
