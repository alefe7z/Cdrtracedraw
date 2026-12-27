# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** PARCIAL
- **Objetivo da Tarefa** Conservar edições entre sessões, ampliar a composição, proteger o conversor e verificar a interpolação em leitores independentes.
- **Escopo Afetado** CD Draw → Hub de tipografia → Criar fonte, branch `codex/typography-hub`, base `c8228eee5`. Auxiliar Python em `0d8818faa`. [Guia de uso](../../../scripts/typography/README.md).

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/typography/studio.rs` | MODIFICADO | `SavedStudio`, `save_studio`, `load_studio` e `open_studio` gravam e validam glyph_history, studio_masters e studio_dual. Arquivos abertos usam a chave file, separada da resposta open do auxiliar para evitar o apagamento do histórico em ações de edição. Novo campo Project.features e editor de regras. |
| `apps/tracedraw/lang/pt-BR.toml`, `apps/tracedraw/lang/en.toml` | MODIFICADO | Corrigido adv.session, adicionados adv.bundle, adv.fea e adv.fea_help. |
| `scripts/typography/build_family.py` | MODIFICADO | `automatic_layout` gera mkmk e âncoras para 11 classes. `compile_face` deriva tags OpenType dos caracteres Unicode e aceita regras locais com Parser e followIncludes=False. |
| `scripts/typography/worker_guard.py` | MODIFICADO | `_linux_filter` aplica seccomp quando libseccomp.so.2 está disponível. `_windows_job` aplica limite de 16 processos, 1.536 MiB por processo e 2.048 MiB no grupo. |
| `scripts/typography/test_workspace.py` | CRIADO | Regras locais, rejeição de includes, scripts, marcas, leitura independente com FreeType e HarfBuzz e testes específicos por sistema operacional. |
| `scripts/typography/README.md` | MODIFICADO | Uso e limites de arquivos, composição e proteções. |
| `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md` | MODIFICADO | Referências, índice e estado automático da branch. |
| `docs/agents/handoffs/2026-12-27-font-workspace.md` | CRIADO | Evidências e cobertura das pendências do relatório anterior. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** Manter .cdfont legível com o projeto base na raiz. Histórico da base automaticamente incluído ao salvar. Mestres fixados são opcionais, porque podem vir de projetos independentes. Arquivos sem mestres mantêm os fixados da sessão para permitir montagem de famílias.
- **Alternativas descartadas** Não gravar arquivos externos de regras nem seguir includes. Exigir que as referências usem nomes de glifo presentes no projeto. Não interpretar a presença de tags como prova de correção linguística.
- **Invariantes/Restrições** Até 128 revisões recentes no total, com teto de 8 MiB, 8 MiB por projeto, teto externo de 48 MiB. Gravar o arquivo é necessário para a persistência. Ao abrir um arquivo a pilha geral de desfazer é reiniciada. Manter regras locais em até 65.536 caracteres e revisar as saídas antes de distribuir.

## 4. Verificação e Evidências

- **Validado** Linux, `python -m unittest discover -s scripts/typography -v` com 52 aprovações e 4 testes ignorados (Job Windows, FontBakery e dois testes FontForge). No teste específico do Linux, a criação de um socket foi recusada. FreeType via freetype-py 2.3.0 em pasta temporária, pip --require-hashes --no-deps com hashes do studio.lock. Nenhuma dependência nova no produto. Verificação de integridade não equivale a inspeção antimalware.
- **Validado** `test_two_readers` conferiu alturas e avanços em quatro cantos e no centro da família de teste. Ensaio adicional com `../type/flex.ttf` identificado como Inter. Após troca de A, FreeType e HarfBuzz concordaram em altura e avanço de A, Ä e H em wght 400, 650 e 900. Alturas de A em unidades da fonte iguais a 1.434, 1.445 e 1.458. Avanços iguais a 1.413, 1.510 e 1.628. Não houve avaliação estética dos acentos.
- **Validado** [Execução no Windows](https://github.com/alefe7z/Cdrtracedraw/actions/runs/52132153160), revisão 0d8818faa, 55 aprovados, 1 ignorado (seccomp exclusivo do Linux), em 10,252 s. Job Object, comparação de leitores, FontForge e registro, carregamento e remoção da fonte de teste passaram.
- **Validado** Linux Rust, `cargo --config 'profile.dev.package."*".opt-level=0' test --locked --offline -j2 -p tracedraw --lib -- --include-ignored --test-threads=1 typography menu_commands_are_listed_and_run_by_key the_menu_bar_lists_sixteen_menus_in_order` com VECTOR_SHOTS e TYPE_TEST_VARIABLE, 19 aprovados em 29,20 s e 5.370 filtrados. typography_workspace_round_trip serializou e reabriu revisões e três mestres, aceitou projeto antigo e recusou revisão inconsistente. git diff --check passou.
- **Não validado** Interações manuais do aplicativo em Windows e macOS, cobertura linguística universal, validação de bytecode arbitrário, isolamento total de arquivos hostis e suíte completa do aplicativo.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Aplicativos antigos podem perder campos ao salvar. A filtragem nativa de rede no Linux depende de libseccomp. Job Object limita recursos no Windows e não restringe sozinho acesso ao sistema de arquivos nem à rede. Arquivos grandes podem atingir limites do auxiliar.
- **Pendências/Bloqueios** O editor avançado continua limitado a tabelas existentes de até 256 KiB por operação, sem verificação semântica de programas. A geração automática não cobre todas as regras de todas as escritas. O ambiente desta entrega permite testes automatizados Windows e execução Linux. Não houve sessão manual em Windows ou macOS. Isolamento nativo completo e separação de privilégios de instalação permanecem abertos.
- **Próximo passo recomendado** Validar permissões de arquivo e rede de processos restritos no Windows e macOS antes de aceitar fontes de origem desconhecida. Verificar ligaduras, junções, combinações e acentos por escrita com famílias reais e amostras linguísticas revisadas.
