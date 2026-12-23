## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status** CONCLUÍDO
- **Objetivo da Tarefa** Preservar a sequência Ctrl+T, digitar a largura, Enter em seleções consecutivas e implementar o painel compacto Tamanho do objeto.
- **Escopo Afetado** CD Draw, editor egui. Base 46f7846ef. Branch publicada `codex/smart-size`, commit 6954f25cc, ponta remota 96550ff55 após atualização automática de `docs/agents/STATUS.md`. Somente documentação e captura na branch compartilhada `claude/dazzling-gauss-f5ilgt`.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo** `apps/tracedraw/src/ui/dialogs.rs`, `show`, ramo `Dialog::ObjectSize`. **Ação** REFATORADO. **Mudança** janela genérica → chamada a `smart_size::show`, preservando `object_size_dialog`, `object_size_live`, `object_size_ok` e `end_object_size_preview`.
- **Alvo** `apps/tracedraw/src/ui/mod.rs`. **Ação** MODIFICADO. **Mudança** registro de `mod smart_size;`.
- **Alvo** `apps/tracedraw/src/ui/smart_size.rs`. **Ação** CRIADO. **Mudança** `show`, `input`, `dimensions`, `extra` e `Panel::commit` implementam as abas Rápido, Precisão e Criativo, cotas editáveis, âncora 3×3, unidade, troca de dimensões, captura de medidas, restauração, escala percentual, cópias, favoritos e histórico das 12 últimas medidas. Prévia e cotas têm controles independentes.
- **Alvo** `apps/tracedraw/lang/{ar,bn,cs,de,en,eo,es,fr,hi,hu,id,it,ja,ko,lo,nl,pl,pt-BR,ru,tr,uk,vi,zh-CN,zh-TW}.toml`. **Ação** MODIFICADO. **Mudança** inclusão de `size.quick`, `size.live`, `size.pin` e `size.step`.
- **Alvo** `apps/tracedraw/src/help_shots.rs`. **Ação** CRIADO. **Mudança** teste manual `smart_size_shot` com duas elipses e caminho de saída em `SIZE_SHOT`.
- **Alvo** `docs/agents/handoffs/2026-12-16-tamanho-objeto.md` e `.png` de mesmo nome. **Ação** CRIADO. **Mudança** relatório e captura. **Alvo** `docs/agents/CONTEXT.md` e `docs/agents/handoffs/README.md`. **Ação** MODIFICADO. **Mudança** conclusão da reserva e registro no índice.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem** A edição direta mantém a largura selecionada ao abrir. O cadeado respeita `app.scale_locked`. A origem inicial vem de `app.object_origin`. O vídeo mostra 50 e redução centralizada. Enter é a confirmação por teclado testada, sem identificação física da tecla no vídeo.
- **Alternativas descartadas** Exigir clique no campo ou confirmação de cada dígito adicionaria ações ao fluxo repetido.
- **Invariantes/Restrições** Cancelar deve retirar a prévia. Agrupar cópias e alteração inicial em um desfazer. Manter o Ctrl+T da visualização de impressão independente.

### 4. Verificação e Evidências
- **Validado** `cargo test -j2 -p tracedraw --lib -- --test-threads=1 object_size smart_size every_language_covers` com profile.dev.package."*".opt-level=0, 8 aprovados e 0 falhas. O teste ignorado foi executado separadamente com `--ignored smart_size_shot`, 1 aprovado. Captura conferida em português. `repeated_width_then_enter_preserves_center_and_ratio` simulou 3 elipses de 90 × 79,022 mm, digitando 5 e depois 0 com Enter, resultando em 50 mm de largura, centro e proporção preservados. `git diff --cached --check` e rustfmt isolado do novo módulo passaram.
- **Não validado** Windows, DPI, latência com desenhos complexos, interação manual de todos os botões e igualdade pixel a pixel. Suíte completa não executada. `cargo fmt --all -- --check` aponta diferenças inclusive em `vendor/eframe/src/native/app_bundle.rs:23`.

![Captura do renderizador do aplicativo](2026-12-16-tamanho-objeto.png)

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais** A atualização ao vivo transforma a seleção a cada valor válido. Desative-a para aplicar só na confirmação. Favoritos e histórico ficam na sessão. A fixação mantém a janela aberta após OK.
- **Pendências/Bloqueios** Integração na branch compartilhada ainda pendente. Código disponível em [codex/smart-size](https://github.com/alefe7z/Cdrtracedraw/tree/codex/smart-size).
- **Próximo passo recomendado** Validar em Windows com objetos complexos, cadeado ligado e origem central, repetindo Ctrl+T, 50, Enter. Verificar que Escape restaura a geometria e que a impressão mantém seu próprio comando.
