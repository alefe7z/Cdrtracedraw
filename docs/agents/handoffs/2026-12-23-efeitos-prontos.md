# RELATÓRIO DE HANDOFF — Funções do Inkscape, etapa 2: efeitos prontos

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** galeria de efeitos prontos, como os filtros do Inkscape.
- **Branch:** `claude/dazzling-gauss-f5ilgt`

## 2. Alterações Executadas (Diff Lógico)

- **`ready_effects.rs`:** 90 receitas em 10 grupos, feitas dos efeitos de bitmap e vivos que já existiam.
- **`ui/ready_gallery.rs`:** janela com miniaturas, busca e filtro por grupo.
- **`ui/menus.rs`:** Efeitos > Efeitos prontos; cada efeito é um comando.
- **`style_presets.rs`:** `shape_picture` separado de `picture`, sem mudar o resultado.
- **`lang/*.toml`:** chaves `menu.ready.*` nos 24 idiomas.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Os efeitos vivos entram antes dos de bitmap; ao contrário, cor e relevo somem.
- As chaves precisam começar com `menu.` para aceitar atalho (há teste).
- A vista girada foi adiada: a conversão entre tela e página é usada em mais de 1400 pontos (desenho, mouse, encaixe, réguas). Precisa de uma etapa própria.

## 4. Verificação e Evidências

- `ready_effects` 3 ok; as 90 miniaturas conferidas numa folha única.
- Na tela (Xvfb, pt-BR): galeria aberta e efeito aplicado, os dois por atalho.
- `cargo test -p tracedraw --lib` (completa, com a fusão do outro agente): 5351 ok, 0 falhas, 90 ignorados. A primeira rodada abortou por estouro de pilha em `pick_drag_tests`: o estado novo aumentou `App`. Corrigido com `Box` em `ready_gallery` e `effect_picker`.
- `tracedraw-cdr`: 545 ok.

## 5. Riscos, Pendências e Próxima Ação

- **Pilha:** a folga dos testes é menor que 17 KB dos 2 MB. Todo campo novo de `App` deve ir em `Box`.
- Não testado no Windows. Textos novos em inglês em 22 idiomas (`# mt`).
- Em objeto sem preenchimento, a maioria só aparece no contorno.
- Em `builtin_looks.rs` (anterior a este trabalho), o relevo usa intensidade 0,6 a 0,8, mas a escala é de 0 a 100; quase não aparece. Não alterado.
- **Próxima ação:** girar e espelhar a vista; depois pincel de cor, efeitos de caminho editáveis e formatos.
