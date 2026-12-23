# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `fca794805 Claim: merge upstream v0.63.0`
- Commits on the branch: 3155

## Last 20 commits

- `fca794805` 2026-12-23 09:39 Claude: Claim: merge upstream v0.63.0
- `02e7f3d09` 2026-12-23 09:27 Claude: Handoff: remove fill and outline colour commands
- `9393129a1` 2026-12-23 09:13 Claude: Object > Remove Fill Color and Remove Outline Color as commands
- `39ffae055` 2026-12-23 09:00 Claude: Claim: commands to remove fill and outline colour
- `a5f857997` 2026-12-22 14:14 Claude: Fill panel follows the object's colour; eyedropper takes any colour on the page
- `6c2f5a653` 2026-12-22 12:30 Claude: Request installers [exe]
- `134414835` 2026-12-21 15:23 Claude: Fit Split Objects in: boxed state, tips, panel catalog, translations
- `c7624e1fb` 2026-12-21 13:59 Claude: Merge branch 'codex/split-objects' of https://github.com/alefe7z/Cdrtracedraw into claude/dazzling-gauss-f5ilgt
- `893070da2` 2026-12-21 10:50 Alefe Miranda Silveira: Record publication of the split objects branch
- `1bf3a8983` 2026-12-21 10:40 Alefe Miranda Silveira: Document split docker commands and verification
- `481abd13a` 2026-12-21 10:36 Alefe Miranda Silveira: Add vector split docker, live preview and configurable commands
- `ee592034b` 2026-12-21 10:18 Alefe Miranda Silveira: Claim object split docker
- `ac0490299` 2026-12-21 10:15 Alefe Miranda Silveira: Specify multiple cuts and mechanical constraints for split docker concept
- `19c3ca5ca` 2026-12-21 10:12 Alefe Miranda Silveira: Document split object docker concept with visual reference
- `63390f31b` 2026-12-21 12:48 Claude: Quick Rotations: 90 degrees left and right, 180 and fractions as commands

## Files changed in the last 10 commits

- `docs/agents/CONTEXT.md` (6)
- `docs/agents/handoffs/README.md` (4)
- `apps/tracedraw/lang/zh-TW.toml` (2)
- `apps/tracedraw/lang/zh-CN.toml` (2)
- `apps/tracedraw/lang/vi.toml` (2)
- `apps/tracedraw/lang/uk.toml` (2)
- `apps/tracedraw/lang/tr.toml` (2)
- `apps/tracedraw/lang/ru.toml` (2)
- `apps/tracedraw/lang/pl.toml` (2)
- `apps/tracedraw/lang/nl.toml` (2)
- `apps/tracedraw/lang/lo.toml` (2)
- `apps/tracedraw/lang/ko.toml` (2)
- `apps/tracedraw/lang/ja.toml` (2)
- `apps/tracedraw/lang/it.toml` (2)
- `apps/tracedraw/lang/id.toml` (2)
- `apps/tracedraw/lang/hu.toml` (2)
- `apps/tracedraw/lang/hi.toml` (2)
- `apps/tracedraw/lang/fr.toml` (2)
- `apps/tracedraw/lang/es.toml` (2)
- `apps/tracedraw/lang/eo.toml` (2)
- `apps/tracedraw/lang/de.toml` (2)
- `apps/tracedraw/lang/cs.toml` (2)
- `apps/tracedraw/lang/bn.toml` (2)
- `apps/tracedraw/lang/ar.toml` (2)
- `docs/agents/handoffs/partir-objetos-tela.png` (1)
- `docs/agents/handoffs/2026-12-23-remover-cor-preenchimento-contorno.md` (1)
- `docs/agents/handoffs/2026-12-22-painel-preenchimento-e-conta-gotas.md` (1)
- `docs/agents/handoffs/2026-12-21-partir-implementacao.md` (1)
- `docs/agents/handoffs/2026-12-21-integracao-partir-objetos.md` (1)
- `apps/tracedraw/src/ui/split.rs` (1)

## Open claims (from CONTEXT.md)

None.

## Uncommitted when generated

    M  .github/workflows/build.yml
    M  .github/workflows/packages.yml
    M  CHANGELOG.md
    M  CLEANROOM.md
    M  Cargo.lock
    M  Cargo.toml
    M  README.md
    M  apps/tracedraw-cli/src/main.rs
    A  apps/tracedraw-cli/tests/cdr_disk_streams.rs
    M  apps/tracedraw-cli/tests/convert_warnings.rs
    M  apps/tracedraw/lang/ar.toml
    M  apps/tracedraw/lang/bn.toml
    M  apps/tracedraw/lang/cs.toml
    M  apps/tracedraw/lang/de.toml
    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/eo.toml
    M  apps/tracedraw/lang/es.toml
    M  apps/tracedraw/lang/fr.toml
    M  apps/tracedraw/lang/hi.toml
    M  apps/tracedraw/lang/hu.toml
    M  apps/tracedraw/lang/id.toml
    M  apps/tracedraw/lang/it.toml
    M  apps/tracedraw/lang/ja.toml
    M  apps/tracedraw/lang/ko.toml
    M  apps/tracedraw/lang/lo.toml
    M  apps/tracedraw/lang/nl.toml
    M  apps/tracedraw/lang/pl.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/lang/ru.toml
    M  apps/tracedraw/lang/tr.toml
    M  apps/tracedraw/lang/uk.toml
    M  apps/tracedraw/lang/vi.toml
    M  apps/tracedraw/lang/zh-CN.toml
    M  apps/tracedraw/lang/zh-TW.toml
    M  apps/tracedraw/src/app.rs
    M  apps/tracedraw/src/bitmap_file.rs
    M  apps/tracedraw/src/blend_link.rs
    M  apps/tracedraw/src/callouts.rs
    M  apps/tracedraw/src/canvas.rs
    M  apps/tracedraw/src/clipboard.rs
    M  apps/tracedraw/src/connectors.rs
    M  apps/tracedraw/src/contour_tool.rs
    M  apps/tracedraw/src/corner_widgets.rs
    M  apps/tracedraw/src/defaults.rs
    M  apps/tracedraw/src/documents.rs
    M  apps/tracedraw/src/drag_chatter.rs
    M  apps/tracedraw/src/export.rs
    M  apps/tracedraw/src/export_assets.rs
    M  apps/tracedraw/src/eyedropper.rs
    M  apps/tracedraw/src/files.rs
    M  apps/tracedraw/src/fill_tool.rs
    M  apps/tracedraw/src/fx/mod.rs
    M  apps/tracedraw/src/guides.rs
    M  apps/tracedraw/src/help.rs
    A  apps/tracedraw/src/icc_embed.rs
    M  apps/tracedraw/src/interaction.rs
    M  apps/tracedraw/src/interaction2.rs
    M  apps/tracedraw/src/lib.rs
    M  apps/tracedraw/src/macros.rs
    M  apps/tracedraw/src/multipage.rs
    M  apps/tracedraw/src/opening.rs
    M  apps/tracedraw/src/ops.rs
    M  apps/tracedraw/src/ops2.rs
    M  apps/tracedraw/src/page_names.rs
    M  apps/tracedraw/src/palette.rs
    M  apps/tracedraw/src/pick_drag_tests.rs
    M  apps/tracedraw/src/picture_plates.rs
    M  apps/tracedraw/src/plugins.rs
    A  apps/tracedraw/src/portal_save.rs
    M  apps/tracedraw/src/prefs.rs
    M  apps/tracedraw/src/print_merge.rs
    M  apps/tracedraw/src/printers.rs
    M  apps/tracedraw/src/qr.rs
    M  apps/tracedraw/src/raster.rs
    M  apps/tracedraw/src/recognize.rs
    M  apps/tracedraw/src/scale_known.rs
    M  apps/tracedraw/src/scripting.rs
    M  apps/tracedraw/src/scripting/vg.rs
    M  apps/tracedraw/src/scripting/vg_model.js
    M  apps/tracedraw/src/settings.rs
    M  apps/tracedraw/src/shape_builder.rs
    M  apps/tracedraw/src/shape_tool.rs
    M  apps/tracedraw/src/shaping_tests.rs
    A  apps/tracedraw/src/stuck_keys.rs
    M  apps/tracedraw/src/table.rs
    M  apps/tracedraw/src/table_shapes.rs
    M  apps/tracedraw/src/table_tool.rs
    M  apps/tracedraw/src/text_editing.rs
    M  apps/tracedraw/src/text_follow.rs
    M  apps/tracedraw/src/text_frames.rs
    M  apps/tracedraw/src/text_path.rs
    M  apps/tracedraw/src/toc.rs
    M  apps/tracedraw/src/tracecut.rs
    M  apps/tracedraw/src/tracecut_nest.rs
    M  apps/tracedraw/src/ui/btn_icons.rs
    M  apps/tracedraw/src/ui/callout_bar.rs
    M  apps/tracedraw/src/ui/chrome.rs
    M  apps/tracedraw/src/ui/color_docker.rs
    M  apps/tracedraw/src/ui/color_picker.rs
    M  apps/tracedraw/src/ui/contact_sheet.rs
    M  apps/tracedraw/src/ui/context.rs
    M  apps/tracedraw/src/ui/context_menus.rs
    M  apps/tracedraw/src/ui/detached.rs
    M  apps/tracedraw/src/ui/dialogs.rs
    M  apps/tracedraw/src/ui/dockers.rs
    M  apps/tracedraw/src/ui/edit_fill.rs
    M  apps/tracedraw/src/ui/export_docker.rs
    M  apps/tracedraw/src/ui/field.rs
    M  apps/tracedraw/src/ui/font_list.rs
    M  apps/tracedraw/src/ui/font_manager.rs
    M  apps/tracedraw/src/ui/layer_effects.rs
    M  apps/tracedraw/src/ui/macros_ui.rs
    M  apps/tracedraw/src/ui/menus.rs
    M  apps/tracedraw/src/ui/mod.rs
    A  apps/tracedraw/src/ui/name_field.rs
    M  apps/tracedraw/src/ui/objects_docker.rs
    M  apps/tracedraw/src/ui/options.rs
    M  apps/tracedraw/src/ui/palette.rs
    M  apps/tracedraw/src/ui/print_preview.rs
    M  apps/tracedraw/src/ui/propbar.rs
    M  apps/tracedraw/src/ui/publish_pdf.rs
    M  apps/tracedraw/src/ui/save_as.rs
    M  apps/tracedraw/src/ui/simple.rs
    M  apps/tracedraw/src/ui/table_bar.rs
    M  apps/tracedraw/src/ui/tabs.rs
    M  apps/tracedraw/src/ui/text_docker.rs
    M  apps/tracedraw/src/ui/text_path_bar.rs
    M  apps/tracedraw/src/ui/toolbar.rs
    M  apps/tracedraw/src/ui/tracecut.rs
    M  apps/tracedraw/src/ui/tracecut_nest.rs
    M  apps/tracedraw/src/ui/transform_docker.rs
    M  apps/tracedraw/src/ui/welcome.rs
    M  apps/tracedraw/src/ui/window_bars.rs
    M  apps/tracedraw/src/ui/writing_tools.rs
    M  apps/tracedraw/src/underbase.rs
    M  apps/tracedraw/src/win_print.rs
    M  crates/cdr-format/Cargo.toml
    M  crates/cdr-format/src/container.rs
    M  crates/cdr-format/src/raw.rs
    M  crates/cdr-format/src/riff.rs
    M  crates/cdr/Cargo.toml
    M  crates/cdr/src/bitmap_effects.rs
    M  crates/cdr/src/check.rs
    M  crates/cdr/src/cmx.rs
    M  crates/cdr/src/container.rs
    M  crates/cdr/src/lib.rs
    M  crates/cdr/src/parse.rs
    M  crates/cdr/src/spot.rs
    M  crates/cdr/src/text.rs
    M  crates/cdr/src/write.rs
    M  crates/cdr/src/write/fonts.rs
    M  crates/cdr/src/write/tests.rs
    A  crates/cdr/tests/paragraph_align.rs
    M  crates/core/src/bitmap_warp.rs
    M  crates/core/src/command.rs
    M  crates/core/src/document.rs
    A  crates/core/src/effect_scale.rs
    M  crates/core/src/engine.rs
    M  crates/core/src/icc.rs
    M  crates/core/src/lib.rs
    M  crates/core/src/live.rs
    M  crates/core/src/table.rs
    M  crates/io/Cargo.toml
    M  crates/io/src/dxf.rs
    M  crates/io/src/emf.rs
    M  crates/io/src/lib.rs
    M  crates/io/src/pdf.rs
    M  crates/io/src/pdf_import.rs
    M  crates/io/src/pdf_indic.rs
    M  crates/io/src/pdf_paragraphs.rs
    A  crates/io/src/scratch_stream.rs
    M  crates/io/src/svg_import.rs
    M  crates/io/tests/devanagari_pdf.rs
    M  crates/render/src/image_cache.rs
    M  crates/render/src/lib.rs
    M  crates/render/src/quick_curves.rs
    M  crates/text/Cargo.toml
    M  crates/text/src/catalog.rs
    A  crates/text/src/legacy_cmap.rs
    M  crates/text/src/lib.rs
    A  crates/text/src/system_drawn.rs
    M  crates/text/src/type1.rs
    M  docs/agents/CONTEXT.md
    A  docs/agents/handoffs/2026-12-23-fusao-upstream-0630.md
    M  docs/agents/handoffs/README.md
    M  docs/android-play.md
    M  docs/behavior/bitmap-modes.md
    M  docs/behavior/clipboard.md
    M  docs/behavior/color-docker.md
    M  docs/behavior/export-docker.md
    M  docs/behavior/files.md
    M  docs/behavior/objects-panel.md
    M  docs/behavior/options.md
    M  docs/behavior/pdf-import.md
    M  docs/behavior/plugins.md
    M  docs/behavior/rulers-grid-guidelines.md
    M  docs/behavior/shortcuts.md
    M  docs/behavior/spot-colors.md
    M  docs/behavior/text.md
    M  docs/behavior/tracecut.md
    M  docs/behavior/zoom-and-pan.md
    M  docs/cdr-format.md
    M  docs/code-signing.md
    M  docs/help/en/bitmaps/convert-to-bitmap.md
    M  docs/help/en/objects/objects-and-layers.md
    M  docs/help/en/pages-layout/guidelines-and-grid.md
    M  docs/help/en/text/adding-text.md
    M  docs/help/pt-BR/bitmaps/convert-to-bitmap.md
    M  docs/help/pt-BR/objects/objects-and-layers.md
    M  docs/help/pt-BR/text/adding-text.md
    M  packaging/android/java/dev/tracedraw/app/TraceDrawActivity.java
    M  packaging/linux/build-appimage.sh
    M  packaging/macos/build-dmg.sh
    M  scripts/android/build.sh
    M  vendor/README.md
    M  vendor/eframe/src/native/epi_integration.rs
    M  vendor/eframe/src/native/glow_integration.rs
    M  vendor/eframe/src/native/mod.rs
    A  vendor/eframe/src/native/tool_window.rs
    M  vendor/eframe/src/native/wgpu_integration.rs
    M  vendor/winit/src/platform_impl/linux/x11/window.rs
    M  vendor/winit/src/platform_impl/windows/keyboard.rs
    ?? docs/agents/STATUS.md.tmp
