# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** PARCIAL na expansão do VectorCraft. Esta entrega se concentra na construção geométrica.
- **Objetivo da tarefa** Criar geometria de referência com medidas numéricas mantendo as peças originais intactas.
- **Escopo afetado** CD Draw, branch `codex/vectorcraft-extension`, base `43d0f3151`. Continuação do [inventário de extensões](2026-12-23-vectorcraft.md). Implementação própria, sem nova dependência.

### Uso em desenho mecânico

Abra **Studio e Módulos → Construção mecânica**. Para selecionar arestas use os números de A e B na ordem dos trechos retos do contorno. Com uma peça, A e B pertencem à mesma peça. Com duas peças, cada seletor percorre uma delas. A prévia exibe os trechos em cinza e a construção em azul. A criação só acontece em **Criar no desenho**.

| Comando | Entrada e resultado |
|---|---|
| `mech.circle` | Duas retas não paralelas. Informe o raio. A interseção das paralelas deslocadas define o centro de um novo círculo nativo. |
| `mech.fillet` | Mesma entrada. Cria apenas o arco menor entre os pontos de tangência. Inverter A ou B escolhe o setor. Ative a tangência nos prolongamentos para admitir contato fora dos segmentos. |
| `mech.extend` | Acrescenta somente os trechos faltantes até a interseção. Se a interseção já estiver nos dois segmentos não há trecho a acrescentar. |
| `mech.bisect` | Bissetriz com comprimento em mm, centrada na interseção. Outra solução troca a bissetriz pela perpendicular. |
| `mech.parallel` | Selecione uma peça, escolha uma aresta e indique a distância. Outra solução muda o lado. |
| `mech.outer` e `mech.inner` | Selecione dois círculos nativos completos. Gera a reta limitada pelos pontos de contato. Outra solução alterna o lado. |

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/mechanical.rs` | CRIADO | solve e common calculam as sete construções. native_circle confere a geometria após a transformação. open captura as referências, preview mostra a proposta e insert executa Command::AddShape. |
| `apps/tracedraw/src/ui/menus.rs` | MODIFICADO | studio_menu registra menu.studio.mechanical após Inspecionar curva. studio_and_modules_holds_the_silk_screen_submenu verifica a ordem expandida. |
| `apps/tracedraw/src/ui/mod.rs` | MODIFICADO | Registra mechanical e chama mechanical::show. |
| `apps/tracedraw/lang/pt-BR.toml` e `apps/tracedraw/lang/en.toml` | MODIFICADO | 22 entradas adicionais em cada idioma. |
| `apps/tracedraw/src/help_shots.rs` | MODIFICADO | mechanical_shot abre mech.circle no aplicativo de teste com retângulo 30 × 20 mm. |
| `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md` e `docs/agents/STATUS.md` | MODIFICADO | Registro de trabalho, índice e estado gerado pelos scripts. |
| `docs/agents/handoffs/2026-12-23-mechanical.md` | CRIADO | Documenta o incremento e suas restrições. |
| `docs/agents/handoffs/2026-12-23-mechanical.png` | CRIADO | Captura da interface em português. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** O cálculo usa milímetros na página, inclusive para peças transformadas. As construções são independentes. A geometria é inserida em uma única operação do histórico.
- **Alternativas descartadas** Recortar os originais ao gerar concordâncias violaria o pedido de somente acrescentar. Converter Béziers arbitrárias em polilinhas para calcular tangência introduziria erro de aproximação.
- **Invariantes/Restrições** Preservar comandos e teclas atuais. A janela fecha se instância, página, revisão ou seleção mudar. São aceitos até 10.000 segmentos retos por peça. Raio, comprimento e distância de 0,001 a 100.000 mm. O cálculo rejeita direções com produto vetorial normalizado inferior a 1e-9 em módulo e interseções a partir de 10 milhões de mm dos pontos de referência. O arco é uma curva aproximada por kurbo com tolerância de 0,0001 mm. Não existe vínculo dinâmico ao mover a origem.

## 4. Verificação e Evidências

- **Validado** `git diff --cached --check` e `rustfmt --edition 2021 --check apps/tracedraw/src/ui/mechanical.rs`. Em teste isolado temporário com rustc e kurbo, três testes geométricos mais uma varredura de 179 ângulos de 1° a 179° em quatro combinações de lados passaram. Para raio 3,25 mm e segmentos de 200.000 mm, as 716 soluções ficaram abaixo de 1e-7 mm de erro de distância às retas nesse ensaio.

- **Bateria integrada** 68 aprovados, zero falhas e 5.304 filtrados em 34,64 s. Inclui independent_circle_undo_redo, tangent_and_fillet, both_sides_of_unequal_circles, extend_bisect_offset e mechanical_shot. Conferida a captura com centro (35, 15) mm e raio 5 mm. Reproduzir com o comando abaixo, trocando o diretório de capturas existente conforme necessário.

```bash
VECTOR_SHOTS=/workspace/work/vc CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo --config 'profile.dev.package."*".opt-level=0' test --locked -j2 -p tracedraw --lib -- --test-threads=1 --include-ignored mechanical vector_inspect vector_repeat vector_screen studio_and_modules_holds_the_silk_screen_submenu the_menu_bar_lists_fifteen_menus_in_order menu_commands_are_listed_and_run_by_key shortcuts_of_the_users_run_menu_commands ui::motion
```

![Construção mecânica](2026-12-23-mechanical.png)

- **Não validado** Suíte completa, Windows, interação manual, tempo de quadro, impressão e corte físico. O teste geral de menus que falhou na janela de tamanho de fonte no relatório anterior não foi reexecutado neste incremento.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Prolongamentos e bissetrizes de retas quase paralelas podem ficar distantes da página. A prévia ajusta a escala para mostrar o conjunto. A configuração padrão do novo traço pode diferir da do original.
- **Pendências/Bloqueios** Arestas curvas e elipses não circulares ficam fora do cálculo de tangência. Seleção de arestas por número, sem clique direto no desenho. As demais áreas do inventário VectorCraft permanecem abertas.
- **Próximo passo recomendado** Acrescentar seleção de arestas pelo cursor mantendo os campos numéricos. Verificar em peças rotacionadas com subcaminhos antes de integrar à branch principal.
