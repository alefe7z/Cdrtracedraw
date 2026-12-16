> **Substituído.** Não integrar 694d91b35. Ver [menus principais](2026-12-16-barra.md).

## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Adicionar Studio e Módulos e Animação ao menu Ferramentas e mostrar a disposição.
- **Escopo Afetado:** branch local `codex/tools-studio-animation`, base a28f77e68, commit 694d91b35468b38bbadfdc6ffaf069e8e870dbbb. Somente documentação publicada.

![Prévia ilustrativa em HTML, sem captura nativa](2026-12-16-ferramentas.png)

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** `apps/tracedraw/src/ui/menus.rs`, função `tools_menu`
  - **Ação:** MODIFICADO
  - **Mudança:** Fluxo de trabalho → dois submenus separados por divisórias do restante do menu antes de Inserir guias e réguas.
- **Alvo:** `apps/tracedraw/lang/{ar,bn,cs,de,en,eo,es,fr,hi,hu,id,it,ja,ko,lo,nl,pl,pt-BR,ru,tr,uk,vi,zh-CN,zh-TW}.toml`
  - **Ação:** MODIFICADO
  - **Mudança:** Adicionadas as chaves menu.tools.studio_modules, menu.tools.animation e menu.tools.no_commands.
- **Alvo:** `docs/agents/handoffs/2026-12-16-ferramentas.md` e `docs/agents/handoffs/2026-12-16-ferramentas.png`
  - **Ação:** CRIADO
  - **Mudança:** Registro e prévia do menu.
- **Alvo:** `docs/agents/CONTEXT.md`, `docs/agents/STATUS.md`, `docs/agents/handoffs/README.md`
  - **Ação:** MODIFICADO
  - **Mudança:** Registro no log e índice, STATUS gerado pelo hook.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** sub() preserva a navegação padrão. ui.weak mostra “Nenhum comando disponível”.
- **Alternativas descartadas:** Ações fictícias gerariam atalhos sem função.
- **Invariantes/Restrições:** O aviso é omitido durante invoke::active().

### 4. Verificação e Evidências
- **Validado:** git diff --cached --check e rustfmt --edition 2021 --config skip_children=true --emit stdout em menus.rs retornaram 0. Script Python conferiu ordem e uma ocorrência por chave em cada um dos 24 idiomas. Inspeção da prévia HTML no Chromium.
- **Não validado:** Compilação e navegação no aplicativo.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** Menu mais alto em telas pequenas.
- **Pendências/Bloqueios:** Código local. Nenhum comando interno solicitado.
- **Próximo passo recomendado:** Compilar e verificar os dois submenus no Windows e a ausência do aviso no editor de atalhos.
