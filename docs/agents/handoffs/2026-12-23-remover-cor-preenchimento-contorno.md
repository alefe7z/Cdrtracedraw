# RELATÓRIO DE HANDOFF — Remover cor do preenchimento e do contorno

## 1. Metadados
- Data: 2026-12-23
- Agente: Claude
- Branch: `claude/dazzling-gauss-f5ilgt`
- Pedido do dono: "Crie as ferramentas funções de remover cor preenchimento e remover cor do contorno".

## 2. Alterações Executadas (Diff Lógico)
- `apps/tracedraw/src/ui/menus.rs`, menu Objeto, logo depois de Editar preenchimento e Caneta de contorno:
  - `menu.object.remove_fill_color` chama `apply_fill(Fill::None)`.
  - `menu.object.remove_outline_color` chama `apply_outline_color(None)`.
- 24 idiomas: 2 chaves novas em cada um.
- Teste novo: `the_fill_and_the_outline_come_off_by_a_shortcut`.

## 3. Decisões Técnicas e Invariantes
- São comandos de menu (`menu.*`): funcionam com todos os painéis fechados. Os botões `ctl.*` que já tiravam cor só funcionam com o controle na tela.
- Cada comando mexe só no seu lado, vale para todos os objetos selecionados e é um passo de desfazer.
- Remover a cor do contorno remove o contorno inteiro (cor e espessura), como o clique direito em "Sem cor" na paleta.
- Sem seleção, os itens ficam apagados e o atalho não faz nada (não abre a pergunta de mudar o padrão).
- Nenhum atalho de fábrica: o dono escolhe em Opções > Personalização > Comandos.

## 4. Verificação e Evidências
- Suíte completa: 5217 ok, 0 falhas, 90 ignorados.
- Na tela (Linux, Xvfb), com Alt+Shift+F e Alt+Shift+O configurados: o preenchimento saiu e o contorno ficou; depois de desfazer, o contorno saiu e o preenchimento ficou.
- Na mesma conferência, o painel Propriedades > Preenchimento mostrou o quadrado no vermelho do objeto selecionado.
- Não testado no Windows.

## 5. Riscos, Pendências e Próxima Ação
- Os itens não têm ícone no menu; a escolha de imagem é do dono (AGENTS.md, regra 3).
- Próxima ação: o dono define os atalhos e testa no próximo .exe.
