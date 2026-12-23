## RELATÓRIO DE HANDOFF
### 1. Metadados
- **Status:** PARCIAL em relação às duas pranchas.
- **Objetivo da Tarefa:** reorganizar os recursos de animação disponíveis seguindo o conceito visual.
- **Escopo Afetado:** codex/animation-rig, base 2e1475b4f, código 8b09094a5.
### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** `apps/tracedraw/src/ui/motion.rs`. **Ação:** MODIFICADO. **Mudança:** janela única → ruler inferior, inspector lateral ou flutuante, preview central, graph e mechanics. Três novos comandos menu.anim.keys, menu.anim.curves e menu.anim.rig.
- **Alvo:** `apps/tracedraw/src/ui/mod.rs`. **Ação:** MODIFICADO. **Mudança:** chamada de window → workspace antes da área central e preview durante a exibição.
- **Alvo:** `apps/tracedraw/src/help_shots.rs`. **Ação:** MODIFICADO. **Mudança:** motion_shots_in_portuguese captura a tela inteira em 1500 × 940.
- **Alvo:** `apps/tracedraw/lang/en.toml` e `apps/tracedraw/lang/pt-BR.toml`. **Ação:** MODIFICADO. **Mudança:** 28 chaves por idioma.
- **Alvo:** `docs/agents/handoffs/2026-12-23-animacao-ui.md` e PNGs de mesmo prefixo com sufixos -motor, -gear e -menu. **Ação:** CRIADO. **Mudança:** relatório e capturas. **Alvo:** `docs/agents/handoffs/README.md` e `docs/agents/STATUS.md`. **Ação:** MODIFICADO. **Mudança:** índice e status automático.
### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** liberar espaço para as trilhas e separar configuração, tempo e reprodução.
- **Alternativas descartadas:** reproduzir controles de recursos sem motor funcional.
- **Invariantes/Restrições:** desativar Prévia para editar a página. Pose.handles usa ordenadas normalizadas e abscissas fixas em 1/3 e 2/3. O padrão serde mantém a interpolação de arquivos anteriores.
### 4. Verificação e Evidências
- **Validado:** MOTION_SHOTS apontando para pasta existente, `cargo test -p tracedraw --lib -j2 -- --test-threads=1 --include-ignored motion_preview_shot ui::motion the_menu_bar_lists_fifteen_menus_in_order`, dependências opt-level 0, 9 aprovados e 0 falhas. git diff --cached --check e rustfmt --edition 2021 --check apps/tracedraw/src/ui/motion.rs sem erros.
- **Não validado:** sessão Windows, escala de tela e suíte completa. O menu foi desenhado em janela de teste.
### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** custo de renderizar a prévia a 1080 px. O diagrama lateral é esquemático.
- **Pendências/Bloqueios:** sem paridade integral das pranchas. Faltam rig orgânico, morphing, câmeras, cenas, biblioteca e saídas além de GIF. A prévia central não aceita edição direta dos vetores.
- **Próximo passo recomendado:** verificar arraste das alças, redimensionamento e troca de modo em telas compactas antes de integrar.

![Quadros-chave](2026-12-23-animacao-ui-motor.png)
![Mecânica](2026-12-23-animacao-ui-gear.png)
![Menu](2026-12-23-animacao-ui-menu.png)
