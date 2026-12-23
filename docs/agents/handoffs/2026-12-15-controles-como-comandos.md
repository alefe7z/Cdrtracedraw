# RELATÓRIO DE HANDOFF — Todo controle do CD Draw é um comando (com atalho)

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** pedido do dono: "todas as ferramentas e funções do programa, todas sem exceção, devem ter um comando próprio, e esse comando deve poder receber um atalho". O caso que motivou o pedido é o campo "Ângulo de rotação" da barra de propriedades. No CorelDRAW, o dono aperta um atalho, aparece uma caixinha no ponteiro, digita o valor, e o objeto gira.
- **Escopo:** os botões, caixas de seleção, listas, campos e controles deslizantes das barras, painéis e janelas viram comandos `ctl.<chave>`. Eles aparecem em Localizar funções (Ctrl+Shift+P) e em Opções > Personalização > Comandos, e aceitam atalho.
- **Branch:** `claude/dazzling-gauss-f5ilgt`
- **Antes:** 0d9747fc8

## 2. Alterações Executadas (Diff Lógico)

- **`vendor/egui/src/lib.rs` e `vendor/egui/src/response.rs`:** um gancho (`egui::widget_hook`) que avisa o app de cada controle desenhado (`Response::widget_info`) e de cada dica (`on_hover_text`). Está documentado em `vendor/README.md`.
- **`apps/tracedraw/src/ui/control_commands.rs`** (NOVO):
  - Encontra a chave de tradução de cada controle a partir do texto mostrado ou da dica.
  - Ficam de fora os itens que já são comandos (`menu.`, `tool.`, `tools.`) e os textos que são frases.
  - Quando um comando `ctl.` dispara, o app clica no controle no próximo quadro, como se fosse o mouse, e devolve o ponteiro ao lugar.
  - **Para campos** (ângulo, largura, altura, posição, tamanho...), abre a **caixinha no ponteiro**, como no CorelDRAW:
    - O valor atual vem selecionado, com o ícone (↺ no ângulo de rotação) ou o nome do campo, e a unidade ("°", "mm").
    - Enter leva o valor ao campo de verdade (clique, selecionar tudo, digitar, Enter).
    - Esc ou um clique fora fecham a caixinha sem mudar nada. O Esc não chega ao desenho, então a seleção continua.
  - Se o controle não está na tela, a barra de status diz "comando indisponível" com o nome.
- **`apps/tracedraw/src/ui/control_commands.txt`** (NOVO, 1861 chaves): a lista dos controles das barras, painéis e janelas. Foi gerada pelo teste ignorado `write_the_control_command_list` (`ui/tip_audit.rs`).
- **`settings.rs`:** `control_commands`, as chaves vistas nesta instalação. Assim, controles novos também viram comandos.
- **`ui/command_search.rs`:** a categoria "Barras, painéis e janelas" (`command_search.place_controls`, nos 24 idiomas), ordenada por último para não passar à frente das ferramentas.
- **`ui/options.rs`:** a mesma categoria em Opções > Personalização > Comandos, com atalho editável.
- **`interaction.rs`:** os dois caminhos de atalho do usuário disparam `ctl.`.
- **`lib.rs`, `app.rs`, `ui/mod.rs`, `ui/tips.rs`:** a ligação do gancho, a entrada simulada e o desenho da caixinha.
- **`docs/features.md`:** a linha "Every control is a command".

## 3. Decisões Técnicas e Invariantes

- **Um gancho genérico no egui, não um comando escrito à mão para cada controle.** Com 1861 controles, só o gancho cobre "tudo, sem exceção", inclusive os controles novos.
- **O clique é entregue como entrada real do egui.** O controle faz exatamente o que faria com o mouse: o mesmo desfazer e as mesmas regras.
- **A caixinha não altera o objeto sozinha.** Ela entrega o texto ao campo verdadeiro, então vale para qualquer campo sem código por campo. Por enquanto, só o ângulo de rotação tem ícone (`pic_of`); os outros campos mostram o nome.
- **Ids `ctl.<chave i18n>`:** estáveis entre idiomas. O atalho continua valendo se o idioma mudar.
- **Tudo offline.** Nada usa rede.

## 4. Verificação e Evidências

- **Testes:**
  - `a_shortcut_on_the_angle_of_rotation_field_turns_by_the_number_typed`: Ctrl+Alt+R abre a caixinha com "0.0" e "°". Digitar 45 e Enter gira 45° e fecha a caixinha. Depois, Esc fecha sem girar e mantém a seleção. Sem seleção, a barra de status nomeia o comando.
  - `a_field_value_splits_into_number_and_unit`
  - `names_lose_dots_colons_and_shortcuts`
  - `the_rotation_angle_is_a_control_command`
  - `the_control_command_list_covers_the_bars_panels_and_dialogs`
  - Os testes de Localizar funções e de Opções > Comandos.
- **App real (Xvfb):**
  - Retângulo selecionado, ponteiro no desenho, Ctrl+Alt+R: a caixinha aparece no ponteiro com ↺ e °.
  - Com 45 e Enter, o retângulo gira 45° e o campo da barra mostra 45.0°.
  - Com 90 e Esc, a caixinha fecha e o ângulo continua 45°.
  - Na busca (Ctrl+Shift+P), "angulo de rot" mostra "Ângulo de rotação" em "Barras, painéis e janelas".
- **Suíte completa do app:** ver a seção 5 e a resposta ao dono.

## 5. Riscos, Pendências e Próxima Ação

- **Limites conhecidos:**
  - Um comando de controle só funciona quando o controle está na tela (a barra, o painel ou a janela aberta). Caso contrário, aparece o aviso na barra de status.
  - Itens só de menu de contexto (chaves `menu.`) e controles sem texto nem dica não viram comando `ctl.`.
  - Ícone na caixinha: só o ângulo de rotação por enquanto. Os outros campos mostram o nome. O dono decide os ícones (regra 3).
- **O disco da sessão encheu durante o trabalho.** Os binários de teste antigos em `target/debug/deps` foram apagados para liberar espaço.
- **Próxima ação:** o dono testa o atalho no ângulo de rotação e diz se quer ícones na caixinha para outros campos.
