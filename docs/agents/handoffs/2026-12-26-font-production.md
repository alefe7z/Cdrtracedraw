# Produção tipográfica no CD Draw

## 1. Metadados

- **Status** PARCIAL
- **Objetivo da Tarefa** Ampliar a criação, a edição e a exportação de fontes no Hub de tipografia e validar a instalação.
- **Escopo Afetado** Branch `codex/typography-hub`, base `64b96bdcf`, commits `190402465`, `e1f66f3ab` e `d275fd1c7`. Abra Tipografia → Criar fonte. [Captura do teste de interface](2026-12-26-font-production.png).

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `scripts/typography/build_family.py` | MODIFICADO | `compile_face` acrescenta espaço inseparável, métricas OS/2 e prep, elimina nomes Mac. `source_art` expande Refer afim do SFD, limita recursão, verifica caminhos UFOZ e permite escolher o mestre Glyphs. `variable_font` aceita dois mestres estreitos próprios. `studio` inclui pontos compilados, ajustes numéricos, TTX, ZWJ em ligaduras e troca de contornos CFF2 com saída estática para variáveis. Reutiliza private do charstring em CFF CID. |
| `scripts/typography/Matriz.cdfont`, `scripts/typography/Matriz-900.cdfont` | MODIFICADO | De 36 para 96 desenhos por mestre, mais U+0020 e U+00A0 automáticos. |
| `apps/tracedraw/src/ui/typography/studio.rs` | MODIFICADO | Acrescenta seleção de mestre, largura independente 400×75 e 900×75, inserção ZWJ, inspeção e ajustes de tabelas e cálculo de pontos. |
| `apps/tracedraw/src/ui/typography/studio/board.rs` | MODIFICADO | `hint_grid` e `toggle_hint` permitem alternar alinhamento de pontos compilados em X e Y. |
| `apps/tracedraw/src/ui/typography/files.rs` | MODIFICADO | Ponte com leitura limitada, escrita concorrente e prazo de 180 s. Limites de 64 MiB em stdout e 64 KiB em stderr. |
| `apps/tracedraw/lang/pt-BR.toml`, `apps/tracedraw/lang/en.toml` | MODIFICADO | Novos controles em português e inglês. |
| `scripts/typography/runtime.py`, `scripts/typography/studio.lock` | MODIFICADO | Coleta e instalação via pip com --require-hashes e SHA-256 por distribuição. |
| `scripts/typography/test_studio.py`, `scripts/typography/test_workshop.py` | MODIFICADO | Atualizadas expectativas da família de exemplo. |
| `scripts/typography/test_production.py` | CRIADO | Nove testes de regressão para os novos fluxos de produção. |
| `scripts/typography/windows_smoke.py` | CRIADO | Instala família de nome único, verifica HKCU, carrega via GDI privado e remove registro e arquivo em runner Windows hospedado. |
| `.github/workflows/typography-windows.yml` | MODIFICADO | Adiciona teste de registro e instalação temporária do FontForge 20251009 condicionada ao SHA-256 do instalador. |
| `scripts/typography/README.md`, `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md` | MODIFICADO | Documentação de uso, índice e acompanhamento de branch pelo fluxo de agentes. |
| `docs/agents/handoffs/2026-12-26-font-production.md`, `docs/agents/handoffs/2026-12-26-font-production.png`, `docs/agents/handoffs/2026-12-26-matriz.json` | CRIADO | Relatório, captura da aba e resumo da auditoria dos dois mestres. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** Usar índices da compilação TrueType evita confundir pontos quadráticos com controles de Bézier da página. Recalcular após mudar o desenho e revisar as instruções salvas. Preservar a largura automática para projetos antigos.
- **Alternativas descartadas** Importar XML arbitrário e executar scripts embutidos ampliaria a superfície de ataque. TTX é saída para análise. FontForge externo recebe TTF produzida pelo Studio.
- **Invariantes/Restrições** Conservar os quatro projetos de mestres separados e compatíveis em caracteres, ordem e tipos de pontos. Editar cópias das fontes. Preservar limites de processo, validação de hashes e restrição do teste de instalação a runners descartáveis.

## 4. Verificação e Evidências

- **Validado** Linux com Python 3.12 e FontForge 20230101, `../ff/prod/bin/python -m unittest discover -s scripts/typography`, 40 aprovados. Gerados TTF, OTF, WOFF, WOFF2, SFD e TTF com instruções. Testada cópia estática Roboto Flex wght 750. Instalação com hashes e pip check passou. Ambientes de teste temporários.
- **Validado** `cargo test --locked --offline -j2 -p tracedraw --lib -- --include-ignored --test-threads=1 typography menu_commands_are_listed_and_run_by_key the_menu_bar_lists_sixteen_menus_in_order` com dependências dev sem otimização e variáveis VECTOR_SHOTS e TYPE_TEST_VARIABLE. 15 aprovados, 5.370 filtrados, 45 avisos na compilação.
- **Validado** [Auditoria FontBakery universal offline](2026-12-26-matriz.json) por mestre, 72 PASS, 1 WARN de quantidade de contornos, 51 SKIP, 3 INFO, zero FAIL e ERROR. A Regular tinha seis falhas anteriormente. A construção modular mantém múltiplos contornos.
- **Validado** [Windows com hashes](https://github.com/alefe7z/Cdrtracedraw/actions/runs/52005550395), 38 aprovados e dois ignorados sem FontForge. Registro HKCU, carregamento privado GDI e remoção concluídos.
- **Validado** [Windows com FontForge](https://github.com/alefe7z/Cdrtracedraw/actions/runs/52005780632) em d275fd1c7, 40 testes em 7,522 s, todos aprovados, inclusive test_sfd e test_sfd_and_hints. Registro, carregamento e remoção novamente concluídos.
- **Não validado** Fontes CID reais, todos os subtipos CFF2, instalação no macOS, mouse e caneta no aplicativo Windows, suíte integral do CD Draw, auditoria completa de segurança.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Trocar contornos pode invalidar instruções, referências e métricas. A cópia variável alterada vira instância estática. Limites de processo e hashes não constituem isolamento. A consulta ao PyPI identificou GHSA-rr9w-vmjp-9cg9 em Pillow 13.0.0. O caminho PNG/JPEG usado aqui não chama ImageMath. Revisar também as [ressalvas de FontForge e bibliotecas Rust](2026-12-25-font-studio.md).
- **Pendências/Bloqueios** A edição numérica cobre 11 campos de OS/2, hhea e post. Hinting gráfico cobre alinhamento por eixo. Faltam edição geral de tabelas e bytecode, preservação variável CFF2 ao substituir glifos, todos os registros e camadas SFD, edição simultânea de mestres Glyphs, composição automática de sequências complexas e isolamento de arquivos não confiáveis. Python e FontForge continuam externos.
- **Próximo passo recomendado** Criar casos de referência CID e CFF2 variáveis redistribuíveis. Comparar contornos de glifos alterados e intactos nos extremos e centro de cada eixo antes de permitir saída variável editada. Validar mouse e caneta no Windows e revisar o aviso de contornos em tamanhos pequenos.
