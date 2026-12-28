# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status:** CONCLUÍDO
- **Data:** 2026-12-28
- **Objetivo da Tarefa:** juntar o trabalho novo de todas as branches e entregar a versão Linux ao dono.
- **Escopo Afetado:** branch `claude/dazzling-gauss-f5ilgt`, base `541a2d6c`; origem `claude/footwear-sector` (contém a `main` inteira) e `codex/typography-hub`.

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `silk_screen.rs`, `grading.rs`, `production_check.rs`, `tech_sheet.rs` | INTEGRADO | Setores Silk Screen e Calçados. |
| `ui/menus.rs` (`studio_menu`) | MODIFICADO | O submenu Silk Screen reúne a retícula vetorial que já existia e os seis itens novos; Calçados fica ao lado; Padrões, Inspeção e Mecânica seguem. |
| `ui/menus.rs`, `lang/*.toml` | MODIFICADO | Cada tamanho de tela tem chave própria (`menu.studio.silk_screen.size_30x40` etc.): antes não era comando. |
| `grading.rs`, `production_check.rs` | MODIFICADO | Botões com figura (`ibutton`) e posição inicial das janelas; abriam sobre a barra de título. |
| `ui/typography.rs` | MODIFICADO | O Hub abre abaixo da barra de título. |
| `ui/typography/studio.rs`, `studio/workbench.rs`, `studio/board.rs`, `files.rs`, `scripts/typography/*` | INTEGRADO | Grade de glifos, editor, mestres e instalação em processo separado (Codex); botões com `ibutton`. |
| `lang/*.toml` | MODIFICADO | Textos novos do Hub nas outras 22 línguas, em inglês com `# mt`. |
| `settings.rs` (`title_search_at_first`) | MODIFICADO | Busca na barra de título ligada de início também no Linux. |
| `.github/workflows/packages.yml`, `packaging/linux/build-appimage.sh` | CORRIGIDO | O script nomeia o AppImage `amd64` desde a fusão da 0.63; o workflow procurava `x86_64` e a primeira montagem (`2bc73602`) falhou. `NO_UPDATE_INFO=1` deixa fora o endereço de atualização, que apontava para o TraceDraw. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Os arquivos de língua foram juntados por chave, a partir dos nossos: só entraram chaves novas. Nenhuma tradução existente mudou.
- `title_search_at_first` devolve `false` nos testes: a faixa desloca as coordenadas usadas por eles.
- Itens de menu com rótulo pronto (`item_label`) não viram comando; use `item` com chave própria.
- `fix/blend-docker-layout` não entrou: muda o visual do painel Mistura e depende do dono.

## 4. Verificação e Evidências

- Suíte do aplicativo: 5532 aprovados, 0 falhas, 98 ignorados. Depois dela só mudou a posição inicial do Hub de tipografia; os 47 testes do Hub e dos setores passaram de novo.
- `python -m unittest discover -s scripts/typography`: 66 testes, 4 ignorados.
- `scripts/linux/offline_check.sh`: só soquetes locais Unix.
- Na tela (Xvfb): Verificador de Produção, Gradeamento, busca por "30 x 40", Hub de tipografia e a aba Criar fonte.
- Os `crates/` não mudaram nesta integração.

## 5. Riscos, Pendências e Próxima Ação

- As janelas de Gradeamento e do Verificador de Produção usam o estilo padrão do egui, não o dos outros diálogos.
- As funções do Hub que geram fontes dependem de Python 3 com as bibliotecas de `scripts/typography/studio.lock`; o instalador não as traz.
- Não visto no Windows.
