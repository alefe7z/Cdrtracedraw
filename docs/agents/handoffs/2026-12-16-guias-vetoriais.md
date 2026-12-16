## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status** CONCLUÍDO
- **Objetivo da Tarefa** Gerar linhas vetoriais independentes a partir dos oito padrões de Ferramentas > Inserir guias e réguas, preservando guias nativas.
- **Escopo Afetado** [codex/vector-guides](https://github.com/alefe7z/Cdrtracedraw/tree/codex/vector-guides), base 99c5a24aa, código ea34a7376. Documentação em claude/dazzling-gauss-f5ilgt.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo** `apps/tracedraw/src/guides.rs`, `ObjectGuides::segments`. **Ação** CRIADO. **Mudança** padrões de guias infinitas → pares de pontos limitados pela caixa da seleção, sem segmentos nulos ou repetidos dentro do padrão.
- **Alvo** `apps/tracedraw/src/guides.rs`, `App::can_insert_object_guides`, `App::insert_object_guides` e `object_guides_tests`. **Ação** MODIFICADO. **Mudança** saída fixa → guias, vetores ou ambos. Cada segmento é um ShapeKind::Path aberto sem preenchimento com Stroke RGB(255,0,0) de 0,0762 mm. A elipse continua com a cor das guias. Testes de vetores e modo misto adicionados.
- **Alvo** `apps/tracedraw/src/ui/menus.rs`, `tools_menu` e `sub_row_dynamic`. **Ação** MODIFICADO. **Mudança** oito ações → mesmas ações com duas caixas e amostras de linha. CloseOnClickOutside no submenu para permitir ajustar as opções antes da escolha.
- **Alvo** `apps/tracedraw/src/settings.rs`, `Settings` e `Default`. **Ação** MODIFICADO. **Mudança** inclusão de object_guide_lines=true e object_vector_lines=false com defaults serde.
- **Alvo** `apps/tracedraw/lang/{ar,bn,cs,de,en,eo,es,fr,hi,hu,id,it,ja,ko,lo,nl,pl,pt-BR,ru,tr,uk,vi,zh-CN,zh-TW}.toml`. **Ação** MODIFICADO. **Mudança** inclusão das chaves menu.tools.generate_as, menu.tools.native_guides e menu.tools.vector_lines.
- **Alvo** `docs/agents/handoffs/2026-12-16-guias-vetoriais.md` e `.png`. **Ação** CRIADO. **Mudança** relatório e rascunho conceitual. **Alvo** `docs/agents/handoffs/README.md` e `docs/agents/CONTEXT.md`. **Ação** MODIFICADO. **Mudança** índice e encerramento da reserva.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem** No vídeo linhasguiasgeradas.mp4 em 8,57 s a cruz atravessa o verde. Em 17,14 s a forma está deslocada em relação às marcas. Por isso os vetores são independentes, colocados na camada ativa e a seleção original é mantida.
- **Alternativas descartadas** Uma única curva composta dificultaria a edição de segmentos individuais. Diagonais vetoriais fixas em 45° não passariam pelos quatro cantos de caixas retangulares.
- **Invariantes/Restrições** As guias nativas conservam 45° e 135°. Uma única elipse por execução circular, inclusive em modo combinado. Preservar o lote único de desfazer e a caixa conjunta na multisseleção.

### 4. Verificação e Evidências
- **Validado** `cargo test -j2 -p tracedraw --lib -- --test-threads=1 object_guides_tests every_language_covers` com profile.dev.package."*".opt-level=0 passou em 7 testes. No mesmo binário, filtro `guides::` passou em 50 testes incluindo os 6 de padrões, e `ui::menus::` passou em 37 testes. Zero falhas. `git diff --cached --check` passou.
- **Não validado** Interface interativa no Windows, persistência após reiniciar, impressão, exportação e suíte completa.

![Rascunho conceitual, sem captura do aplicativo](2026-12-16-guias-vetoriais.png)

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais** Vetores entram no desenho e podem aparecer na saída impressa. Repetir a ação cria novos vetores. Em caixas não quadradas, as diagonais nativas e vetoriais têm inclinações diferentes.
- **Pendências/Bloqueios** Integração da branch e validação manual.
- **Próximo passo recomendado** Testar no Windows os três modos com uma seleção retangular preenchida, deslocar a seleção, editar cada segmento e conferir Ctrl+Z antes de integrar.
