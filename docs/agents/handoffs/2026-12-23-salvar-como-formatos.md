# Salvar como: todos os formatos de exportação como tipo

## Metadados
- **Data:** 2026-12-23
- **Agente:** Muse (sessão do dono)
- **Branch:** `claude/save-as-export-formats`, integrada à `main` pelo PR #3 a pedido do dono
- **Commit base:** `0e27b6f7` (main, CD Draw 0.63.0)
- **Commit da mudança:** `1a936e50` · **Merge:** `1b04f628` (PR #3)
- **Arquivos principais:** `apps/tracedraw/src/ui/save_as.rs`, `docs/agents/CONTEXT.md`, `docs/behavior/files.md`, `docs/help/en/file-formats/supported-formats.md`

## Alterações

1. **MODIFICADO** `apps/tracedraw/src/ui/save_as.rs` — O Salvar como ganhou os 20 formatos de exportação como tipos, além de CD Draw (`.tdraw`) e CorelDRAW (`.cdr`):
   - Novo `SaveType { TDraw, Cdr, Export(usize) }`, `save_types()` e `save_type_label()`; `SaveAsState` mantém `cdr: bool` e ganha `format: Option<usize>`; `set_cdr()` delega ao novo `set_type()`.
   - `extension()` e `file_name()` tratam os formatos de exportação, inclusive grafias alternativas (um nome digitado `foto.jpeg` continua `foto.jpeg` ao escolher JPEG), reutilizando `crate::ui::dialogs::export_extensions` e `export_format_of`.
   - A caixa de salvar do sistema oferece todos os tipos como filtros; a janela de opções do sistema é pulada para formatos de exportação; `remember_save_type` retorna cedo para eles.
   - `finish_save_as` e o caminho do seletor Android/web chamam o novo `App::save_export_to(path, format, selected_only)`, que monta o `ExportState` do mesmo jeito que a janela Exportar faria (último formato usado ou o estado salvo nas configurações, via `recall_export_format`) e grava com `crate::export::export`. **O desenho mantém o próprio arquivo e o estado de não salvo**; a linha de status mostra o resultado da exportação.
   - Linhas de versão, incorporação e pacote ficam ocultas para formatos de exportação; `packaged()` exige `format.is_none()`.
   - Testes novos no próprio arquivo: lista e rótulos dos tipos, troca de extensão (svg/png/pdf/jpg), gravação de SVG (contém `<svg`) e PNG (bytes mágicos) pelo `finish_save_as` mantendo o arquivo do desenho, e o aviso de substituição; um teste pré-existente da caixa do sistema foi atualizado para as 25 extensões.
2. **MODIFICADO** `docs/agents/CONTEXT.md` — Linha de claim da área Save As.
3. **MODIFICADO** `docs/behavior/files.md` e `docs/help/en/file-formats/supported-formats.md` — O Salvar como documentado com os formatos de exportação.

## Decisões Técnicas e Invariantes (Não Quebrar)

- Salvar como em formato de exportação **não** troca o arquivo do desenho nem limpa o estado de não salvo: é uma exportação com outro nome de entrada, não uma conversão do documento. Ctrl+S continua salvando o `.tdraw`/`.cdr` original.
- As opções da exportação são as mesmas da janela Exportar (estado lembrado por formato), para o resultado ser idêntico ao de Arquivo > Exportar com as mesmas escolhas.
- Nenhum formato, ferramenta ou comportamento existente foi removido ou simplificado; os tipos nativos continuam os primeiros da lista.
- Nenhum instalador foi gerado: o dono pediu explicitamente só o código no projeto nesta rodada.

## Verificação e Evidências

- **GitHub Actions, execução 51451514079, sobre o commit `1a936e50`:** job `test` sucesso; build Windows x86_64 sucesso; build Linux x86_64 sucesso; builds macOS x86_64 e arm64 **cancelados** pelo CI (não falharam; ficaram na fila e foram cancelados).
- Após o merge, o blob de `apps/tracedraw/src/ui/save_as.rs` na `main` confere byte a byte com o arquivo validado (`7e89f481`).
- **Limitações honestas:** compilar os testes do crate do aplicativo nesta máquina de trabalho estourou a memória (processo morto duas vezes), então os testes unitários novos do `save_as` **ainda não rodaram em lugar nenhum**: o job `test` do CI exclui o crate do aplicativo por configuração pré-existente do repositório, e os builds só provam que o aplicativo compila nas plataformas. A conferência manual em tela continua pendente; a lista de teste cobre SVG, PDF, DXF, PNG, JPEG e PSD e o ponto crítico de que, depois de salvar um PNG pelo Salvar como, o Ctrl+S continua gravando o `.tdraw` original.

## Riscos, Pendências e Próxima Ação

- Rodar os testes do crate do aplicativo numa máquina com memória suficiente e conferir os 20 formatos em tela, ao menos os 6 principais da lista de teste.
- Se o dono quiser, reexecutar os builds de macOS cancelados.
- Próxima ação: o dono testa no Windows quando gerar uma build; nenhum instalador até ele pedir numa mensagem.
