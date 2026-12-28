# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** PARCIAL
- **Objetivo da Tarefa** Separar a instalação por usuário da conversão de fontes e detectar programas TrueType inválidos antes da exportação.
- **Escopo Afetado** CD Draw → Hub de tipografia → Criar fonte. Branch `codex/typography-hub`, base `7b742477d`. Auxiliares em `d8cae18c3`. Ver também o [relatório anterior](2026-12-27-font-workspace.md).

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/typography/studio.rs` | MODIFICADO | `panel` pede TTF com confirmed_install após a confirmação. Para sfd, hint e audit pede temporários explicitamente. |
| `apps/tracedraw/src/ui/typography/files.rs` | MODIFICADO | `convert` verifica a face gerada e chama `run_worker` novamente para instalar. O segundo processo usa Python -I -S e recebe só os bytes da fonte, sem o projeto ou caminho escolhido pelo arquivo. |
| `scripts/typography/install_font.py` | CRIADO | `validate_generated` verifica diretório, intervalos, tabelas, loca, glifos simples, prep e formato dos alinhamentos MDAP. `install_user` grava sem substituir arquivos e remove gravações incompletas ou com falha no registro. |
| `scripts/typography/build_family.py` | MODIFICADO | `studio` rejeita format=install. `check_program` verifica limites de pushes, blocos, pilha determinável, divisão literal por zero e pontos MDAP. `edit_binary` atualiza maxStackElements para o pico conhecido. |
| `scripts/typography/worker_guard.py` | MODIFICADO | `_linux_readonly` restringe escritas e execução em tarefas na memória. `_mac_profile` restringe rede e gravação. `restrict_worker` limita gravações Python, processos externos e operações de registro. Tarefas com temporários usam pasta privada. |
| `scripts/typography/test_isolation.py` | CRIADO | Cobertura de instalação isolada, recusa de dados inválidos, permissões, bytecode e integração com FontForge. |
| `scripts/typography/test_lab.py`, `scripts/typography/test_workshop.py`, `scripts/typography/windows_smoke.py` | MODIFICADO | Testes usam a nova fronteira de instalação. O teste descartável Windows passa pelo protocolo de dois processos. |
| `.github/workflows/typography-windows.yml` | MODIFICADO | Adicionado job mac-font-worker com Python 3.12 e fontTools verificado contra studio.lock. |
| `docs/agents/CONTEXT.md`, `docs/agents/handoffs/README.md`, `docs/agents/STATUS.md` | MODIFICADO | Índice e rastreio de commits. |
| `docs/agents/handoffs/2026-12-28-font-isolation.md` | CRIADO | Mudanças, resultados, restrições e pendências. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** Um pedido de conversão não deve instalar fontes. Apenas a ação confirmada no aplicativo inicia o segundo processo. O instalador usa a biblioteca padrão e não aceita projetos, pacotes ou caminhos de destino como entrada.
- **Alternativas descartadas** Evitar executar bytecode editado para decidir se é confiável. Fazer análise estática conservadora. Não conceder gravação geral a conversões que precisam apenas de memória.
- **Invariantes/Restrições** O instalador só admite TTF estática com as tabelas e programas gerados pelo Studio. Não instalar resultados do editor hexadecimal ou de assembly. A instalação é por usuário e nunca substitui um arquivo existente. Manter as operações de HKCU em teste real restritas ao runner Windows descartável.

## 4. Verificação e Evidências

- **Validado** Linux, `python -m unittest discover -s scripts/typography -v`, 64 testes, 59 aprovados e cinco ignorados por depender de FontForge, FontBakery e Windows. Um ensaio adicional de abertura de arquivo para escrita via libc em diretório temporário foi recusado pelo filtro nativo com EPERM. Nenhum arquivo foi criado.
- **Validado** [GitHub Actions, Windows](https://github.com/alefe7z/Cdrtracedraw/actions/runs/52278648206/job/161673111921), revisão `d8cae18c3`, 63 aprovados e um ignorado (seccomp do Linux) em 9,308 s. O teste test_guarded_fontforge passou. Registro HKCU e carregamento GDI privado foram confirmados e a fonte temporária removida. O teste Windows usa os dois processos Python, sem iniciar o aplicativo Rust.
- **Validado** Linux, `cargo --config 'profile.dev.package."*".opt-level=0' test --locked --offline -j2 -p tracedraw --lib -- --include-ignored --test-threads=1 typography menu_commands_are_listed_and_run_by_key the_menu_bar_lists_sixteen_menus_in_order`, com VECTOR_SHOTS e TYPE_TEST_VARIABLE. 19 testes aprovados em 16,80 s, 5.370 filtrados. git diff --check sem erros.
- **Não validado** O [job macOS](https://github.com/alefe7z/Cdrtracedraw/actions/runs/52278648206/job/161673111518) permanecia na fila do GitHub em 28/12/2026 às 10h49 UTC. Não houve uso manual do desktop Windows ou macOS. O teste de integração Windows exercita geração e instalação por scripts. A interface que despacha os dois processos está em `3232648ec`.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** O instalador rejeita tabelas ou instruções fora do conjunto gerado pelo Studio. Para outros formatos, usar a exportação. Máquinas Linux sem libseccomp não recebem a barreira nativa. As restrições de arquivos em Windows dependem em parte de eventos Python. A conta do sistema permanece a do usuário.
- **Pendências/Bloqueios** A análise de pilha deixa de inferir valores quando encontra fluxo dinâmico ou instruções com consumo variável. Não há garantia de segurança de programas arbitrários. Faltam a confirmação do perfil macOS e a validação manual em desktop. Bibliotecas nativas e ferramentas externas com temporários requerem avaliação adicional. Os limites linguísticos descritos no relatório anterior continuam valendo.
- **Próximo passo recomendado** Conferir o resultado do job mac-font-worker antes de distribuir para macOS. Se falhar, reproduzir no mesmo runner a inicialização do perfil e testar a criação apenas no diretório privado. Validar no desktop a confirmação de instalação e a preservação de uma fonte já instalada. Não executar bytecode de origem desconhecida como teste de segurança.
