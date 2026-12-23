# RELATÓRIO DE HANDOFF — Fusão do TraceDraw v0.61.1, v0.62.0, v0.63.0 e commits seguintes no CD Draw

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** trazer tudo o que o TraceDraw original recebeu desde a última fusão, sem alterar o que o CD Draw fez (ordem do dono em 2026-12-23).
- **Escopo:** fusão `upstream/main` (bb52b0e0d) → `claude/dazzling-gauss-f5ilgt`; 161 commits do original (base comum: 4e97ef622).
- **Branch:** `claude/dazzling-gauss-f5ilgt`
- **Antes:** fca794805

## 2. Alterações Executadas (Diff Lógico)

- **Fusão:** 226 arquivos do original. Regra nos conflitos: o lado do CD Draw fica e a novidade entra por cima.
- **`apps/tracedraw/lang/*.toml`** (24): textos do CD Draw mantidos, 145 textos novos por idioma, "TraceDraw" → "CD Draw" neles.
- **`ui/options.rs`:** páginas do CD Draw mantidas. 11 opções novas nelas, todas desligadas de início e com dica:
  - Exibição: controle de transparência na página.
  - Editar: efeitos escalam com o objeto; Espelhar a partir da origem do objeto; Shift gira a guia em qualquer ângulo; Excluir camadas vazias no menu da camada; bitmap em MB; macros lembram projetos recolhidos; Duplicar página numera a cópia.
  - Molduras de recorte: Extrair conteúdo devolve a forma normal.
  - Texto: Alt+setas rolam a tela ao digitar.
  - Documento > Plano de fundo: deixar o fundo fora das exportações.
- **`ui/menus.rs`:** Editar > Copiar sem efeitos; Excluir também vale para guias selecionadas; "Conta-gotas de uma cor" só como comando (lista de atalhos).
- **`ui/propbar.rs`:** os alinhamentos de texto são comandos mesmo antes de a barra de texto aparecer (`seen_bar_commands`); a escolha de comando clicando na barra (CD Draw) ficou em `bar_command_hit`.
- **`ui/print_preview.rs`:** tela do CD Draw mantida; a barra de status mostra a impressão em andamento (#6479).
- **`contour_tool.rs`:** alças do CD Draw mantidas; a alça dos passos deixa no mínimo 3 px entre passos (#6546).
- **`portal_save.rs`** — NOVO: janela Salvar do Linux pelo D-Bus local.
- **`packaging/linux/build-appimage.sh`, `build.yml`, `packages.yml`:** o AppImage leva `libxkbcommon-x11`.
- **Ficou de fora:** avisos de versão nova e do APK, saudação de 25/12 no Sobre (`about_season.rs`), aviso de férias do README, "Modo avançado", MCP/IA/web. A opção "visualizador RGB pelo perfil" também: o CD Draw já faz isso sempre.
- **Testes adaptados:** `app.rs` e `pick_drag_tests.rs` (padrão de `treat_all_filled`), `contour_tool.rs` (posição da nossa alça), `raster.rs` e outros (`View` com `zoom()`, `set_zoom()`, `origin()`).

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- `treat_all_filled` continua **desligado** e `UPGRADES` em 15. O original ligou (upgrade 16): clicar dentro de um objeto sem preenchimento o seleciona. Aqui isso mudaria o comportamento atual; a opção está em Opções > Ferramentas > Seleção.
- "Excluir não selecionados" fica no menu Editar só durante a edição de texto, como já estava; fora dali, Alt+E, N deixaria de ser Clonar (`alt_e_n_clones`). Ctrl+Delete funciona na página.
- Comportamento novo que veio do original: o texto ajustado a um caminho acompanha o caminho desde o início; Criar limite contorna só a borda externa.
- Versão do workspace: 0.63.0.

## 4. Verificação e Evidências

- `cargo test -p tracedraw --lib` (bateria completa): 5321 ok, 0 falhas, 90 ignorados. Na primeira passada houve 4 falhas, corrigidas (3 testes que esperavam o padrão do original e o Alt+E, N).
- Lista de testes comparada com a de antes: nenhum teste do CD Draw se perdeu; saiu um do original, trocado por ele (`fitting_notes_the_path_and_following_is_off`).
- `tracedraw-core`, `-render`, `-io`, `-text`, `-cdr`, `-tracecut` e `-cli`: 0 falhas.
- `scripts/linux/offline_check.sh target/debug/tracedraw`: o programa segue aberto; 6 sockets, todos AF_UNIX; nenhum de rede.
- Na tela (Xvfb): menu Editar, páginas Exibição, Editar, Molduras e Texto das Opções, zoom e rolagem pela rodinha.

## 5. Riscos, Pendências e Próxima Ação

- Nada foi testado no Windows, inclusive o que é só de lá (fontes desenhadas pelo sistema, Backspace sem tecla, janela de painel presa à principal).
- Decisão do dono: ligar ou não a seleção com clique dentro de objeto sem preenchimento.
- "Passos de contorno…" e "Janelas de efeitos…" aparecem duas vezes em Opções > Editar; já era assim antes desta fusão e não foi mexido.
- **Próxima ação:** o dono testar; gerar instalador só sob ordem.
