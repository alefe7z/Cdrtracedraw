# RELATÓRIO DE HANDOFF — Toda função vira comando com atalho (clique direito, opções dentro de menus, controles nomeados por dica)

## 1. Metadados
- Data: 2026-12-17
- Agente: Claude
- Branch: `claude/dazzling-gauss-f5ilgt`
- Pedido do dono: "toda e qualquer função nesse app seja possível de criar um atalho: todos menus, submenus, barras, tudo". É a repetição do pedido de 2026-12-15 (`2026-12-15-controles-como-comandos.md`).
- Lacunas que o pedido anterior deixou:
  - itens que só existem nos menus de clique direito (224 chaves sem comando algum);
  - opções dentro de menus (as caixas "Linhas-guia" e "Linhas vetoriais");
  - controles cuja dica é uma frase (descartados);
  - os padrões de Inserir guias e réguas não abriam a tela de atalho com o clique direito.

## 2. Alterações Executadas (Diff Lógico)
- `ui/control_commands.rs`
  - `CONTEXT_SUBMENUS`: as linhas de clique direito que só abrem um submenu.
  - `context_menu_of`: o menu de clique direito ao qual a chave pertence.
  - `context_keys()`: toda linha de `context_menus::CATALOG` que não é comando da barra de menus vira comando `ctl.<chave>`, com nome "Menu › Item".
  - `fire`: para essas chaves, faz `Click::Secondary` (clique direito onde está o ponteiro) e espera até 8 quadros pela linha.
  - `take_row` e `row_pending`.
  - `is_command_already`: uma chave `menu.` só conta como comando se for mesmo da barra de menus (`menus::is_menu_command`). Dica ou descrição (`_desc`/`_tip`) de um comando conta como o próprio comando.
  - `key_of` usa as chaves de dica e descrição como segunda opção.
  - Controles nomeados por frase viram comandos; `short()` corta o nome na primeira pausa, até 60 caracteres.
  - Novos testes:
    - `every_right_click_row_is_a_command`
    - `the_listed_submenus_are_submenus`
  - `UNNAMED`, só nos testes.
- `ui/menus.rs`
  - `row_clicked` atende a linha pedida por atalho e fecha os menus (`Popup::close_all`).
  - `commands()` guarda as chaves da barra de menus (`MENU_KEYS`, `is_menu_command`).
  - `sub_row_dynamic` percorre fora da tela as linhas do submenu enquanto um comando de clique direito espera.
  - `item_drawn` (padrões de guias) ganhou o clique direito que abre a tela de atalho.
  - "Linhas-guia" e "Linhas vetoriais" viraram comandos `menu.tools.native_guides` e `menu.tools.vector_lines`, que ligam e desligam (uma das duas sempre fica ligada), e também aceitam o clique direito.
  - Novo teste: `the_guide_patterns_take_shortcuts`.
- `ui/mod.rs`: a lista de comandos da barra de menus é montada uma vez, no início.
- `ui/context.rs`: novo teste `a_shortcut_runs_a_row_only_the_right_click_menu_has`.
- `help_scenes.rs`: o teste da caixa da barra de propriedades considera só caixas dentro da tela.
- `ui/tip_audit.rs`: novo teste ignorado `report_controls_without_a_command` (relatório).
- `ui/control_commands.txt`: regenerado, com +302 comandos.

## 3. Decisões Técnicas e Invariantes
- Um item de clique direito por atalho faz o que o dono faria: clique direito onde está o ponteiro e escolha do item. O alvo (o objeto, a paleta, a camada sob o ponteiro) é o mesmo do clique direito. Serve para qualquer menu de clique direito do catálogo, inclusive os futuros.
- `CATALOG` é a fonte. Uma linha nova num menu de clique direito precisa estar no catálogo, e o teste de cobertura falha se ela não virar comando.
- Ids estáveis `ctl.<chave i18n>`; atalhos antigos continuam valendo.
- Sem rede.

## 4. Verificação e Evidências
- Suíte completa (antes de incluir os controles nomeados por frase): 5196 ok, 0 falhas, 88 ignorados.
- Suíte final: 5195 ok, 1 falha (`help_scenes::a_right_click_on_a_property_bar_box_opens_the_text_menu`), que falhava cerca de metade das vezes.
  - Causa: a lista de comandos montada no primeiro quadro fez o egui guardar o estado de um campo numérico de menu, desenhado pelo percurso invisível dos menus a (-100000, -100000). O teste pegava às vezes essa caixa fora da tela como "caixa da barra".
  - Correção, só no teste: considerar apenas caixas dentro da tela. Depois disso, 6/6 ok; antes das minhas mudanças, 6/6 ok.
- Testes novos: 7 ok.
- Relatório de controles sem comando:
  - Antes: 419 nomes. Depois: 285, quase todos itens de lista ou valores: fontes, glifos, páginas, arquivos, recursos OpenType, amostras de cor e números.
  - Nenhuma linha de clique direito ficou de fora.
- App real (Xvfb):
  - Atalho Ctrl+Alt+J em `ctl.menu.object.add_guidelines` ("Adicionar linhas-guia", que só existe no clique direito).
  - Com o ponteiro sobre um retângulo selecionado, a tecla criou as quatro linhas-guia em volta dele, e o menu não ficou aberto.

## 5. Riscos, Pendências e Próxima Ação
- O comando de clique direito depende do ponteiro: ele age sobre o que está sob o ponteiro, como o clique direito. Fora de um lugar com aquele menu, a barra de status diz "comando indisponível".
- Itens de listas dinâmicas (uma fonte, uma página, um arquivo, um glifo) não viram comandos um a um.
- "Crescer com o tamanho do texto da área de trabalho (agora 100 %)" tem texto montado na hora e não foi mapeado.
- Comandos de controles de barra, painel ou janela continuam exigindo que o controle esteja na tela.
