# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** PARCIAL. Este incremento expande três fluxos. A paridade com todo o VectorCraft permanece aberta.
- **Objetivo da tarefa** Incorporar funções adicionais sem retirar comandos, alterar o significado de atalhos ou migrar documentos do CD Draw.
- **Escopo afetado** Branch `codex/vectorcraft-extension`, baseada em `d3cd6dd0c` de `codex/animation-rig`. Commits de implementação `b40c4fb01` e `5270853f3`. O código de referência é [storytold/vectorcraft b6ca36d](https://github.com/storytold/vectorcraft/tree/b6ca36d6860f659f686b814691f40b06effcbcc4). O inventário recursivo da API tem 6.236 entradas, 3.258 caminhos .rs e truncated=false. A análise de conteúdo foi seletiva.

### Capturas da interface

| Retícula | Repetição | Inspeção |
|---|---|---|
| ![Retícula](2026-12-23-vectorcraft-screen.png) | ![Repetição](2026-12-23-vectorcraft-repeat.png) | ![Inspeção](2026-12-23-vectorcraft-inspect.png) |

### Como usar

1. Selecione arte e abra **Studio e Módulos → Silk Screen → Retícula vetorial**. Escolha círculo, quadrado, losango, elipse ou linhas. Ajuste passo em mm ou lineatura em LPI, ângulo, negativo, tinta C, M, Y ou K e, se necessário, a cobertura mínima híbrida. Confirme para gerar uma curva composta. A tinta colore a luminosidade da imagem selecionada. O comando não separa os quatro canais por perfil ICC.
2. Selecione um retângulo, uma elipse ou uma curva. Em **Studio e Módulos → Repetição vetorial**, escolha girassol, anéis, espiral, espiral poligonal, vórtice, onda, zigue-zague, aleatório, Sobol, Halton, Hammersley, dispersão livre ou colmeia por linhas ou colunas. A prévia mostra contornos. A escala inicial e final cria uma progressão na ordem de geração. A distância mínima da dispersão atua entre centros, podendo reduzir o total obtido.
3. Para o 15º modo, selecione o motivo primeiro e o percurso em segundo lugar. Use **Ao longo do segundo objeto**. Escolha quantidade, distância, nós ou nós e centros. Nesta modalidade a posição é a do percurso. Os dois objetos de entrada permanecem no desenho.
4. Selecione uma curva e abra **Studio e Módulos → Inspecionar curva**. A distância percorre os segmentos na ordem do caminho sem somar saltos entre subcaminhos. Use mm ou porcentagem. A prévia indica o ponto e a tangente. A leitura inclui X, Y, comprimento total e de segmento, ângulo e raio. Os comandos criam tangente, normal ou círculo osculador. Uma reta tem raio infinito. Um ponto singular pode não ter direção definida. Numa junção exata, considera-se o segmento que termina ali.

5. Na mesma janela, **Subdividir** cria uma cópia com 2 a 100 divisões de comprimento uniforme por segmento original. **Gerar tracejado** cria subcaminhos reais com medidas de traço e intervalo em mm. **Inverter sentido** inverte os subcaminhos. As três saídas têm contorno padrão, sem preenchimento, sobre a posição original. Não mudam o estilo da origem.

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/menus.rs` · studio_menu e testes | MODIFICADO | O submenu Silk Screen vazio passa a listar menu.studio.vector_screen. Acrescenta menu.studio.patterns e menu.studio.inspect. Testes de ordem agora esperam conteúdo neste menu. |
| `apps/tracedraw/src/ui/mod.rs` | MODIFICADO | Registra três módulos e chama show após o workspace de animação. |
| `apps/tracedraw/src/ui/vector_screen.rs` · Source::capture, build, spot, highlight, insert | CRIADO | Captura só a seleção, calcula cobertura e adiciona uma curva de tinta única. |
| `apps/tracedraw/src/ui/vector_repeat.rs` · layout, hex, matrices, preview, insert | CRIADO | Distribui cópias novas, preserva os objetos de entrada e confirma em grupo. |
| `apps/tracedraw/src/ui/vector_repeat/repeater_path.rs`, `apps/tracedraw/src/ui/vector_repeat/repeater_radial.rs`, `apps/tracedraw/src/ui/vector_repeat/repeater_scatter.rs` | CRIADO | Adapta algoritmos e testes de crates/doc/src do VectorCraft para kurbo e unidades locais. |
| `apps/tracedraw/src/ui/vector_inspect.rs` · Route::read, Reading::construction, Route::dashed, Route::subdivide, add | CRIADO | Implementação nativa de inspeção por distância, geometria auxiliar e cópias de percurso com kurbo. |
| `apps/tracedraw/lang/pt-BR.toml`, `apps/tracedraw/lang/en.toml` | MODIFICADO | Adiciona 83 chaves por idioma com nomes de comando, controles, avisos e erros. |
| `apps/tracedraw/src/help_shots.rs` · vector_screen_shot | MODIFICADO | Acrescenta captura das três janelas pelo mecanismo de comandos do aplicativo, com VECTOR_SHOTS. |
| `LICENSE-VectorCraft` | CRIADO | Preserva a licença MIT e os créditos. |
| `ATTRIBUTION.md` | MODIFICADO | Indica fontes e escopo das adaptações. |
| `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md` | MODIFICADO | Registro de atividade, índice e estado gerado pelos scripts do repositório. |
| `docs/agents/handoffs/2026-12-23-vectorcraft.md` | CRIADO | Instruções de uso, escopo, evidências e lacunas. |
| `docs/agents/handoffs/2026-12-23-vectorcraft-screen.png`, `docs/agents/handoffs/2026-12-23-vectorcraft-repeat.png`, `docs/agents/handoffs/2026-12-23-vectorcraft-inspect.png` | CRIADO | Capturas egui do teste vector_screen_shot. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** Usar geometria kurbo, egui e o histórico nativo deixa o resultado disponível para edição comum, sem dependência em tempo de execução do VectorCraft. Os resultados são estáticos. O original continua independente.
- **Alternativas descartadas** Importar o workspace inteiro acoplaria outro modelo de documento e outro histórico. Substituir o gerador existente prejudicaria fluxos como shapegen.kind_halftone e shapegen.kind_phyllotaxis. Manter também apps/tracedraw/src/ui/path_pattern_docker.rs.
- **Invariantes/Restrições** Não atribuir teclas padrão ou trocar os IDs existentes. Só adicionar na confirmação via Command::AddShape. Revalidar instância, página, revisão e seleção. Nunca reusar IDs de cópias. Manter a licença. Retícula com maior dimensão de 1536 px na amostra, 16 amostras por célula, 100.000 candidatas e 24.000 marcas. Repetição com 512 cópias e produto de elementos por quantidade até 100.000. Percurso e inspetor aceitam no máximo 10.000 elementos. Subdivisão limitada pelo produto de elementos por partes até 50.000. Tracejado com até 10.000 ciclos estimados e 50.000 elementos. Raio de construção entre 0,00001 e 100.000 mm.

## 4. Verificação e Evidências

- **Validado** `git diff --cached --check`, `rustfmt --edition 2021 --check apps/tracedraw/src/ui/{vector_screen,vector_repeat,vector_inspect}.rs`, comparação do aviso MIT com o original por `cmp` e comparação das chaves de tradução por Python contra a base. Foram adicionadas as mesmas 83 chaves nos dois idiomas, sem remover nenhuma. A primeira bateria integrada aprovou 61 testes. A inspeção das imagens detectou dois casos adicionais. A elevação de reta a cúbica em kurbo zera a derivada nas extremidades. A leitura passou a usar o vetor da reta. A densidade do girassol passou a ter campo próprio, com valor inicial 1,0. Foram adicionados testes para esses casos.
- **Reprodução** Executar na raiz com as dependências Linux do projeto. O diretório de capturas deve existir. Nesta sessão foi usado `/workspace/work/vc`. Os filtros restringem a bateria.

```bash
mkdir -p /tmp/estudio
VECTOR_SHOTS=/tmp/estudio CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo --config 'profile.dev.package."*".opt-level=0' test --locked -j2 -p tracedraw --lib -- \
  --test-threads=1 --include-ignored vector_inspect vector_repeat vector_screen \
  path_pattern shape_gen::tests:: ui::menus::tests:: --skip every_menu_item_runs_without_panicking ui::motion
```

- **Resultado final da bateria filtrada** 112 aprovados, 0 falhas, 5.255 filtrados em 80,79 s. Inclui 16 de ui::motion, o histórico dos modos de repetição e retícula, casos de curvatura, tracejado e subdivisão, comandos e atalhos. Inspeção visual das capturas após limitar a altura inicial das três janelas a 640 pontos lógicos ou altura disponível menos 48, com mínimo de 160 e rolagem.
- **Teste separado** O primeiro ensaio do binário com `--test-threads=2 path_pattern shape_gen::tests:: ui::menus::tests::` aprovou 53 de 54. O teste longo `ui::menus::tests::every_menu_item_runs_without_panicking` falhou com `Negative desired size: [NaN 18.0]` em `vendor/egui/src/ui.rs:1337`. Para localizar a origem, executar o binário de testes com `RUST_BACKTRACE=1` e `--exact ui::menus::tests::every_menu_item_runs_without_panicking`.
- **Rastreamento** A repetição isolada no binário de `5270853f3` falhou em 412,64 s. Sequência observada em `RUST_BACKTRACE=1` do chamador até a falha — `tracedraw::ui::root_frame` → `tracedraw::ui::font_size_popup::show` → `Ui::horizontal` → `Ui::allocate_ui_with_layout_dyn`. Ver `apps/tracedraw/src/ui/font_size_popup.rs:104` e `vendor/egui/src/ui.rs:1337`. O comando `git diff --exit-code d3cd6dd0c HEAD -- apps/tracedraw/src/ui/font_size_popup.rs vendor/egui/src/ui.rs` devolveu 0. Os dois arquivos estão intactos. O rastreamento não mostra os módulos novos. A origem do NaN e a reprodução na base não foram determinadas. Investigar em correção separada, registrando o valor de posição e a área disponível na entrada de show. Não suprimir a asserção.
- **Não validado** Suíte integral, execução no Windows, interação manual com mouse ou caneta, impressão física, fidelidade ICC, reabertura de arquivos e paridade integral com VectorCraft.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Cópias complexas podem elevar o custo de redesenho. A retícula pode passar da borda e o modo à direita pode gerar arte fora da página. Na dispersão, distância lê os centros. O inspetor mede a curva vetorial, sem espessura, e a aproximação do círculo osculador depende da curvatura numérica. Verificar unidades e escala antes de usar em fabricação.
- **Pendências/Bloqueios** O levantamento abaixo cobre famílias priorizadas. Não certifica equivalência funcional entre programas. Ainda não há edição vinculada à origem nestes comandos. Não integrar as alterações à branch principal sem revisão.
- **Próximo passo recomendado** Em um documento de teste, usar uma curva assimétrica girada como motivo e outra com dois subcaminhos como guia. Validar a ordem de seleção, aplicar, desagrupar, salvar, reabrir, conferir IDs, estilos e desfazer. Em seguida comparar as opções de traços e nós abaixo com o código nativo e desenvolver somente as lacunas por comandos novos.

### Triagem para a próxima etapa

Os caminhos da primeira coluna são relativos a `crates/` do VectorCraft. Os caminhos de código da segunda coluna são relativos a `apps/tracedraw/src/` do CD Draw. Cada linha indica um ponto de investigação, sem presumir que funções de nome semelhante sejam equivalentes.

| Fonte examinada ou identificada na árvore | Referência nativa e entrega | Verificação ou implementação pendente |
|---|---|---|
| doc/src/repeater_path.rs, repeater_radial.rs, repeater_scatter.rs, repeater/hex_layout.rs | ui/vector_repeat.rs e ui/path_pattern_docker.rs | Comparar máscaras de limite, fundo, corte por contorno e vínculos paramétricos. |
| effects/src/addons/halftone.rs e render/src/addons/halftone.rs | ui/vector_screen.rs e chave shapegen.kind_halftone | Comparar tramas por traços, cores especiais, separação por canal e prova de impressão em dispositivo real. |
| tools/src/addons/measure_inspect.rs | ui/vector_inspect.rs | Adicionar inspeção por proximidade do cursor e leitura das alças sem alterar a seleção. |
| tools/src/addons/tangent_circle.rs | snap.rs e snap_points.rs | Investigar tangência a dois segmentos com raio fixo. O círculo osculador aqui usa a curvatura de um único ponto. |
| effects/src/addons/path.rs | node_edit.rs, testes add_nodes_again_keeps_doubling e extend_to_close_and_smoothness | Comparar addon.path.dashes, addAnchors, extend, close, smooth, retract, reverse, simplify e split. Testar distribuição por distância em curvas e traços convertidos em subcaminhos antes de adicionar efeitos ao vivo. |
| effects/src/addons/color.rs e duotone.rs | fx/color.rs, ui/recolor.rs e chaves fx.desaturate, fx.invert_colors, fxp.exposure, dialog.duotone_inks | Comparar edição de curvas de tinta, amostras vinculadas e transparência antes de duplicar opções. |
| tools/src/addons/enclosing_lasso.rs e polygonal_lasso.rs | select_region.rs, Region::Polygon e seleção por toque via Alt | Verificar fechamento poligonal por clique, inclusão completa, furos e objetos bloqueados. |
| tools/src/addons/anchor_eraser.rs, slide_anchor.rs, smart_pen.rs, shared_edge.rs, trim.rs e extend_path.rs | node_edit.rs, pen.rs, knife.rs e cut_tools.rs | Medir preservação da forma Bézier, edição de arestas compartilhadas e extensão até interseções. |
| tools/src/addons/box3d.rs, contour.rs, corner_tool.rs e parametric_shape.rs | shape3d.rs, extrude_tool.rs, contour_tool.rs, corner_widgets.rs e shape_gen.rs | Comparar parâmetros, persistência e controles de tela, preservando ferramentas já configuradas. |
| ui-egui/src/addons/*.rs | ui/align_docker.rs, ui/objects_docker.rs, ui/menus.rs, ui/color_docker.rs | Inventariar ações de arrange, cleanup, color, compounds, contour, cutting, dialogs, document, image, packaging, pathtools, pen, select, shapes, typetools e units. Mapear cada ação a uma chave existente ou a uma lacuna comprovada. |

Fora desta triagem estão outros componentes do projeto de referência, incluindo formatos, automação, tipografia avançada, materiais e renderização. Antes de qualquer novo porte, revisar licença por arquivo, contratos de cor, serialização, undo/redo e atalhos atribuídos pelo usuário.
