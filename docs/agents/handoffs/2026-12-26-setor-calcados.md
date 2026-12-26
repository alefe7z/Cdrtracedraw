# Setor Calçados: Gradeamento, Verificador de Produção e Ficha Técnica no submenu Footwear

## Metadados
- **Data:** 2026-12-26
- **Agente:** Muse (subagente, a pedido do agente principal)
- **Branch:** `claude/footwear-sector`, **somente local, não publicada** (sem push, sem PR, sem merge, sem instalador), a partir da `main` em `c6adcffd3` (que já inclui os PRs #3 e #4 mergeados).
- **Commit base:** `c6adcffd3`
- **Arquivos principais:** `apps/tracedraw/src/grading.rs`, `apps/tracedraw/src/production_check.rs`, `apps/tracedraw/src/tech_sheet.rs` (novos), `apps/tracedraw/src/lib.rs`, `apps/tracedraw/src/app.rs`, `apps/tracedraw/src/settings.rs`, `apps/tracedraw/src/ui/dialogs.rs`, `apps/tracedraw/src/ui/menus.rs`, 24 arquivos `apps/tracedraw/lang/*.toml`, `docs/behavior/grading.md`, `docs/behavior/production-check.md`, `docs/behavior/tech-sheet.md`, `docs/features.md`, `docs/agents/CONTEXT.md`

## Alterações

1. **CRIADO** `apps/tracedraw/src/grading.rs` — Gradeamento de tamanhos (Gradeamento) completo:
   - Mapa separável por ponto sobre os caminhos em espaço de página (`shape.transform * shape.local_path()`): o eixo do comprimento cresce pelo passo do sistema de ponto; o eixo transversal cresce por faixas via `cross_increment(t)`: faixa do topo (t < 0.25) usa o passo de altura, faixa do salto (t > 0.85) usa zero com "salto fixo" ligado (default), `smoothstep` mistura em 0.10 em cada fronteira, passo de largura no meio.
   - Sistemas de ponto como constantes pesquisadas: Francês 6.67 mm, Inglês e Americano 8.47 mm (meio ponto 0.5), Chinês (GB/T 3293) 10.0 mm, Personalizado em mm. Segmentos Masculino / Feminino / Infantil com perímetros da pesquisa (5.0 / 5.0 / 4.0 mm), largura inicial 3.33 mm (Francês), altura 1.0 mm por tamanho; todos os passos editáveis no painel.
   - Janela própria (`Option<Box<GradingState>>` no App, desenhada de `ui/dialogs.rs::show`, padrão da janela de exportação): sistema, segmento, tamanho base, faixa de/a, meios tamanhos, origem do gradeamento, espelho do par (reflexão sobre o centro da caixa conjunta da cópia), saída em grade numa página ou uma página por tamanho (com página de resumo), tabela de medidas resultante lida de uma única função `graded_extents` (a mesma do resumo e dos testes).
   - Presets nomeados: campo serde `grading_presets: Vec<GradingPreset>` nas Settings (padrão vazio, some na serialização quando vazio), salvar/apagar pela janela.
   - As cópias gradeadas viram formas Path novas em camada própria; os originais não são tocados. Um passo de undo por lote.
   - Testes no módulo: passos dos sistemas de ponto, regra das faixas e do salto fixo, espelho, medidas, grade e páginas aplicadas num App headless.
2. **CRIADO** `apps/tracedraw/src/production_check.rs` — Verificador de produção de facas (pré-voo), sem correção automática:
   - Reusa `tracedraw_tracecut::outlines` e `tracedraw_tracecut::measure::measure_object`, o mesmo código de medidas do TraceCut. Escopo: a página atual, ou a seleção quando existe. Cada achado tem botão que seleciona o objeto.
   - Checagens: (a) caminhos abertos; (b) geometria duplicada (caixa e área dentro da tolerância); (c) curvas apertadas abaixo do raio mínimo (default 1.0 mm, `MIN_BLADE_RADIUS_MM`); (d) linhas próximas entre formas diferentes abaixo da ponte mínima (default 2.5 mm, `MIN_GAP_MM`, por amostragem com teto de trabalho documentado `MAX_SAMPLES` para a interface não travar); (e) peças miúdas abaixo da área mínima (default 25 mm², `MIN_PIECE_AREA_MM2`). Limiares editáveis na janela.
   - A curva apertada exige uma sequência de pelo menos 3 vértices apertados seguidos (`TIGHT_RUN_MIN`): um vértice isolado é um canto, não uma curva (o raio circunscrito num canto de 90 graus é ~0.18 mm e não pode disparar o aviso).
   - Testes no módulo: caminho aberto, peça miúda, círculo de raio 0.5 mm, linhas a 1.0 mm, duplicada sem relatório em dobro, página limpa sem achados.
3. **CRIADO** `apps/tracedraw/src/tech_sheet.rs` — Ficha técnica automática:
   - Ajudantes públicos de formas de texto/retângulo/linha (usados também pela página de resumo do gradeamento, uma implementação só).
   - Nova página nomeada pela i18n, criada com `InsertPage` + `AddLayer`/`AddShape` num lote só (um passo de undo), e a página nova vira a atual: título, cabeçalho (nome do documento, data de hoje via `jiff`, campos em branco editáveis Material / Modelo / Responsável), tabela de toda forma fechada da página de origem (número, nome ou "Peça N", perímetro em mm, área em mm², quantidade 1) com medidas do `measure_object` do TraceCut, linha de totais e área de observações.
   - Testes no módulo: conteúdo e totais da ficha, ordenação vertical das linhas da tabela (cabeçalho acima da primeira peça, peças em ordem, total por último, sem sobreposição), página com duas peças lista as duas, textos e objetos abertos não são peças.
4. **MODIFICADO** `apps/tracedraw/src/ui/menus.rs` — submenu Footwear ao lado do Silk Screen em Studio e Módulos: Gradeamento (desabilitado sem seleção), Verificador de Produção, Ficha Técnica; chaves novas em `NEW_IN_THIS_VERSION`; o teste de linhas do menu Studio agora espera `["menu.studio.silk_screen", "menu.studio.footwear"]` e o teste do submenu Silk Screen confere também as três linhas do Footwear.
5. **MODIFICADO** `apps/tracedraw/src/lib.rs`, `app.rs`, `ui/dialogs.rs`, `settings.rs` — registro dos módulos, campos `grading` e `production_check` no App (boxed, pelo limite de pilha dos testes), desenho das duas janelas em `dialogs::show`, campo `grading_presets` nas Settings.
6. **MODIFICADO** 24 `lang/*.toml` — 86 chaves novas (`menu.studio.footwear*`, `grading.*`, `production_check.*`, `tech_sheet.*`): texto real em en e pt-BR; nas outras 22 línguas, inglês com ` # mt`. O teste `every_language_covers_english_keys` cobre a paridade.
7. **CRIADO** `docs/behavior/grading.md`, `docs/behavior/production-check.md`, `docs/behavior/tech-sheet.md` e três linhas em `docs/features.md` — comportamento, defaults, fórmulas, limites honestos e as divergências da pesquisa (6.66 do SENAI contra 6.67; perímetro inglês 6.35 teórico contra 6.0 prático; perímetro não é largura; faixa bebê 3 a 4 mm; altura do traseiro ~1 mm por tamanho; salto e biqueira não gradeiam; margens nunca gradeiam).

## Decisões Técnicas e Invariantes (Não Quebrar)

- Nada de mock nem placeholder: tudo passa por `tracedraw_core::Command` via `Engine::run`/`run_batch`, com undo; as medidas vêm do código do TraceCut, não de uma segunda implementação.
- Os números do gradeamento vêm da pesquisa encomendada pelo dono (relatório fora do repo, SENAI/SBRT e escolas ES/IT/DE/FR/ZH); onde as fontes divergem, a divergência está escrita no `docs/behavior/grading.md`, sem escolha silenciosa. 6.67 fica como constante nomeada e 6.66 anotado.
- Os limiares do verificador (1.0 mm, 2.5 mm, 25 mm²) são valores de prática de facas (raio de dobra de máquina 0.4 a 1.0 mm a 90 graus, detalhe mínimo ~3 mm, ponte mínima ~2.5 mm), não normas; estão nomeados como constantes e editáveis no painel, e o doc diz isso.
- O gradeamento não é escala: comprimento e transversal crescem por passos diferentes e por faixas; as cópias são contornos (Path), os originais ficam intactos; isso está documentado como limite conhecido.
- Margens e folgas nunca gradeiam: o motor gradeia a geometria como desenhada e o doc avisa para excluir margens desenhadas na peça ou tratá-las pela regra fixa.
- Nenhum instalador foi gerado e nada foi publicado, conforme a ordem.

## Verificação e Evidências

- `cargo check -p tracedraw` (Rust 1.97.0): passou, sem erros e sem avisos nos arquivos novos ou tocados (os 34 avisos do build são pré-existentes em outros arquivos).
- `cargo check -p tracedraw --lib --tests`: passou, sem erros (só 2 avisos pré-existentes em código de teste de outros arquivos); compila todos os testes novos dos três módulos, os testes de menu atualizados e o teste de paridade das 24 línguas.
- `cargo build -p tracedraw` (debug): passou; o binário real rodou nas capturas abaixo.
- **Checagem visual em Xvfb** (scripts/visual/run.sh, app real dirigido por python-xlib; foi preciso instalar `libxkbcommon-x11-0` na VM, sem a qual o app nem abre): capturas fora do repositório, em `~/workspace/projects/footwear-captures/`:
  - `05_footwear_submenu.png` — Studio e Módulos > Footwear com Gradeamento (cinza sem seleção), Verificador de Produção e Ficha Técnica.
  - `06_grading_dialog.png` — a janela de Gradeamento com os defaults da pesquisa (Francês, Masculino, comprimento 6.67, largura 3.33, altura 1.00, perímetro 5.00, salto fixo ligado) e a tabela de medidas 34 a 44.
  - `07_grading_applied.png` — a grade aplicada a um retângulo: o original e as 10 cópias crescendo na página.
  - `08_production_check.png` — o verificador sobre a página com 3 objetos: 2 problemas (caminho aberto; peça de 21.2 mm² abaixo do mínimo), cada um com botão Selecionar.
  - `09_tech_sheet.png` — a página Ficha Técnica gerada: cabeçalho com data 2026-12-26, tabela com Peça 1 (204.5 mm, 2508.6 mm²) e Peça 2 (143.1 mm, 1254.3 mm²), total 347.6 / 3762.9, caixa de observações.
  - A primeira captura da ficha técnica mostrou a primeira linha da tabela sobreposta ao cabeçalho (defeito de uma faixa no cálculo das linhas); o defeito foi corrigido em `tech_sheet.rs`, ganhou asserção de posição no teste e a captura foi refeita: a tabela final está correta.
- **Os testes unitários não foram executados nesta VM:** `cargo test -p tracedraw --lib -j1` foi tentado uma vez e a compilação do binário de testes foi morta por falta de memória (OOM kill) após ~6 min, o mesmo limite conhecido das tarefas anteriores (a VM tem 6 GB). Os testes novos estão escritos e compilando (check acima); a execução fica para uma máquina com mais memória ou para o CI quando o dono publicar.
- `git diff --check`: limpo.

## Riscos, Pendências e Próxima Ação

- A execução dos testes unitários novos depende do item acima; o código de teste compila e confere tipos, e o comportamento foi conferido no app real nas capturas.
- O gradeamento usa uma caixa conjunta única para a seleção inteira e faixas como frações dessa caixa; peças de um cabedal gradeadas juntas compartilham a mesma régua de faixas (limite documentado em `docs/behavior/grading.md`).
- A checagem de linhas próximas é por amostragem com teto de trabalho: desenhos enormes podem pular pares (limite documentado em `docs/behavior/production-check.md`).
- Próxima ação: o dono confere o setor nas capturas e na tela; publicar (push e PR) só com a ordem dele. Nada foi publicado e nenhum instalador foi gerado.
