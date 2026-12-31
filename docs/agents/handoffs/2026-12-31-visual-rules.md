# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** CONCLUÍDO
- **Objetivo da Tarefa** Criar ligaturas, conjuntos estilísticos e substituições contextuais sem programação e ajustar âncoras por componente.
- **Escopo Afetado** CD Draw → Hub de tipografia → Criar fonte → Regras OpenType. Branch `codex/typography-hub`, base `d12e126d5`.

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/typography/studio/rules.rs` | CRIADO | `Rule`, `Editor::show`, `layout` e `readable` implementam adição, teste, edição, exclusão e validação de regras estruturadas e identificam o número e a direção dos componentes. |
| `apps/tracedraw/src/ui/typography/studio.rs` | MODIFICADO | `Project.substitutions` guarda regras no .cdfont e admite projetos anteriores sem o campo. `panel` fornece a divisão em componentes ao editor do glifo de destino. |
| `apps/tracedraw/src/ui/typography/studio/workbench.rs` | MODIFICADO | `Desk` e `show` incorporam o painel Regras OpenType e a seleção de conjunto na prévia. |
| `apps/tracedraw/src/ui/typography/studio/live.rs` | MODIFICADO | `controls`, `position` e `handle` permitem até 12 pares de âncoras, mantendo as formas lam-alef. `Preview::styles` permite comparar a fonte padrão com um conjunto ss01 a ss20. |
| `apps/tracedraw/src/ui/typography/studio/board.rs` | MODIFICADO | `detail` e `canvas` recebem o ponto ativo e a ordem dos componentes. |
| `apps/tracedraw/src/ui/typography.rs` | MODIFICADO | `compose_with_style` ativa o conjunto escolhido em Rustybuzz. `compose` preserva a composição padrão. |
| `apps/tracedraw/lang/en.toml`, `apps/tracedraw/lang/pt-BR.toml` | MODIFICADO | 20 entradas rules.* por idioma. |
| `scripts/typography/build_family.py` | MODIFICADO | `visual_features` traduz as regras para GSUB, com verificação de tags e nomes obtidos do cmap. `automatic_layout` grava GPOS por componente. `studio` exclui regras da extração de pontos. |
| `scripts/typography/test_visual_rules.py` | CRIADO | Testes de composição, exportação, 12 componentes e rejeição de entradas inválidas. |
| `scripts/typography/Matriz-Rules.cdfont` | CRIADO | [Projeto de demonstração](../../../scripts/typography/Matriz-Rules.cdfont) sobre Matriz.cdfont (CC0 1.0) com seta, zero cortado U+E001 e multiplicação. `test_sample_project` confirmou via HarfBuzz que a entrada `2x4 -> 0 3x4` vira `2×4 → 0 3x4` e ss01 troca o zero. |
| `apps/tracedraw/src/help_shots.rs` | MODIFICADO | `typography_shot` gera rules.png com exemplos AE e ae da Selawik. |
| `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md` | MODIFICADO | Contexto, índice e atualização automática. |
| `docs/agents/handoffs/2026-12-31-visual-rules.md` | CRIADO | Registro desta entrega. |
| `docs/agents/handoffs/2026-12-31-visual-rules.png` | CRIADO | [Captura do editor com as ligaturas AE e ae](2026-12-31-visual-rules.png). |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** Cada regra registra tag, left, src, right, dest e rtl. Os caracteres apontam para desenhos existentes, inclusive os de uso privado. Adicionar e testar carrega a entrada na prévia OpenType. O usuário compara um conjunto estilístico por vez com o padrão.
- **Alternativas descartadas** Não sobrescrever o texto .fea, liga e salt manuais. Os campos antigos continuam no Studio. Não concatenar código arbitrário a partir das caixas de texto.
- **Invariantes/Restrições** Até 512 regras visuais. liga aceita 2–12 caracteres para um destino. ss01–ss20 substituem um caractere por outro. calt substitui um caractere exigindo contexto antes, depois ou ambos com até 12 caracteres de cada lado. As regras mais longas vêm primeiro em cada grupo visual. U+FEF5–U+FEFC ficam reservados às ligaturas árabes já atendidas pelo modo automático. A opção direita para esquerda ordena as âncoras, sem mudar o texto digitado. Ativar composição automática para exportar âncoras. above e below pertencem ao componente 1, above2 até above12 e below2 até below12 aos demais.

## 4. Verificação e Evidências

- **Validado** Linux, `python -m unittest discover -s scripts/typography -v`, 77 testes em 4,377 s, 72 aprovados e cinco ignorados por dependerem de FontForge, QA opcional ou Windows. HarfBuzz verificou TTF, OTF, WOFF e WOFF2 após descompressão. AAA virou U+E001 com liga, A virou C com ss20 e BAB virou BDB com calt. BA e AB permaneceram inalterados. Conferidos GPOS no terceiro componente e ordem inversa para 12 componentes.
- **Reprodução em Rust** Definir CD_TEST_SCRIPT_FONTS=1, CD_TEST_ANCHORS=1, TYPE_TEST_VARIABLE com arquivo de fonte variável e VECTOR_SHOTS com diretório de saída. Executar `cargo --config 'profile.dev.package."*".opt-level=0' test --locked --offline -j2 -p tracedraw --lib -- --include-ignored --test-threads=1 typography menu_commands_are_listed_and_run_by_key the_menu_bar_lists_sixteen_menus_in_order`.
- **Validado** 31 testes Rust aprovados em 94,76 s, zero falhas e 5.370 filtrados, incluindo typography_rule_roundtrip, typography_visual_shaping e typography_component_positions. Conferência visual da captura e do separador ASCII após substituição da seta sem glifo na interface. git diff --cached --check sem erros.
- **Não validado** Aplicativo empacotado no Windows e macOS, todos os scripts, uso de mestres variáveis e conflito de regras .fea externas com as visuais.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Excluir um glifo usado por uma regra pode invalidar a exportação até corrigir a referência. A edição do número de componentes conserva coordenadas manuais já salvas.
- **Pendências/Bloqueios** A lista gerencia apenas regras criadas nesse painel. A importação de uma fonte binária não reconstrói suas regras GSUB no formulário. A prévia depende de Python e FontTools.
- **Próximo passo recomendado** Validar manualmente no aplicativo instalado o fluxo de criar AE → Æ, testar, salvar, reabrir e exportar. Em seguida avaliar importação das substituições GSUB de fontes existentes, mantendo os dados de recursos não reconhecidos.
