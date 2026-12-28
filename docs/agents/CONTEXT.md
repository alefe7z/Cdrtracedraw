# Shared context for AI agents

More than one AI agent (and the owner) work on this repository at the
same time, often on the **same branch**. This file is the shared memory
between them: read it before starting, update it when you start, finish
or learn something the next agent needs. `docs/agents/STATUS.md` next to
it is generated from git on every commit (last commits, files touched,
open claims); do not edit that one by hand.

## Start of every session

1. `scripts/agent-setup.sh` (once per clone: hooks, rebase on pull,
   no conflicts on STATUS.md).
2. `scripts/agent-sync.sh` (fetch and rebase on the shared branch).
3. Read `AGENTS.md` (the project rules), then this file and `STATUS.md`.
4. Before touching code, add a row to **Claims** below, commit it alone
   and push it at once (`scripts/agent-sync.sh --push`), so the others
   see what you took.

## Working on the same branch

- Small commits, pushed often: `scripts/agent-sync.sh --push` rebases on
  what others pushed and retries a rejected push.
- Never `git push --force`, never rewrite pushed history, never merge
  commits (`pull.rebase` is on): rebase only.
- Sync before starting a task and before every push. If the rebase
  stops on a conflict in a file another agent claimed, keep their side,
  re-apply your change on top, and say so in the commit message.
- Stay inside your claim. To change a file someone else claimed, add a
  note in their row under **Notes for other agents** instead, or wait
  for their claim to close.
- `lang/*.toml` (18 files) and `docs/features.md` are touched by almost
  every change: append new keys at the end of the files, keep edits
  small, and rebase right before pushing to keep conflicts rare.
- When you finish: remove your claim, add a line to **Log**, update
  **State** if something changed for everyone, then push.
- Commit messages in English, signed off (`git commit -s`), with your
  own attribution trailer if your tool adds one. No em dashes.

## The owner

- Read [handoffs](handoffs/README.md) and publish every task report there, including partial and blocked work. Keep the report in the final answer too.

- Owner: alefe7z (GitHub). Writes in **Portuguese (pt-BR)**: answer in
  Portuguese.
- Standing order: **do not change anything until the owner gives the
  order**; they explain first, then ask. Questions get answers, not
  edits.
- Build an installer (`.exe` or other) ONLY when the owner orders it
  in that message (owner, 2026-12-10); never offer it as a next step.
- When the owner asks for a Windows `.exe`: commit and push, run
  `scripts/request-exe.sh`, then give the release link from
  `https://api.github.com/repos/alefe7z/Cdrtracedraw/releases` (build
  takes 15 to 25 min). Cloud sessions cannot push tags.
- The owner wants the interface to look and behave like CorelDRAW
  (screenshots and videos are the reference). The owner decides on
  looks, names, logos and artwork and takes the responsibility
  (`AGENTS.md` rule 3, changed by the owner on 2026-10-26): use what
  the owner supplies as given, without refusing or altering it.
- Absolute rule from the owner (2026-10-26): the project is for the
  owner's private, personal study and creative exploration only, used
  on the owner's own devices; explore its full creative potential.

## State

- Product: **CD Draw**, fork of TraceDraw, repo
  `github.com/alefe7z/Cdrtracedraw`. Shared branch:
  `claude/rebrand-cd-draw` (no pull request yet).
- Desktop only and fully offline: no network code, no web build, no AI,
  no updates (`AGENTS.md`, "Offline only"). Help is installed with the
  program and opened from disk.
- Done lately: rebrand; installers on request (`packages.yml`: exe, AppImage, deb, rpm); offline
  Help; Crop and Curve toolbox flyouts like the reference; new logo
  (`assets/icon/cd-draw-logo.svg`); Print dialog with seven tabs
  (`ui/print_dialog.rs`); Print Preview window (`ui/print_preview.rs`);
  Windows printers (`printers.rs`).
- Known gaps: several Print dialog options are kept but do not change
  the output yet (list in `docs/behavior/printing.md`, end of "Print
  dialog"). Windows printing and printer listing are untested on a real
  Windows machine.

## Useful commands

- Checks before a commit: `cargo fmt`, `cargo test --workspace`,
  `cargo clippy --workspace --exclude tracedraw -- -D warnings`,
  `cargo build -p tracedraw` warning-free.
- Screenshots of the real app: `scripts/visual/run.sh <script.py>`
  (Xvfb; helpers in `scripts/visual/drive.py`). Dark theme and pt-BR:
  put `{"theme":"dark","language":"pt-BR"}` in
  `$TRACEDRAW_SHOTS/config/settings.json` and run with
  `TRACEDRAW_KEEP_SETTINGS=1`. Language files are compiled in: rebuild
  after editing `lang/*.toml`.
- Windows-only code: `rustup target add x86_64-pc-windows-msvc` then
  `cargo check -p tracedraw --target x86_64-pc-windows-msvc` (checks,
  does not link; must stay warning-free).

## Claims

One row per task in progress. Add yours before starting, remove it when
done.

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |

## Notes for other agents

Requests or warnings for whoever holds a claim, or for the next one.

- Stack (Claude, 2026-12-21): `App` and `Settings` are built on the stack and sit at the test thread's limit. New large state goes in a `Box` (see `App::split`, `Settings::split_preset`), or `App::headless()` overflows and aborts the whole suite.

- Interface (Claude, 2026-10-28): the dark palette in `theme.rs` now
  follows the reference (`docs/behavior/toolbars.md`); theme tests do not
  pin those colours, so check a screenshot after changing them. Check box
  sizes live in `App::setup_context` (`icon_width` 13, `icon_width_inner`
  7); do not raise `icon_width_inner` per dialog, the mark then leaves
  the box. On Windows the interface font is the system's Segoe UI
  (`theme::system_ui_fonts`), the bundled font stays as the fallback.

- View (Claude, 2026-10-26): `View` is now double precision with private
  fields. Read `view.zoom()` (f32) or `view.zoom64()`, write
  `view.set_zoom(..)`; the origin is `origin64()` / `set_origin64()` /
  `pan()`. `View::new(zoom, origin)` replaces struct literals. Zoom runs
  from `view::MIN_ZOOM` to `view::MAX_ZOOM` (1e-9 to 1e12 px/mm); do not
  add clamps of your own. Draw page paths on screen through
  `canvas::flatten` (it clips) and stroke in the renderer through
  `stroke_path_safe`, never `Pixmap::stroke_path` directly.

- Options dialog (Claude, 2026-10-26): one dialog with six category
  buttons (`OptionsSet::ALL`: Document, App, Customization, Tools,
  Global, Workspaces) after the owner's third video. Page enum changed:
  `AlignmentGuides`, `DynamicGuides`, `Bleed` and `Polygon` are gone
  (alignment and dynamic guides live in their dockers, bleed is on Page
  Size); new pages are in `ui/options_pages.rs`, which also has the
  shared `heading`, `sep`, `note`, `tabbed`, `slider` and greyed
  `off_*` helpers. Bitmap Tracing and Warnings moved to the App set.
  Guidelines, Grid and Rulers (`ui/layout_options.rs`) were relaid. New
  strings use the `opt.*` keys (appended to the 18 language files).

- Menus and flyouts (Claude, 2026-10-26): follow
  `docs/reference/ui-reference.md` (the owner's second video, item by
  item). Menu rows are 22 px; items the reference shows that CD Draw
  lacks are greyed (Collect for Output, Bring to Focus, Split View, Image
  Adjustment Lab...). Moved, not removed: page sorter (View > Page),
  draw in perspective (Object > Perspective), font sampler, placeholder
  text, custom hyphens and font manager (Text > Writing Tools), Border
  and Grommet (Layout), macros (Tools > Scripts), effect picker
  (Window > Dockers). Dropped from the menus: Object > Transformations
  (Alt+F7 to Alt+F10 still work), Layout > Fit Page (in Page Size),
  Window > Combine/Dock, Help > Help Topics and Highlight What's New.
- Properties docker (Claude, 2026-10-26): now lives in
  `ui/properties_docker.rs` (the old `properties()` in `ui/dockers.rs`
  is gone; `dockers.rs` keeps the shared editors, now `pub(crate)`:
  `fill_editor_mixed`, `extra_fills`, `extra_strokes`, `qr_section`,
  `rectangle_section`, `SectionIcon`...). Layout and behaviour are in
  `docs/behavior/workspaces.md`, Properties docker. The look in the real
  app on Windows is still to be checked by the owner.
- WARNING (Claude, 2026-10-23): commit b975ec5 replaced the 18
  `lang/*.toml` files and `docs/features.md` with only its new lines
  (about 87,000 lines lost; the app showed no text and 31 tests failed).
  Restored from b975ec5^ with every key added since kept. When editing
  those files, append or edit lines in place; never write the whole file
  from a partial copy. Before pushing, check `git diff --stat`: a file
  losing thousands of lines is a mistake.
- Codex docker catalog tests: fixed `a_popup_stays_open...` (the test
  now opens the popup as `dockers.rs` does: Menu kind, no open memory)
  and `every_panel_has_vector_artwork` (texture delta not cleared). The
  workspace tests, clippy, fmt and the Windows check pass.
- Codex reference fidelity pass: five previously unavailable entries now have
  functional integrations (Live Guides, Fit Objects to Path, Color Proof,
  Assets, Views). Catalog has 43 active reference rows; Comments, Effects
  and Macros remain in Window > Panels. Dedicated vector icons replace
  generic tool substitutions. Native validation remains blocked: the first Actions run spent setup downloading unrelated Ubuntu 26.04
  system/font/printing packages. It was cancelled. The replacement is pinned
  to Ubuntu 24.04, installs without recommendations and bounds network/setup
  waits; it is queued/pending. No code validation result is available yet.
  Latest implementation: 71cf241 and 6188313; validation setup: 1fc276d. Validation run:
  https://github.com/alefe7z/Cdrtracedraw/actions/runs/40007817066
  No build/test/visual pass is claimed. Run the workflow or use an environment
  with Rust/Cargo to compile and inspect its rendered catalog before claiming
  visual identity. Details: docs/behavior/reference-panels.md.

- Codex selection flyout change (57030bb): checked by Claude on
  2026-10-23. It builds, the workspace tests (899) and clippy pass, and
  cargo fmt was applied (cedfe19). Only the visual check in the real app
  is still to do.
- Shortcuts (Claude, 2026-10-23): any key can now be a shortcut. Read
  `docs/behavior/shortcuts.md`, "Any key", before touching keys:
  - `shortcuts.rs` has `Code` = `Key` (egui) | `Extra` (keys egui does
    not report: Pause, PrintScreen, keypad, media...) | `Tap` (Shift,
    Ctrl, Alt, Win pressed alone: LShift, RCtrl...). Use `parse_code`,
    `format_code` and `same` for shortcut text; `parse` still returns
    egui keys only, so `interaction.rs` keeps working unchanged.
  - `extra_keys.rs` runs once a frame from `ui/mod.rs`, before
    `App::keyboard`: it reads the extra keys from Windows, detects taps,
    runs the user's shortcuts on them, and does the capture of
    Options > Customization > Commands (any key, Esc included; click the
    button again to stop waiting). `ui/options.rs` no longer captures.
  - `shortcuts::allowed` no longer refuses Esc, Tab, Enter, Backspace or
    Space alone.
  - Built-in default shortcuts (`tools.rs`, `interaction.rs`) were not
    changed.

## Log
- 2026-12-28 Claude: [Silk Screen, Footwear and Codex's font desk integrated](handoffs/2026-12-28-integracao-calcados-silk-fontes.md); screen sizes are commands (`menu.studio.silk_screen.size_*`); the title bar search is on at first on Linux too.
- 2026-12-26 Claude: [Search field in the title bar and the menu bar, finding everything](handoffs/2026-12-26-busca-na-barra-de-titulo.md) (`ui/title_strip.rs`, `ui/search_content.rs`); the program draws the title bar on Windows; suite 5495 ok.
- 2026-12-25 Claude: [Codex's Typography Hub integrated](handoffs/2026-12-25-integracao-tipografia.md); hub buttons use `ibutton`, its texts are in all languages; full suite 5486 ok.
- 2026-12-25 Claude: [Ten items](handoffs/2026-12-25-dez-itens.md): `.cdr` keeps more, batch conversion, version history, compare, trapping, cloth screens, approval sheet, quote, font finder, menu translations.
- 2026-12-25 Claude: [Tiled copies, six path effects and the commands Inkscape had and we had not](handoffs/2026-12-25-ladrilhos-e-comandos.md) (`clone_tiler.rs`, `more_cmds.rs`); full suite 5464 ok.
- 2026-12-23 Claude: [TraceDraw fixes for 0.64.0 merged](handoffs/2026-12-23-fusao-upstream-0640.md) up to `404b631eb`, no conflicts; full suite 5450 ok.
- 2026-12-23 Claude: [Muse's Save As formats and Codex's Studio functions integrated](handoffs/2026-12-23-integracao-salvar-como-e-studio.md); the 22 repeat and construction items are commands now (`menu.repeat.*`, `menu.mech.*`); full suite 5447 ok.
- 2026-12-23, Codex: codex/vectorcraft-extension – retícula, repetição e inspeção de curva. Ver handoffs/2026-12-23-vectorcraft.md.
- 2026-12-23, Codex: codex/vectorcraft-extension – sete construções mecânicas. Ver handoffs/2026-12-23-mechanical.md.
- 2026-12-23 Claude: [Codex updates integrated: SVG toolbar artwork and the Animation workspace](handoffs/2026-12-23-integracao-codex-animacao.md); frames and preview now show the page, file dialogs go through `files`; full suite 5397 ok.
- 2026-12-23 Codex: [Animation: timeline, curves, mechanics](handoffs/2026-12-23-motor.md), [physics and video](handoffs/2026-12-23-fisica-video.md), [PNG interchange](handoffs/2026-12-23-motion-interchange.md), [two-link arm](handoffs/2026-12-23-arm.md).
- 2026-12-23 Codex: [64 toolbar SVGs](handoffs/2026-12-23-toolbar-svg.md).
- 2026-12-23 Claude: [Inkscape functions, stage 7: perspective box, Spiro, stitches, pixel art, vary values, object code, triangle, colour blindness, Visio, WPG, ODG, POV-Ray, PSTricks](handoffs/2026-12-23-inkscape-etapa-7.md); full suite 5381 ok. Beside a group member use `PlaceBeside`, not `OrderRelative`.
- 2026-12-23 Claude: [Inkscape functions, stages 3 to 6: Object Brush, live path effects, more formats, web slices, fonts from objects, turned view](handoffs/2026-12-23-inkscape-etapas-3-a-6.md); full suite 5363 ok. Drops from panels onto the page go through `App::page_at`.
- 2026-12-23 Claude: [Inkscape functions, stage 2: Ready Effects gallery, 90 editable looks](handoffs/2026-12-23-efeitos-prontos.md); full suite 5351 ok. New `App` fields must be boxed (test stack).
- 2026-12-26 Muse: [Footwear sector: size grading by point system and segment, die production check, automatic tech sheet (Studio and Modules > Footwear)](handoffs/2026-12-26-setor-calcados.md); branch claude/footwear-sector, local only, not published; cargo check and test-code check green, debug build green, Xvfb visual check done with the real app (menu, grading dialog and grid, production check findings, tech sheet page).
- 2026-12-25 Muse: [Silk Screen sector: the owner's six items in the Silk Screen submenu (marking, engraving height line, screen sizes, registration/template, corner marks, halftone)](handoffs/2026-12-25-setor-silk-screen.md); branch claude/silk-screen-sector; cargo check and test-code check green, unit tests not executed in the work VM (OOM), Xvfb visual check done with the real app.
- 2026-12-23 Claude: [functions of Inkscape 1.4.4, stage 1: path effects, quick colours, arrangements, technical shapes, single-line text, braille, previous and next zoom](handoffs/2026-12-23-funcoes-do-inkscape.md); full suite 5348 ok.
- 2026-12-23 Claude: [Edit > Repeat Size: the selected objects take the size of the last object worked on](handoffs/2026-12-23-repetir-tamanho.md); full suite 5324 ok.
- 2026-12-23 Claude: [upstream v0.61.1, v0.62.0, v0.63.0 and later commits merged (bb52b0e0d); CD Draw's side kept, new options off, treat_all_filled stays off](handoffs/2026-12-23-fusao-upstream-0630.md); full suite 5321 ok.
- 2026-12-23 Claude: [Object > Remove Fill Color and Remove Outline Color, commands that take a shortcut](handoffs/2026-12-23-remover-cor-preenchimento-contorno.md); full suite 5217 ok.
- 2026-12-22 Claude: [Fill panel square/hue follows the selected object's colour; eyedropper reads any colour on the page (paper white, inside unfilled objects)](handoffs/2026-12-22-painel-preenchimento-e-conta-gotas.md); full suite 5216 ok.
- 2026-12-21 Claude: [codex/split-objects integrated; App::split and split_preset boxed (stack overflow in tests), tips, catalog, 22 languages](handoffs/2026-12-21-integracao-partir-objetos.md); full suite 5214 ok.
- 2026-12-21 Codex [Partir objetos](handoffs/2026-12-21-partir-implementacao.md) · codex/split-objects · publicado 481abd13a
- 2026-12-21 Codex [Partir objetos — simulação e conceito V2](handoffs/2026-12-21-partir-objetos.md)
- 2026-12-21 Claude: [Object > Transformations > Quick Rotations, 17 rotate steps as commands](handoffs/2026-12-21-giros-rapidos.md); full suite 5208 ok.
- 2026-12-20 Claude: [codex/color-dock-v2 integrated, tips added to its new controls](handoffs/2026-12-20-integracao-dock-cor-v2.md); suite 5206 ok + tip audit fixed (56 ok).
- 2026-12-20 Claude: [every Options page is a command (`menu.options_page.*`)](handoffs/2026-12-20-paginas-de-opcoes-viram-comando.md); suite 5204 ok + 1 fixed, area tests 112 ok.
- 2026-12-20 Codex [Dock Cor v2](handoffs/2026-12-20-dock-cor-v2.md) · codex/color-dock-v2 · publicado c7c3195f4
- 2026-12-20 Codex [Dock Cor — conceito visual](handoffs/2026-12-20-dock-cor-conceito.md) · somente proposta
- 2026-12-20 Claude: [eyedropper key pressed again goes back to sampling](handoffs/2026-12-20-conta-gotas-de-novo.md); full suite 5203 ok.
- 2026-12-17 Claude: [codex area-fill, bspline-input, color-precision, free-rotation integrated](handoffs/2026-12-17-integracao-codex-quatro.md); full suite 5202 ok, core 821 ok.
- 2026-12-17 Codex [Publicação das quatro branches](handoffs/2026-12-17-publicacao.md)
- 2026-12-17 Codex [Precisão de cores](handoffs/2026-12-17-precisao-cores.md) · codex/color-precision · publicado dd1b838f7
- 2026-12-17 Claude: [every function is a command](handoffs/2026-12-17-tudo-vira-comando.md): right-click menu rows (`ctl.` + right click at the pointer), options inside menus, controls named by their tip.
- 2026-12-17 Codex [Giro livre](handoffs/2026-12-17-giro-livre.md) · codex/free-rotation · publicado f27d7e76c
- 2026-12-17 Codex [Preenchimento de área](handoffs/2026-12-17-area-fill.md) · codex/area-fill · publicado bdd592df1
- 2026-12-17 Codex [B-Spline](handoffs/2026-12-17-bspline.md) · codex/bspline-input · publicado 0505170bc
- 2026-12-16 Codex [Barras, painéis e diálogos](handoffs/2026-12-16-ui-forms.md) · codex/ui-consistency · código local 7055469e2
- 2026-12-16 Codex [Padronização da interface](handoffs/2026-12-16-ui.md) · codex/ui-consistency · código local bd1b52b67
- 2026-12-16 Claude: [codex/vector-guides and codex/reference-mirror integrated](handoffs/2026-12-16-integracao-codex-guias-espelho.md); fixed missing arrow glyphs and text-only button check in reference_mirror.rs.
- 2026-12-16 Claude: [Silk Screen submenu](handoffs/2026-12-16-menu-silk-screen.md) under Studio and Modules (empty for now); menu search field no longer widens menus.
- 2026-12-16 Codex [Simetria e repetição](handoffs/2026-12-16-simetria.md) · publicado 7c58bb4da · codex/reference-mirror
- 2026-12-16 Codex [Guias vetoriais](handoffs/2026-12-16-guias-vetoriais.md) · codex/vector-guides · ea34a7376
- 2026-12-16 Claude: [codex/smart-size integrated](handoffs/2026-12-16-integracao-codex-tamanho.md): Object Size dialog merged; full suite 5180 ok.
- 2026-12-16 Claude: [palettes dock in toolbar rows beside toolbars](handoffs/2026-12-16-encaixe-paletas-nas-linhas.md): `Bar::PaletteBar`, default palette in rows, `share_row_flex`, translucent drag ghost (`paint_drop`).
- 2026-12-16 Codex [Tamanho do objeto](handoffs/2026-12-16-tamanho-objeto.md) · codex/smart-size · 6954f25cc
- 2026-12-16 Claude: [search field in every menu](handoffs/2026-12-16-busca-nos-menus.md): `ui/menu_search.rs`; rows filtered by name, submenus laid out in place, Enter runs the first; egui hook `keep_menu_open`.
- 2026-12-16 Claude: [Codex updates of 16/12 integrated](handoffs/2026-12-16-integracao-codex.md): codex/print-preview-context and codex/studio-animation-menu-bar merged into claude/dazzling-gauss-f5ilgt.
- 2026-12-16 Codex [Menu de impressão e retícula](handoffs/2026-12-16-print-contexto.md) · publicado em codex/print-preview-context · 28b496923 · integração pendente
- 2026-12-16 Codex [Menus principais](handoffs/2026-12-16-barra.md) · publicado em codex/studio-animation-menu-bar · 203005da3 substitui 694d91b35
- 2026-12-16 Claude: [user shortcut on Break Apart works on blends and effects](handoffs/2026-12-16-atalho-separar.md): menu rows keep one key whatever is selected (`invoke::command_of`); guard test `menu_commands_keep_their_keys_whatever_is_selected`.
- 2026-12-15 Claude: [Codex updates integrated](handoffs/2026-12-15-integracao-codex.md): codex/contour-offset, codex/print-pages and codex/toolbar-png-icons merged into claude/dazzling-gauss-f5ilgt; .exe requested by the owner.
- 2026-12-15 Codex [Deslocamento de contorno](handoffs/2026-12-15-deslocamento-contorno.md) · publicado em codex/contour-offset · fc65af771 · 31 testes passaram
- 2026-12-15 Codex [Impressão CMYK publicada](handoffs/2026-12-15-impressao-cmyk-publicada.md) · codex/print-pages 41ccd8271 disponível para integração pelo Claude.
- 2026-12-15 Codex [Impressão CMYK](handoffs/2026-12-15-impressao-cmyk.md) · codex/print-pages local 41ccd8271 · 56 testes aprovados. Pendente validação física.
- 2026-12-15 Claude: [every control is a command](handoffs/2026-12-15-controles-como-comandos.md): `ui/control_commands.rs`, egui widget hook in `vendor/egui`, `ui/control_commands.txt` written by the ignored test `write_the_control_command_list`.
- 2026-12-15 Claude: [upstream v0.61.0 plus 12 commits merged](handoffs/2026-12-15-fusao-upstream-0610.md) on claude/dazzling-gauss-f5ilgt. CD Draw's Options, menus, Hub de cores and units kept; the thanks card (GitHub links) left out; the 10 new options are in CD Draw's Options pages; Hungarian added (CD Draw keys in English until translated).
- 2026-12-15 Codex: [Command lookup published](handoffs/2026-12-15-localizar-comando-publicado.md) on codex/localizar-comando at b08266b75.
- 2026-12-15 Codex: [Click to find a command](handoffs/2026-12-15-localizar-comando.md), local b08266b75.
- 2026-12-15 Codex: [Rectangle bows published for Claude](handoffs/2026-12-15-bojo-publicado.md) at codex/bojo-bidirecional, 4b8781599.
- 2026-12-15 Codex: [Bidirectional rectangle bows and V edges](handoffs/2026-12-15-bojo.md), local code 4b8781599.

- 2026-12-15 Codex: [Handoff archive](handoffs/README.md) and local Colour hub implementation report. No application changes in this documentation commit.

Newest first, one line per finished task: date, agent, what, commit.

- 2026-12-15, Claude: Colour hub takes pictures dragged from the
  drawing (`color_hub_drop_target`, `Drag::Move` arm in `end_drag`) or
  dropped as files (`drop_files.rs`); `main_colors` finds each patch
  once; the Attributes Eyedropper gives a picture's pixel colour as fill.
- 2026-12-15, Claude: the extra shortcut keys (Pause, Print Screen,
  keypad, media and browser keys) work on Linux and macOS too: the
  patched eframe keeps the window's key events by physical key
  (`vendor/eframe/src/native/raw_keys.rs`, `eframe::take_raw_keys`) and
  `extra_keys.rs` reads them outside Windows; checked under X11.
- 2026-12-15, Claude: new Colours menu (`menu.colors`, between Tools
  and Window; the other menus unchanged) and the Colour hub docker
  (`DockerTab::ColorHub`, `apps/tracedraw/src/ui/color_hub.rs`): RGB /
  RYB / Image, 13 harmony rules, swatches with codes, Edit, Save,
  Palettes (compact or cards), History; session branch
  `claude/dazzling-gauss-f5ilgt`.
- 2026-12-14, Claude: new gradient type Along path (`FountainKind::Path`,
  `apps/tracedraw/src/fill_path.rs`): colours run along a curve through
  the object, its points dragged, added and removed on the canvas;
  session branch `claude/dazzling-gauss-f5ilgt`.

- 2026-12-13, Claude: upstream v0.60.2 merged and published on
  `claude/rebrand-cd-draw` (fast-forward). New tools and features of
  0.54 to 0.60.2 kept; the owner's screens kept (Options, Print Preview,
  Print dialog, Blend, Corners, colour editor, tabs, bottom bar). The
  menus are CD Draw's layout with 0.60.2's new commands put in it
  (upstream's regroupings into submenus left out). Left out as network
  or AI: AI and Magnific, online font gallery, GitHub stars, updates,
  MCP, instance hand-over; upscale is the local one only. Korean added
  (CD Draw's keys in English until translated). Workspace tests: all
  pass; tests of the 0.60 screens CD Draw replaced are ignored with the
  reason. Remaining: dead-code warnings for 0.60 helpers whose screens
  stayed CD Draw's.

- 2026-12-01, Claude: v0.53.0 merge published on `claude/rebrand-cd-draw`
  (fast-forward). Workspace tests: 6,201 pass, 0 fail, 89 skipped (the
  0.53 screens CD Draw replaced, each with its reason); app build and
  tests without warnings; clippy clean. The Windows check cannot run in
  a Linux container any more (libwebp-sys from 0.53 needs MSVC): the
  packages workflow on GitHub is the Windows check now.
- 2026-12-01, Claude: the v0.53.0 merge checked file by file against a
  clean three-way merge; 0.53 code the merge had dropped is back (chorded
  right press, text property bar, zoom box and Zoom toolbar, panel
  pictures, interface scale, Print dialog's printer list, folder
  pickers), instance.rs opens no port, font sizes are in points again.
  Still CD Draw's own, and 0.53's version not merged (owner to decide):
  Tools > Options pages and Document Options (`ui/options.rs`,
  `ui/layout_options.rs`: about 2,500 lines of 0.53, among them
  autocorrect and spelling pages, custom command bars, command icons,
  settings search, the Guidelines panel's keyboard focus), the
  Properties docker and the Print dialog. Tests that check those 0.53
  screens are `#[ignore]` with that reason. The reference screens have
  no tip on every control yet (`tip_audit` leaves them out).
- 2026-11-30, Claude: upstream v0.53.0 merged into CD Draw on
  `claude/dazzling-gauss-f5ilgt` (merge `bd9fbb4e`, then fixes up to
  this commit); not yet on `claude/rebrand-cd-draw`. Done: offline kept
  (no AI, GitHub, updates, web; the crash report has no Send button);
  menus.rs merged three-way so 0.53's ~90 new commands are in CD Draw's
  twelve menus (owner's choice), Layout and Bitmaps titles kept; Space
  is a Pick key again next to 1; help pages re-merged three-way (no
  doubled sentences), pages for GitHub, browser and Android removed;
  bottom bar redone after the owner's picture (page row under the
  scrollbar, rounded blue tabs, named document swatches). Open: about 60
  app tests still fail, mostly 0.53 tests for screens CD Draw draws its
  own way (Properties docker, property bars, icons, Options), to adapt
  or port; options.rs and dockers.rs were also taken from the old base
  and may lack 0.53 features the same way menus.rs did.
- 2026-11-26, Codex, handoff to Claude: the Cdrtracedraw `main` checkout
  advanced from `9ed72848` to upstream release `v0.53.0` (`6e5fe5c8`) by
  fast-forward, covering 2,052 upstream commits. The release improves CDR
  import fidelity, logo tracing, vector editing, desktop export progress,
  PDF/X output and VBA automation. This shared CD Draw branch has its own
  offline, rebrand and packaging work. At `55fe6c5e` it diverged from the
  release at `9ed72848`, with 105 branch-only commits. This entry reports
  the main update. Direct integration into the shared branch remains open.
  The release already includes Segment Delete (Excluir segmento): click to
  remove the outline between crossings, drag a box to remove all touched
  virtual segments, or drag freehand from the property bar or with Alt at
  press. It handles ordinary groups and refines curve crossings. See
  `apps/tracedraw/src/segment_delete.rs`, `interaction2.rs`, `tools2.rs`,
  and `docs/behavior/crop-knife-eraser.md` on updated `main`. The shared
  branch already has its own open-end fix (`3c3d92c4`). Preserve that
  behavior when integrating upstream changes. Source and test definitions
  were inspected. Upstream CI run `45748506724` passed for the release.
  Local build, tests and UI checks remain pending because the Rust
  toolchain was unavailable in this environment.

- 2026-11-13, Codex: Dark theme page appearance follows the owner's
  white workspace reference: white default desktop, #D6DADF outline,
  flat #BFBFBF shadow. Custom desktop colours remain honoured.
  Rust 1.97 fmt, 1,657 workspace tests, workspace clippy and native
  build pass. Windows clippy passes with the environment-only warning
  about the missing Windows resource compiler. Inspected live native
  screenshots in dark/light, custom desktop and 150% UI scale; sampled
  rendered dark desktop/shadow/border pixels match the reference.
  This fixes page colours, not the entire reference layout.

- 2026-11-10, Claude: one workflow for every installer on request,
  `packages.yml` (`scripts/request-packages.sh exe appimage deb rpm`,
  or `all`), replacing `windows-exe.yml`; Linux built on Ubuntu 22.04,
  the .rpm made and installed on Fedora, the .deb on Ubuntu, the
  AppImage run on Fedora, each checked with no network by
  `scripts/linux/offline_check.sh` before one release holds them all;
  `docs/packages.md`.
- 2026-10-31, Claude: active toolbox tool icon light on the lit blue in
  both themes (`prop_icons::LIT_ICON`); AGENTS.md "How to work well
  here" with the owner's review lessons; closed the answered toolbar
  review request.
- 2026-10-31, Codex: fixed Claude's six toolbar review findings; clean
  vector redraws, themed selection masks, optional accents, restored zoom
  presets and cached failures. Local fmt, 1,655 workspace tests, app and
  workspace clippy, native build, smoke editing and 100 seeded actions
  pass. Inspected the live native bar at 4x and all 16/24/48 px sheets in
  both themes and enabled/disabled/coloured states. Attached review:
  docs/reference/icon-review-2026-10-31/README.md (this review-fix commit).

- 2026-10-31, Codex: integrated 32 reference SVG icons into live standard,
  property, text and zoom controls (bf6c5e4, 3852d84). Existing commands and
  editable document values remain live. Corrected the new egui 0.36 screenshot
  harness. Workspace tests, library clippy, native build, screenshot renders,
  smoke editing and seeded interaction checks all pass in
  https://github.com/alefe7z/Cdrtracedraw/actions/runs/41117228162 .
  Rustfmt patch is empty. Inspected toolbar-pt-BR-dark.png; this integrates
  the artwork but does not make the entire layout pixel-identical to the
  owner's reference. Details: docs/behavior/toolbars.md, Reference SVG artwork.

- 2026-10-30, Claude: Welcome Screen tab closes like the others (Help >
  Welcome Screen reopens it); about 80 page sizes in groups (ISO A/B/C,
  RA/SRA, envelopes, North American, cards, photos, screens), names
  translated, one list in the property bar, New Document, Options and
  Page Size dialog.
- 2026-10-30, Claude: Segment Delete stops at open ends lying on an outline (owner's videos).

- 2026-10-28, Claude: sharp zoom on quick pages, check boxes, Segoe UI on Windows, dark palette and toolbox after the reference.

- 2026-10-27, Claude: Properties docker measured on the owner's image, owner's SVG icons.

- 2026-10-26, Claude: unlimited zoom (double-precision view, clipping).

- 2026-10-26, Claude: Options dialog after the third video.

- 2026-10-26, Claude: menus and toolbox flyouts after the second video.
- 2026-10-26, Claude: Properties docker redone after the owner's video.
- 2026-10-23, Claude: restored the language files and features list
  lost in b975ec5, fixed two catalog tests, Windows build requested.
- 2026-10-23, Codex: diagnosed reference validation timeout after test
  compilation. Multiple failures include catalog popup and vector artwork
  tests; path fitting and saved views tests passed individually in that run.
  Improved diagnostic workflow (7108d09), run 40027436946 queued. No full
  test or visual pass. Next: inspect immediate failure logs, fix failures,
  inspect catalog screenshot against owner reference.

- 2026-10-23, Codex: reference fidelity pass, all five missing panels wired,
  dedicated pictograms, reference palette/geometry and stable popup anchor.
  Persistent local assets and named views, path rotation/range preferences.
  Static coverage/translation checks pass; native CI validation pending.
  Commits: 71cf241, 6188313. The current environment lacks Rust/Cargo and
  the Actions run has not reached compilation.

- 2026-10-23, Codex: implemented the grouped docker plus catalog from the
  owner's screenshot/video: compact checkboxes and vector icons, multi-toggle,
  tab icons/highlight and scrolling. All 41 existing panels remain reachable.
  Translation-key and catalog coverage checks pass; native validation pending.
  Details and limitations: docs/behavior/docker-catalog.md.

- 2026-10-23, Claude: any key as a shortcut (extra keys on Windows,
  modifier taps, Esc/Space/Enter alone), `extra_keys.rs`.
- 2026-10-23, Claude: verified and formatted Codex's selection flyout
  change (`cedfe19`).
- 2026-10-23, Codex: selection flyout and 1 / Shift+1 shortcuts
  (`57030bb`).

- 2026-10-23, Codex: implemented the two-row selection reference flyout,
  monochrome pointer/lasso icons, 1 and Shift+1 shortcuts, Space compatibility,
  Escape dismissal and regression tests. Compilation and visual validation
  are pending because Rust/Cargo and native display are unavailable.

- 2026-10-23, Claude: shared context, status file, sync scripts and
  hooks for agents on the same branch.
- 2026-10-23, Claude: Print Preview window like the reference (`6027201`).
- 2026-10-23, Claude: Print dialog with seven tabs, Windows printers
  (`52895ef`).
Codex codex/animation-rig – timing, fixed pivots and PNG interchange. See handoffs/2026-12-23-motion-interchange.md.
Codex codex/animation-rig – two-link IK and FK plus moving hinge tested, see handoffs/2026-12-23-arm.md
Codex codex/vectorcraft-extension – retícula, repetição e inspeção de curva. Ver handoffs/2026-12-23-vectorcraft.md.
Codex codex/vectorcraft-extension – sete construções mecânicas. Ver handoffs/2026-12-23-mechanical.md.
Codex codex/typography-hub · Hub de tipografia e arquivos. Ver handoffs/2026-12-25-typography.md.
Codex: Font Studio in typography hub. See handoffs/2026-12-25-font-studio.md for workflow and remaining work.
Codex: glyph workshop and master interpolation. See handoffs/2026-12-25-font-workshop.md.
Codex: glyph board, multi-axis exports and offline runtime. See handoffs/2026-12-25-font-lab.md.
Codex · Font Studio production checks, Windows and FontBakery. See handoffs/2026-12-26-font-production.md.
Codex · Font Studio axes, selective restoration and pixel proofs. See handoffs/2026-12-27-font-axes.md.
Codex · Master editing, glyph history and font programs. See handoffs/2026-12-27-font-masters.md.
Codex · Font workspace persistence, native worker limits and OpenType rules. See handoffs/2026-12-27-font-workspace.md.
Codex · Detached installer and TrueType program checks. See handoffs/2026-12-28-font-isolation.md.
Codex · Font Studio grid, editor and macOS verification. See handoffs/2026-12-28-font-desk.md.
