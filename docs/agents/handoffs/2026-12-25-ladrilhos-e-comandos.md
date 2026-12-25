# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** CONCLUÍDO. Falta só o teste manual do dono no Windows.
- **Objetivo da tarefa** Trazer o que o Inkscape 1.4.4 tem e o CD Draw não tinha, só acrescentando (pedido do dono: "Confira tudo o que falta e adicione ao projeto").
- **Escopo afetado** Branch `claude/dazzling-gauss-f5ilgt`, sobre `52866f8`. Nenhum código do Inkscape foi copiado; a licença não muda.

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/clone_tiler.rs` | CRIADO | Editar > Clones ladrilhados: 17 simetrias, variações por linha, coluna e ao acaso, seguir a imagem de baixo, clones ligados. |
| `apps/tracedraw/src/more_cmds.rs` | CRIADO | Colar tamanho, guardar/recuperar seleção, submenu Camadas, Guias da página, Página sem emendas, Capa de DVD, Endireitar, trocar cores, padrão em objetos, organizar conectados, tabela de cores, contornos sobre o desenho, tamanhos de ícone, ocultar barras, zoom 1:2 e 2:1, salvar uma cópia, camadas em arquivos, letras enfeitadas, Efeitos > Ladrilhos. |
| `crates/core/src/path_fx.rs` | MODIFICADO | Seis efeitos: preencher entre curvas, prender pontas, posicionar por dois nós, fractal por linhas-guia, tracejado entre nós, contorno com cantos desenhados. |
| `crates/core/src/live.rs` | MODIFICADO | Grade: `mirror_turns` (padrão desligado) e lado máximo 1000; o total de 2500 células continua. |
| `apps/tracedraw/src/object_clone.rs` · link_copy | MODIFICADO | Liga uma cópia pronta ao mestre; valores já diferentes ficam próprios. |
| `apps/tracedraw/src/ui/keynav.rs` · rows_among | MODIFICADO | A linha rolada para baixo do campo de busca do menu deixou de sumir da navegação (Home ia para a segunda linha). |
| `apps/tracedraw/src/ui/menus.rs`, `ui/layer_effects.rs`, `ui/dialogs.rs`, `dialog_preview.rs`, `canvas.rs`, `help.rs`, `i18n.rs` | MODIFICADO | Ligações dos itens acima; `menu.file.save_copy` entra na lista de itens que abrem janela de arquivo no teste dos menus. |
| `apps/tracedraw/lang/*.toml` | MODIFICADO | Frases nos 24 idiomas; fora en e pt-BR ficam em inglês com `# mt`. |
| `docs/behavior/tiled-copies.md`, `docs/behavior/more-commands.md` | CRIADO | Regras e limites. |

## 3. Decisões Técnicas e Invariantes

- O original nunca muda e é a primeira peça. Até 5000 peças; até 1000 clones ligados.
- Os tamanhos multiplicam, as outras mudanças somam. O sorteio de uma cópia não depende das que ficaram de fora.
- Todos os itens novos são chaves `menu.`, portanto aceitam atalho; entram com `access::without`, e as letras de acesso antigas continuam.
- Contornos sobre o desenho, tamanhos de ícone e ocultar barras só mudam a tela.
- Já existiam e não foram repetidos: quebrar texto em linhas, palavras e letras, PNG indexado, cartão de visita, capa de CD, fatias por guias, inverter curva.

## 4. Verificação e Evidências

- Suíte do programa: 5464 aprovados, 0 falhas, 94 ignorados.
- Bibliotecas: core 851, cdr 509, io 440, text 224, sem falhas.
- `scripts/linux/offline_check.sh` com `target/debug/tracedraw`: o programa segue aberto e só abre sockets Unix locais.
- Teste das simetrias: em cada grupo, o passo entre duas cópias aplicado a uma terceira cai sobre uma cópia, e nenhuma se repete.
- PDF de 4 x 4 ladrilhos sem espaço, a 300 dpi no Ghostscript sem suavização: área maciça, nenhum ponto de emenda.
- Telas do programa real em pt-BR: clones em círculo, espiral e seguindo a imagem, tabela de cores, lente e metade em contornos, tamanhos de ícone, Efeitos > Ladrilhos.

![Clones que seguem a imagem](2026-12-25-clones-imagem.png)

## 5. Riscos, Pendências e Próxima Ação

- Sem teste manual no Windows nem no CorelDRAW. O `.exe` não foi gerado (só por ordem do dono).
- No `.cdr` os clones ligados não foram conferidos: a ligação é do CD Draw.
- Linhas finas entre ladrilhos podem aparecer na tela pela suavização; não estão no PDF.
- Ficaram de fora, por não servirem ao programa: JessyInk, JavaScript para web, galeria de extensões on-line, itens de depuração, importação DHW.
- Próxima ação: o dono experimentar e decidir sobre o `.exe`.
