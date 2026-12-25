# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status** PARCIAL. O Hub tem fluxos nativos e auxiliares opcionais. Não há paridade integral com os doze projetos, nem suporte a toda extensão tipográfica.
- **Objetivo da tarefa** Adicionar ao CD Draw um setor de composição, importação, variação e exportação de fontes, preservando as ferramentas existentes.
- **Escopo afetado** Branch `codex/typography-hub` a partir de `e16523f16618f8701c19488d0c71117f1abc0cd5` de `codex/vectorcraft-extension`. Menu superior após Studio e Módulos e antes de Animação. Nenhuma mesclagem automática na principal.
- **Guia de uso** [Abrir, variar e exportar](../../../scripts/typography/README.md). [Fontes de referência, versões, licenças, arquivos examinados e SHA-256](../../../references/typography/README.md).

## 2. Alterações Executadas (Diff Lógico)

| Alvo | Ação | Mudança |
|---|---|---|
| `apps/tracedraw/src/ui/typography.rs` | CRIADO | Source, Sample, Pen, compose, Proof, Hub, menu e show. Prova de até 256 caracteres, tamanho em pt, tracking por agrupamento, kern, liga, calt, smcp, onum, tnum, eixos variáveis, dados dos glifos, métricas padrão, verificação de glifos ausentes, SVG e inserção no centro como curva única. |
| `apps/tracedraw/src/ui/typography/files.rs` | CRIADO | Files, decode, load, controls, start, convert e save. Leitura em memória, escolha de face, conversão sob demanda no desktop e caixa de gravação. |
| `apps/tracedraw/src/ui/menus.rs` | MODIFICADO | all_menus de 15 para 16. MENUS_WITHOUT_DRAWING de 7 para 8. Teste de ordem atualizado para the_menu_bar_lists_sixteen_menus_in_order. |
| `apps/tracedraw/src/ui/mod.rs` e `apps/tracedraw/src/ui/control_commands.txt` | MODIFICADO | Registro de typography::show e menu.typography. Atalhos anteriores preservados. |
| `apps/tracedraw/lang/en.toml` e `apps/tracedraw/lang/pt-BR.toml` | MODIFICADO | 49 chaves adicionais por idioma sem exclusões. |
| `apps/tracedraw/src/help_shots.rs` | MODIFICADO | typography_shot aciona quatro comandos com Selawik e tema escuro. |
| `apps/tracedraw/Cargo.toml` e `Cargo.lock` | MODIFICADO | Rustybuzz 0.20.1 e Skrifa 0.44.0 agora diretos na aplicação. Mantido ttf-parser 0.25.1. |
| `.gitmodules` e `references/typography/{Glyphr-Studio-2,babelfont,font-manager,fontations,fontbakery,fontforge,fontra,fonttools,freetype,harfbuzz,rustybuzz,ttf-parser}` | CRIADO | Doze gitlinks opcionais com commits fixos. Os arquivos-fonte integrais são obtidos via git submodule update. |
| `references/typography/README.md` e `references/typography/notices/{rustybuzz,skrifa,ttf-parser}.txt` | CRIADO | Proveniência dos arquivos estudados e avisos MIT das bibliotecas de execução. |
| `ATTRIBUTION.md` | MODIFICADO | Referências a licenças e ferramentas externas. |
| `scripts/typography/font_io.py` | CRIADO | Entrada binária com opções JSON. FontTools extrai faces, materializa eixos, renomeia famílias, reduz cobertura, remove hinting e converte contêineres. |
| `scripts/typography/build_family.py` e `scripts/typography/check_proof.py` | CRIADO | Prototipagem de uma família Regular a partir de SVGs individuais e conferência de prova com FontTools, FreeType e HarfBuzz. |
| `scripts/typography/test_build_family.py` e `scripts/typography/test_font_io.py` | CRIADO | Testes de ida e volta, rejeição de entradas, seleção de face e proteção de saídas existentes do gerador. |
| `scripts/typography/README.md` e `scripts/typography/requirements.txt` | CRIADO | Fluxos e dependências opcionais FontTools 4.61.1 e Brotli 1.2.0. |
| `docs/agents/CONTEXT.md`, `docs/agents/STATUS.md` e `docs/agents/handoffs/README.md` | MODIFICADO | Estado, registro e índice. |
| `docs/agents/handoffs/2026-12-25-typography.md` | CRIADO | Handoff da entrega. |
| `docs/agents/handoffs/2026-12-25-typography-{hub,glyphs,audit,files}.png` | CRIADO | Capturas do aplicativo de teste com tema escuro. |

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- **Por que esta abordagem** O núcleo continua em Rust e usa o catálogo de fontes do editor. O auxiliar Python empacotado como texto é iniciado explicitamente para conversão, fora da thread gráfica, em modo isolado e sem executar shell. As cópias dos doze projetos foram baixadas como arquivos compactados, inspecionadas seletivamente e verificadas contra os gitlinks. Os arquivos temporários de distribuição foram descartados após a verificação. Não instalar os doze aplicativos no computador do usuário.
- **Alternativas descartadas** Incorporar os doze ambientes completos introduziria runtimes e obrigações de distribuição distintas. FontForge, Glyphr Studio, Fontra, Font Manager, FontBakery e Babelfont permanecem referências. FreeType e HarfBuzz são usados pela conferência externa. FontTools também participa da conversão. Fontations, Rustybuzz e ttf-parser têm integração nativa nas versões do Cargo.
- **Invariantes/Restrições** Não instalar uma fonte ao abrir. Limitar arquivos a 64 MiB. Nunca anunciar troca de contornos CFF por TrueType só por trocar extensão. O Hub exporta uma face TTF ou OTF conforme a estrutura e também WOFF ou WOFF2. O gerador experimental separado cria contornos de ambos os tipos a partir de SVG. O texto nativo recebe somente a família. A prova vetorial usa os ajustes de composição e é inserida por Command::AddShape. Manter as chaves de comandos com prefixo menu. para descoberta pelo catálogo. Não remover informações de licença das fontes.

## 4. Verificação e Evidências

- **Validado** 12 downloads por commit, inspeção de arquivos de código e de licença, comparação dos 12 gitlinks e das 49 novas chaves por idioma. A verificação de metadados Cargo offline para todas as plataformas encontrou android-activity ausente no cache. `cargo metadata --locked --offline --filter-platform x86_64-unknown-linux-gnu --format-version 1` passou para Linux.
- **Validado** `python3 -m unittest discover -s scripts/typography` com Brotli disponível, seis testes aprovados. `python3 scripts/typography/check_proof.py` mediu 20 glifos, avanço de 158,461 mm a 48 pt, UPM 2048 e 369 glifos na fonte Selawik. O gerador experimental criou e reabriu TTF, OTF, WOFF e WOFF2 de dois SVGs originais. ABBA em TTF e OTF retornou 54,187 mm em ambos. No auxiliar Python, Inter variável foi fixada em peso 760, reduzida a Abé e convertida para sfnt, WOFF e WOFF2. A leitura confirmou três pontos Unicode, peso 760 e ausência de fvar.
- **Validado** Implementação `0d600a107`. A primeira execução falhou no catálogo por usar chaves fora do prefixo menu. Após corrigir para menu.type.*, a bateria final teve 41 aprovados, 0 falhas e 5.338 filtrados em 33,79 s. A integração Rust com o processo Python testou WOFF com renomeação, subconjunto e reabertura. O teste com [Inter variável](https://github.com/google/fonts/tree/main/ofl/inter) encontrou mudança no contorno e reabriu a instância com peso 760 e zero eixos variáveis. O arquivo de Inter foi usado apenas no teste. Confirmados inserção de curva com desfazer e refazer, recusa de caractere ausente, entrada inválida e menu de 16 itens. A interface registrou os mesmos 20 glifos e 158,461 mm do teste independente. O teste typography_variable retorna antecipadamente se TYPE_TEST_VARIABLE estiver ausente. Reprodução no ambiente desta tarefa:

```sh
TYPE_TEST_VARIABLE=/workspace/work/type/flex.ttf VECTOR_SHOTS=/workspace/work/type CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo --config 'profile.dev.package."*".opt-level=0' test --locked --offline -j2 -p tracedraw --lib -- --test-threads=1 --include-ignored typography the_menu_bar_lists_sixteen_menus_in_order menu_commands_are_listed_and_run_by_key shortcuts_of_the_users_run_menu_commands font_sampler::tests mechanical::tests vector_repeat::tests vector_inspect::tests vector_screen::tests ui::motion
```

| [Composição](2026-12-25-typography-hub.png) | [Arquivos](2026-12-25-typography-files.png) |
|---|---|
| ![Composição](2026-12-25-typography-hub.png) | ![Arquivos](2026-12-25-typography-files.png) |
| ![Glifos](2026-12-25-typography-glyphs.png) | ![Diagnóstico](2026-12-25-typography-audit.png) |

- **Não validado** Suíte integral, desempenho, Windows/macOS, Android, cliques nas caixas de arquivo do sistema, coleção OTC real, WOFF2 pelo processo do desktop com Python isolado e troca de formatos com todos os editores externos. Brotli 1.2.0 foi instalado em diretório temporário de teste. A falha anterior de font_size_popup no teste global de menus não foi investigada de novo.

## 5. Riscos, Pendências e Próxima Ação

- **Efeitos colaterais potenciais** Renomear, remover hinting ou reduzir glifos pode afetar nomes localizados, tabelas especiais ou qualidade em tamanhos pequenos. Trabalhar com cópias de fontes confiáveis e licenciadas. O ambiente Python da máquina de destino deve ter FontTools e, para WOFF2, Brotli. O processo não tem limite rígido de tempo e o teto de 64 MiB de arquivo não limita o pico de RAM.
- **Pendências/Bloqueios** Editor de nós dentro de glifos e persistência no arquivo original, pares de kerning por classe, edição manual de tabelas, mestres de variação, escrita de coleções TTC/OTC, suporte a UFO, Glyphs, SFD, Type 1, integração direta dos outros seis projetos e instalação autônoma do conversor seguem em aberto. O script SVG é experimental. Não há geração completa de família dentro da janela.
- **Próximo passo recomendado** Empacotar o conversor para Windows com verificação de disponibilidade e criar um teste de importação, alteração e gravação pelo seletor. Depois implementar um editor de glifos sobre cópias e validar em FontBakery.
