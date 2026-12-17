## RELATÓRIO DE HANDOFF

### 1. Metadados

- **Status** PARCIAL
- **Objetivo da Tarefa** Corrigir a escolha das páginas e das chapas no CD Draw manter a janela aberta após o envio e comparar o fluxo CMYK com as duas gravações do CorelDRAW.
- **Escopo Afetado** Impressão, prévia, perfis ICC, canais de bitmap e 24 traduções. Base local `a73b1a94a`, branch `codex/print-pages`, commit `41ccd82712d2c7544b7d54b194476a0ef72ff35c`. Só o relatório e os registros de coordenação foram publicados na branch compartilhada `claude/dazzling-gauss-f5ilgt`.

### 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
| --- | --- | --- |
| `apps/tracedraw/src/ui/dialogs.rs` • `PrintState::page_indexes`, `use_document_profile`, `output_intent` | MODIFICADO | Intervalo inválido podia imprimir tudo e filtro sem resultados podia voltar à lista original → intervalo ou filtro sem páginas bloqueia a saída. Adicionada escolha do perfil incorporado e intenção inicial relativa. |
| `apps/tracedraw/src/ui/print_dialog.rs` • `show`, `print_dialog`, `tab_general`, `tab_color`, `plates_table` | MODIFICADO | Ctrl+T agora sincroniza `range = 1` e `all_pages = false`. Aplicar guarda a faixa na sessão. Apagar o campo deixa a lista vazia. A tabela usa as folhas do intervalo. Perfil fixo → perfil do documento, padrão, perfis CMYK instalados e arquivo ICC/ICM. A intenção escolhida alimenta `output_intent`. |
| `apps/tracedraw/src/ui/print_dialog.rs` • `handle_print_action` e `print_stays_open_after_success_or_failure_until_cancel` | CRIADO | Enviar fechava a janela → mantém as configurações após sucesso ou erro, com teste de envio simulado e cancelamento. |
| `apps/tracedraw/src/export.rs` • `printed_pages`, `print_sheets`, `print_doc`, `print_sheet`, `plate_files`, `plate_has_ink`, `plate_page` | MODIFICADO | Retenção em ordem física → ordem solicitada. Seleção vazia, folha inexistente e saída sem páginas ou chapas não seguem ao envio. Separação também considera exclusões por nome e fundo. Foi ligada a opção de arquivo por chapa no modo PostScript. |
| `apps/tracedraw/src/export.rs` • `job_plates`, `job_separations`, `build_separations`, `job_transform`, `convert_plate_vectors` | CRIADO | Conjunto de tintas calculado no intervalo selecionado, com omissão opcional por folha. Conversão ICC de vetores em separações, com preservação de valores CMYK, preto puro, registro e tintas especiais conforme as opções. |
| `apps/tracedraw/src/picture_plates.rs` • `picture_has_ink` | CRIADO | Qualquer imagem contava em todas as tintas → verifica a cobertura do canal e o alfa usando o cache de separação. Conserva a chapa se a decodificação falhar. |
| `apps/tracedraw/src/ui/print_preview.rs` • `PrintPreview::new`, `tabs`, `sheets`, `show`, `menu_bar`, `thumbnail` | MODIFICADO | A prévia usava uma lista própria → usa as tintas do trabalho, guarda as abas em cache e inicia em cinza por padrão. Arquivo → Imprimir esta folha envia a folha mostrada com suas chapas. Ctrl+P mantém o intervalo do trabalho. A prévia permanece aberta após imprimir. Repetições automáticas de Enter e Ctrl+P são ignoradas nos atalhos de envio. |
| `apps/tracedraw/lang/{ar,bn,cs,de,en,eo,es,fr,hi,hu,id,it,ja,ko,lo,nl,pl,pt-BR,ru,tr,uk,vi,zh-CN,zh-TW}.toml` • `print.no_output` | CRIADO | Mensagem localizada quando não há página ou chapa para imprimir. |
| `docs/agents/handoffs/2026-12-15-impressao-cmyk.md` | CRIADO | Registro das mudanças, comparação das gravações e roteiro de validação. |
| `docs/agents/handoffs/README.md`, `docs/agents/CONTEXT.md` e `docs/agents/STATUS.md` | MODIFICADO | Índice, reserva e log de trabalho. STATUS gerado pelos scripts do repositório. |

### 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** A faixa de páginas precede a imposição e a determinação das tintas. A prévia e o envio usam a mesma escolha de chapas. Uma página pode exigir até quatro saídas CMYK e outras cores especiais. O número de chapas depende do trabalho.
- **Alternativas descartadas** Imprimir tudo diante de um erro de digitação desperdiça material. Converter ciano CMYK nativo em RGB e novamente em CMYK pode contaminar outras chapas. Incluir uma lista fixa de nomes ICC sem arquivos reais não fornece transformações de cor.
- **Invariantes/Restrições** A interface usa páginas a partir de 1 e índices internos a partir de 0. Ctrl+T escolhe a página atual no diálogo, sem disparar a impressão. As chapas seguem C, M, Y, K e depois cores especiais. Registro não cria tinta nova. A chapa de cobertura total aparece preta. A opção de mostrar chapas vazias permite incluir tintas sem cobertura. O modo de arquivos separados mantém as folhas alinhadas entre arquivos.

**Comparação visual das gravações fornecidas pelo usuário**

- `impressão.mp4` • 40 s mostra somente Ciano marcado. O autor confirmou o preenchimento em ciano puro. Aos 56 s a arte aparece preta na prévia.
- `impressão 2.mp4` • 0–25 s mostra alternância de páginas e seleção da arte. Aos 26,9 s aparece Documento atual, três páginas, uma cópia e RICOH MP 5054. Aos 28–30 s aparecem separações e as quatro tintas marcadas com Mostrar chapas vazias desativado.
- 32–36 s • Layout como no documento, opções de espelhamento, inversão, registro e calibração, PostScript nível 2. A verificação alerta sobre conteúdo fora da área imprimível e possível estriamento em gradientes. Esses alertas não comprovam erro de chapa.
- 40–51 s • Finalidades colorimétrica relativa e absoluta, perceptiva e saturação. A lista oferece perfil do documento, padrão, carregamento de arquivos e perfis como FOGRA27/39, GRACoL, ISO Coated, Japan Color, PSO e SWOP. O selecionado permanece U.S. Web Coated (SWOP) v2 com preto puro preservado e finalidade relativa. A disponibilidade no CD Draw depende dos arquivos locais.
- 57–61,72 s • Chapas distintas em preto. O contador da última imagem mostra 4 de 12 na aba Preto de FALCON 1, seguida pelas abas da página seguinte. São três páginas com quatro saídas por página. O vídeo não confirma a entrega física.

### 4. Verificação e Evidências

- **Validado** `git diff HEAD^ HEAD --check` passou no commit local. A rodada intermediária detectou que a saída 1 Spot Red havia virado Page 1 Spot Red. A correção limitou os nomes das páginas às abas da prévia. Na rodada final, `cargo --config 'profile.dev.package."*".opt-level=0' test -j2 -p tracedraw --lib -- --test-threads=1 ui::print_ export::tests::print_ export::tests::each_plate separations page_list print_layout:: print_app plates_ every_language_covers ctrl_t_picks grayscale_and_reverse every_tab_draws a_large_picture_made_smaller a_printer_profile the_preview_draws` executou 56 testes aprovados, 0 falhas, 0 ignorados, 5184 filtrados em 31,98 s no Linux. Inclui simulação de sucesso e erro do envio, cancelamento, Ctrl+T, página ciano isolada, perfil ICC sintético, 3 folhas com 4 chapas habilitadas, bitmap, tinta especial, desenho das abas e idiomas. Os casos de Ctrl+T e isolamento de página são testes separados. A análise dos vídeos utilizou quadros amostrados, sem atribuir teclas não exibidas.
- **Não validado** Impressora física RICOH MP 5054, driver e spooler do Windows, separações dos arquivos CDR originais, fidelidade colorimétrica com perfis comerciais e leitura visual da janela alterada em máquina Windows.

### 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** O filtro de paridade pode deixar o trabalho vazio. A análise dos canais demanda decodificação na primeira leitura. A transformação específica do trabalho nas separações atua sobre vetores. Imagens continuam usando canais incorporados ou o mecanismo de cor do aplicativo. Opções de exibição em cores não substituem a saída em cinza.
- **Pendências/Bloqueios** Código local, sem instalador. Validar a saída no ambiente de produção. A gravação de referência mostra a prévia, sem fornecer o arquivo CDR nem o perfil ICC.
- **Próximo passo recomendado** Após autorização para publicar código, integrar a revisão indicada. Conferir se dois cliques separados em Imprimir enviam dois trabalhos mantendo a janela aberta até Cancelar. No Windows, criar três páginas de arte diferente. Testar Ctrl+T na segunda com C100 M0 Y0 K0 sem contorno e confirmar uma chapa. Repetir no documento inteiro com CMYK nas três páginas e confirmar 12 saídas em ordem. Desmarcar Magenta e confirmar nove. Comparar prévia, arquivo PostScript e fila de impressão antes de usar material de produção.
