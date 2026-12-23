## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** implementar Partir objetos com abertura e operações configuráveis por atalho.
- **Escopo Afetado:** aplicação Rust/egui em `apps/tracedraw`, branch publicada [codex/split-objects](https://github.com/alefe7z/Cdrtracedraw/tree/codex/split-objects), base `476162d9a`, commit `481abd13a`. Apenas este relatório e seus índices foram destinados à branch compartilhada.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** `apps/tracedraw/src/ui/split.rs`. **Ação:** CRIADO. **Mudança:** conceito V2 → `Spec`, `State`, `strips`, `divide`, `refresh`, `apply`, `panel`, `input`, `paint` e `action`. Corte ao meio, paralelo, grade, radial, livre por dois pontos e por curva selecionada por último. Deslocamento, ângulo, compensação, separação, seleção de partes, área, perímetro e repetição.
- **Alvo:** `apps/tracedraw/src/app.rs`. **Ação:** MODIFICADO. **Mudança:** 62 → 63 entradas em `DockerTab::ALL`, registro de `SplitObjects` em `MENU_GROUPS`, `key` e estado `App::split`.
- **Alvo:** `apps/tracedraw/src/ui/menus.rs`. **Ação:** MODIFICADO. **Mudança:** menu Objeto → submenu Partir objetos, comando `menu.split.open`, grupos de `GROUPS` e teste `split_objects_commands_are_bindable`.
- **Alvo:** `apps/tracedraw/src/ui/mod.rs`. **Ação:** MODIFICADO. **Mudança:** canvas → entrada e prévia da dock ativa.
- **Alvo:** `apps/tracedraw/src/ui/dockers.rs` e `apps/tracedraw/src/ui/dockers2.rs`. **Ação:** MODIFICADO. **Mudança:** registro do ícone e renderização do painel.
- **Alvo:** `apps/tracedraw/src/cut_tools.rs`. **Ação:** MODIFICADO. **Mudança:** `cuttable`, `cut_piece`, `replace_with` e `grid_cut_targets` privados → `pub(crate)`.
- **Alvo:** `apps/tracedraw/src/settings.rs`. **Ação:** MODIFICADO. **Mudança:** `Settings::split_preset` armazena uma predefinição opcional com valor inicial `None`.
- **Alvo:** `apps/tracedraw/src/help.rs`. **Ação:** MODIFICADO. **Mudança:** vínculo com `lines-shapes/shaping`.
- **Alvo:** `apps/tracedraw/lang/pt-BR.toml` e `apps/tracedraw/lang/en.toml`. **Ação:** MODIFICADO. **Mudança:** nomes dos comandos, controles e avisos em português e inglês.
- **Alvo:** `docs/agents/handoffs/2026-12-21-partir-implementacao.md`. **Ação:** CRIADO. **Mudança:** registro técnico da implementação. **Alvo:** `docs/agents/CONTEXT.md` e `docs/agents/handoffs/README.md`. **Ação:** MODIFICADO. **Mudança:** indexação e baixa da reserva.

- **Alvo:** `docs/agents/STATUS.md`. **Ação:** MODIFICADO. **Mudança:** atualização automática pelo hook do repositório.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** a prévia e a criação compartilham os contornos calculados por documento, revisão, página, seleção e parâmetros. `run_batch` agrupa as alterações em uma etapa. O corte rápido aplica diretamente. Os modos de configuração abrem o painel.
- **Alternativas descartadas:** prefixo `split.` falhou na coleta de comandos. `invoke::hit` exige `menu.`. Não foram atribuídas teclas padrão para evitar conflitos.
- **Invariantes/Restrições:** 2 a 64 divisões por eixo, grade com até 256 células. Linhas individuais no modo paralelo de larguras iguais. Proteção por projeção dos furos em cortes retos, sem essa proteção no radial e por curva. Afastamento move peças, compensação retira material. Cores temporárias da prévia não substituem o preenchimento. A curva de corte permanece no documento.

### 4. Verificação e Evidências
- **Validado:** `git diff --cached --check` e `rustfmt --edition 2021 --check apps/tracedraw/src/ui/split.rs`. `cargo test -j2 -p tracedraw --lib -- --test-threads=1 split_objects ui::split cut_tools window_panels_show the_dockers_menu shortcuts_of_the_users` com dependências em opt-level 0 passou 17/17. Mesmo binário com `--test-threads=1 ui::menus::tests` passou 28/28 em 321,76 s, inclusive execução de todos os itens. 41 testes distintos. Cadastro dos 54 comandos, evento Alt+Shift+K temporário para corte vertical, abertura do painel, grade, área líquida, folga, curvas, expressões e desfazer. `cargo test -j2 --workspace --offline` interrompido na compilação com 345 MB livres.
- **Não validado:** sessão gráfica real, comparação visual a 4×, reinício com predefinição salva, desempenho em arquivos complexos, suíte completa do workspace e tolerância industrial.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** o cálculo de área usa busca numérica antes da compensação. Interseções usam a tolerância do motor vetorial. Resultados são curvas independentes. Em seleções múltiplas a prévia numérica de uma parte usa o primeiro alvo.
- **Pendências/Bloqueios:** sem vínculo paramétrico após aplicar. O modo livre usa dois cliques. A prévia usa contornos e letras, com uma alça ativa por vez. A configuração salva é única. Código publicado em branch separada.
- **Próximo passo recomendado:** abrir Objeto > Partir objetos > Abrir painel Partir objetos. Em Personalização > Comandos > Teclas de atalho, atribuir teclas à abertura e ao corte vertical. Conferir uma placa de 240 mm em Paralelo com quatro partes, cotas 60/120/180 mm, trava e folga de furos. Repetir com contornos complexos e desfazer.

#### Comandos disponíveis por grupo

- Abertura via `menu.split.open`.
- `menu.split.mode` → `menu.split.half`, `menu.split.parallel`, `menu.split.grid`, `menu.split.radial`, `menu.split.free`, `menu.split.curve`
- `menu.split.quick` → `menu.split.left`, `menu.split.right`, `menu.split.up`, `menu.split.down`, `menu.split.vertical`, `menu.split.horizontal`, `menu.split.diag`, `menu.split.back`
- `menu.split.distribution` → `menu.split.equal`, `menu.split.area`, `menu.split.step`, `menu.split.percent`, `menu.split.progress`, `menu.split.symmetric`, `menu.split.custom`
- `menu.split.fields` → `menu.split.count`, `menu.split.rows`, `menu.split.angle`, `menu.split.offset`, `menu.split.measure`, `menu.split.kerf`, `menu.split.gap`, `menu.split.expression`
- `menu.split.origin` → `menu.split.fromleft`, `menu.split.fromright`, `menu.split.fromtop`, `menu.split.frombottom`
- `menu.split.result` → `menu.split.all`, `menu.split.invert`, `menu.split.prev`, `menu.split.next`, `menu.split.toggle`
- `menu.split.options` → `menu.split.snap`, `menu.split.keep`, `menu.split.live`
- `menu.split.execute` → `menu.split.save`, `menu.split.load`, `menu.split.reset`, `menu.split.apply`, `menu.split.repeat`
- `menu.split.lines` → `menu.split.previous_line`, `menu.split.next_line`, `menu.split.lock_line`, `menu.split.position`, `menu.split.clear_lines`, `menu.split.protect`, `menu.split.clearance`

## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** CONCLUÍDO para publicação.
- **Objetivo da Tarefa:** publicar a implementação de Partir objetos e atualizar o relatório.
- **Escopo Afetado:** alefe7z/Cdrtracedraw, branches `codex/split-objects` e `claude/dazzling-gauss-f5ilgt`.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** `refs/heads/codex/split-objects`. **Ação:** CRIADO. **Mudança:** commit local → [481abd13a no GitHub](https://github.com/alefe7z/Cdrtracedraw/commit/481abd13a5db22f321b3de2f46aadcdb2b47d27a).
- **Alvo:** `docs/agents/handoffs/2026-12-21-partir-implementacao.md`, `docs/agents/handoffs/README.md` e `docs/agents/CONTEXT.md`. **Ação:** MODIFICADO. **Mudança:** local → publicado.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** manter o commit testado intacto e disponível para revisão.
- **Alternativas descartadas:** integração direta na branch principal, fora do pedido.
- **Invariantes/Restrições:** manter as chaves de comando listadas acima.

### 4. Verificação e Evidências
- **Validado:** `git diff HEAD^ HEAD --check`, `git push -u origin codex/split-objects` e `git ls-remote origin refs/heads/codex/split-objects` confirmaram a publicação do commit 481abd13a5db22f321b3de2f46aadcdb2b47d27a.
- **Não validado:** testes anteriores não repetidos nesta publicação.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** N/A.
- **Pendências/Bloqueios:** validação visual e suíte completa permanecem pendentes.
- **Próximo passo recomendado:** testar a branch publicada antes de integrar.
