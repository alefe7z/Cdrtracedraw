# Setor Silk Screen: os seis itens do dono no submenu Silk Screen

## Metadados
- **Data:** 2026-12-25
- **Agente:** Muse (subagente, a pedido do agente principal)
- **Branch:** `claude/silk-screen-sector`, publicada no GitHub a partir da `main` (código no commit `46b86476`; arquivos de idioma em envios separados pelo conector, pois juntos passam do limite de um envio só; o conteúdo de cada arquivo de idioma foi montado sobre a versão atual da `main`, com as 14 chaves novas acrescentadas no fim). Base de trabalho local: clone em 2bdfdc0 com as mudanças do Salvar como na árvore. **Merge:** PR #4 mergeado na `main` em 2026-12-26 por ordem do dono, commit de merge `0f385068734b45dfc7d5209b2cb789d11a11b66f`; Actions no head do PR: test, Windows, Linux e macOS x86_64 verdes, macOS arm64 cancelado, pacotes pulados; nenhum instalador gerado.
- **Commit base:** `2bdfdc0`
- **Arquivos principais:** `apps/tracedraw/src/silk_screen.rs` (novo), `apps/tracedraw/src/ui/menus.rs`, `apps/tracedraw/src/lib.rs`, 24 arquivos `apps/tracedraw/lang/*.toml`, `docs/behavior/silk-screen.md`, `docs/features.md`, `docs/agents/CONTEXT.md`

## Alterações

1. **CRIADO** `apps/tracedraw/src/silk_screen.rs` — O setor inteiro, seguindo o padrão do `border_grommet` (formas com id novo do motor, `Command::AddLayer` e `Command::AddShape` via `engine.run_batch`, camada própria por ferramenta):
   - `apply_marking` (Marcação Silk): 8 marcas de registro (círculo de 3 mm de raio + mira de 12 mm, cor Registration) nos cantos e nos meios das bordas da página ou da caixa da seleção, recuadas 10 mm (`MARK_INSET_MM`; um quarto do lado menor em área pequena). 16 objetos na camada "Silk Screen".
   - `apply_engraving_height` (Risco de altura de gravação de tela): retângulo da moldura do tamanho da página + linha horizontal a `ENGRAVING_HEIGHT_OFFSET_MM = 30.0` mm do topo (metade da altura em página curta), objetos comuns, selecionáveis e móveis.
   - `SCREEN_SIZES_CM` + `apply_screen_size` (Telas de Silk): 30x40, 40x50, 50x60, 60x70, 70x90, 80x100 cm; escolher um tamanho chama `App::resize_pages_about_centre`, o mesmo caminho do Layout > Trocar orientação, e marca `fit_pending`.
   - `apply_registration_template` (Registro / gabarito): moldura da área, cruz de centro (vertical e horizontal) e linha de base a 15 mm (`TEMPLATE_BASE_OFFSET_MM`) da borda inferior, na camada Silk Screen.
   - `apply_corner_marks` (Marcações de canto): 4 caminhos em L, 3 mm para fora dos cantos da área (`CORNER_OFFSET_MM`), braços de 10 mm (`CORNER_ARM_MM`).
   - `silk_halftone` + `apply_halftone` (Retícula / Degradê): `Effect::Halftone` com ponto redondo (pattern 0), uma cor (mode 2, preto), espaçamento 1 mm, ângulo 45°, aplicado pela via existente `App::set_layer_effect_on(Kind::Halftone, ...)`.
   - Testes novos no módulo: rótulos dos tamanhos, centros das marcas, 16 formas da marcação e nome da camada, moldura e linha da gravação (posição exata), tamanho virando tamanho da página, gabarito (4 objetos, linha de base e cruz), cantos fora da área, defaults da retícula e retícula caindo só na seleção.
2. **MODIFICADO** `apps/tracedraw/src/ui/menus.rs` — `studio_menu` deixou de ser o submenu vazio: Marcação Silk, Risco de altura de gravação, submenu Telas de Silk com os 6 tamanhos (via `item_label`), Registro / gabarito, Marcações de canto e Retícula / Degradê (desabilitado sem seleção). Chaves novas também em `NEW_IN_THIS_VERSION`. Testes atualizados: `studio_and_modules_holds_the_silk_screen_submenu` agora confere os seis comandos e seus caminhos, e `the_menu_bar_lists_fifteen_menus_in_order` não trata mais Studio e Módulos como menu sem comandos (só Animação segue vazio).
3. **MODIFICADO** `apps/tracedraw/src/lib.rs` — `mod silk_screen;`.
4. **MODIFICADO** 24 `lang/*.toml` — 14 chaves novas no fim de cada arquivo (`menu.studio.silk_screen.*` e `silk_screen.*`): texto real em en e pt-BR ("Marcação Silk", "Risco de altura de gravação de tela", "Telas de Silk", "Registro / gabarito", "Marcações de canto", "Retícula / Degradê"); nas outras 22 línguas, o texto em inglês com ` # mt`, como na mudança de 2026-12-16. "Silk Screen" não mudou.
5. **CRIADO** `docs/behavior/silk-screen.md` e linha nova em `docs/features.md` — comportamento, defaults e fórmulas do setor.
6. **MODIFICADO** `docs/agents/CONTEXT.md` — claim do setor Silk Screen.

## Decisões Técnicas e Invariantes (Não Quebrar)

- Nada de mock nem placeholder: cada item do menu cria objetos reais por comando, com undo, ou aplica a retícula pela via de efeitos existente. O item Retícula / Degradê é o único condicional (exige seleção), como o dono usa os demais menus.
- A altura de gravação é uma constante nomeada única (`ENGRAVING_HEIGHT_OFFSET_MM`, 30 mm), sem tela de opções nova; a linha é um objeto comum que o usuário move se quiser outro valor.
- Tamanho de tela não ganhou mecanismo paralelo: usa `resize_pages_about_centre`, o mesmo comando de trocar orientação/tamanho de página.
- A retícula não ganhou implementação nova: é o `Effect::Halftone` do `tracedraw_render::halftone` pela via `set_layer_effect_on`, então aparece no painel de efeitos de camada e pode ser ajustada ou removida lá.
- Cada ferramenta cria a sua camada "Silk Screen" (padrão do Border and Grommet, que cria camada nova a cada aplicação); as marcas usam `Color::Registration`, a cor que imprime em todas as separações, como nas marcas do `imposition`.
- Nenhum instalador foi gerado e nada foi publicado, conforme a ordem.

## Verificação e Evidências

- `cargo check -p tracedraw` (Rust 1.97.0): passou, sem avisos nos arquivos tocados (os 34 avisos são de código morto pré-existente em outros arquivos).
- `cargo check -p tracedraw --lib --tests`: **exit 0** — todo o código de teste, incluindo os testes novos do `silk_screen` e os testes de menu atualizados, compila e confere tipos.
- **Os testes não foram executados nesta VM:** a compilação do binário de testes do crate do aplicativo foi morta por falta de memória (OOM, SIGKILL no rustc) em duas tentativas (38 min e 40 min), mesmo com `-j 1`, `-C debuginfo=0`, codegen-units reduzidos e linker lld; a VM tem 6 GB e a troca (swap) extra não é permitida no contêiner. Os testes novos estão escritos e compilando; a execução fica para uma máquina com mais memória ou para o CI quando o dono publicar.
- `cargo build -p tracedraw` (binário de depuração, debuginfo 0 + lld): **passou** em 26 min.
- **Checagem visual em Xvfb** (scripts/visual/run.sh, app real dirigido por python-xlib): o submenu Silk Screen abre com os seis itens (Retícula / Degradê cinza sem seleção, como previsto); o submenu Telas de Silk mostra os seis tamanhos; clicar em Marcação Silk desenha as 8 marcas de registro na página A4 (cantos e meios das bordas) e o documento marca alteração. Capturas fora do repositório, em `~/workspace/projects/silk-screen-captures/`: `silk_open.png`, `silk_sizes.png`, `silk_marking_applied.png`.
- `git diff --check`: limpo nos arquivos tocados.

## Riscos, Pendências e Próxima Ação

- A execução dos testes unitários novos ficou pendente por memória desta VM (ver Verificação); rodar `cargo test -p tracedraw --lib silk` e os testes de menu numa máquina com mais memória antes de considerar o setor provado em teste.
- Próxima ação: o dono confere o setor na tela (as capturas mostram o menu e a Marcação Silk aplicada); publicar (branch e PR) só com a ordem dele.
