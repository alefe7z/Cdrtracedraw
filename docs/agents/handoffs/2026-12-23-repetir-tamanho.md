# RELATÓRIO DE HANDOFF — Repetir tamanho

## 1. Metadados

- **Status:** EM VERIFICAÇÃO (bateria completa rodando)
- **Objetivo:** um comando que dá ao objeto selecionado o tamanho do último objeto em que se mexeu, mesmo que ele só tenha sido espelhado e desespelhado (pedido do dono em 2026-12-23).
- **Escopo:** menu Editar, `drop_menu.rs`, textos em 24 idiomas.
- **Branch:** `claude/dazzling-gauss-f5ilgt`

## 2. Alterações Executadas (Diff Lógico)

- **`drop_menu.rs`:** `App::repeat_size`, `last_worked_on_box` e `size_transform` (esta também usada por `copy_size_onto`).
- **`crates/core/src/engine.rs`:** `Engine::steps_newest_first` (id de cada passo e o desenho antes dele).
- **`ui/menus.rs`:** Editar > Repetir tamanho (`menu.edit.repeat_size`), sem atalho de fábrica e sem ícone. `access::without`: linha de menu sem letra de acesso, usada também em Copiar sem efeitos e nos dois Remover cor.
- **`i18n.rs`:** o nome do passo no Desfazer é traduzido.
- **`lang/*.toml`:** 3 chaves nos 24 idiomas. **`docs/behavior/shortcuts.md`:** seção Repeat Size.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Repetir (Ctrl+R) não mudou: repete a alteração (a proporção), não a medida.
- A origem é o passo de desfazer mais novo, ainda em vigor, que criou ou mudou um objeto que não está selecionado agora. Vale o tamanho atual dele. Se o passo mexeu em vários, vale a caixa do conjunto.
- Vários selecionados: cada um recebe o tamanho em volta do próprio centro, num só passo de desfazer. Objetos bloqueados não mudam.
- Largura e altura são igualadas sem manter a proporção do objeto.
- Item novo no meio de um menu usa `access::without`: sem isso, Alt+E, N deixa de ser Clonar.

## 4. Verificação e Evidências

- Testes novos (`repeat_size_*`, `a_row_without_a_key_leaves_the_letters_to_the_others`), `ui::keynav` (17) e `i18n` (21): ok. `tracedraw-core --lib`: 832 ok.
- `cargo test -p tracedraw --lib` (bateria completa): em andamento.
- Na tela (Xvfb, pt-BR, atalho Alt+Shift+R): objeto de 92,014 x 92,014 mm espelhado duas vezes; outro de 40,895 x 20,448 mm selecionado; o comando deixou o segundo com 92,014 x 92,014 mm, com o mesmo X e Y do centro.

## 5. Riscos, Pendências e Próxima Ação

- Não testado no Windows. Ícone do item: decisão do dono.
- Só selecionar um objeto não conta como mexer nele. Para copiar o tamanho sem mexer: arrastar com o botão direito > Copiar tamanho aqui.
- **Próxima ação:** o dono escolher o atalho; instalador só sob ordem.
