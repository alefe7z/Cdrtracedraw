# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `aaf5c995 Page row under the scrollbar; named swatches in the document palette`
- Commits on the branch: 2217

## Last 20 commits

- `aaf5c995` 2026-11-30 12:56 Claude: Page row under the scrollbar; named swatches in the document palette
- `535af8c8` 2026-11-30 12:56 Claude: Adapt two tests to CD Draw after the v0.53.0 merge
- `dc58fa42` 2026-11-30 12:34 Claude: Merge branch 'claude/rebrand-cd-draw' of https://github.com/alefe7z/Cdrtracedraw into claude/dazzling-gauss-f5ilgt
- `bee7184c` 2026-11-26 15:03 Claude: Keep the earlier bottom bar attempt in the history (based on 0.11; redone after the merge)
- `bd9fbb4e` 2026-11-26 15:03 Claude: Merge upstream v0.53.0 into CD Draw (work in progress)
- `80ae6791` 2026-11-26 10:08 Codex: Show supplied CD Draw artwork in About
- `219939a7` 2026-11-26 12:38 Claude: Claim the v0.53.0 upstream merge and the bottom bar
- `58f5b80d` 2026-11-26 12:29 Claude: Page row under the scrollbar; named swatches in the document palette
- `4396a68d` 2026-11-26 09:28 Codex: docs: hand off upstream update and segment delete to Claude
- `6e5fe5c8` 2026-11-26 02:57 TraceDraw Maintainers: Release 0.53.0
- `c51aaa1a` 2026-11-26 00:32 TraceDraw Maintainers: VBA macros: text files, the FileSystemObject, and keep going (#4315)
- `08d1fef3` 2026-11-26 00:19 Claude: Contributors and changelog: the contributor pull requests brought in
- `8876fcb1` 2026-11-25 12:18 TraceDraw Maintainers: Contributor series: fit the pull requests to current main
- `2bcda656` 2026-11-25 11:59 LeoSantosRS: text: fix vertical alignment after Convert to Paragraph
- `f051a645` 2026-11-25 11:56 TraceDraw Maintainers: Ctrl+Shift+V stays Paste in View; Paste at Pointer in the page's menu
- `7e5a837b` 2026-11-25 11:55 muchenkezhan: Fix large image pastes and paste at the pointer
- `967e969c` 2026-11-25 11:54 muchenkezhan: Add a Select Same panel with combined property matching
- `b24cd68e` 2026-11-25 11:53 ratmanz0000: An instance draws with its own transparency and shadow
- `0ee15edb` 2026-11-25 11:52 muchenkezhan: Attach text to outlines with a right-button drop

## Files changed in the last 10 commits

- `docs/help/pt-BR/get-started/workspace.md` (2)
- `docs/help/en/get-started/workspace.md` (2)
- `docs/behavior/drawing-window.md` (2)
- `docs/behavior/color-palettes.md` (2)
- `docs/agents/CONTEXT.md` (2)
- `apps/tracedraw/src/ui/window_bars.rs` (2)
- `apps/tracedraw/src/ui/rulers.rs` (2)
- `apps/tracedraw/src/ui/palette.rs` (2)
- `apps/tracedraw/src/ui/mod.rs` (2)
- `apps/tracedraw/src/app.rs` (2)
- `crates/vba/tests/host.rs` (1)
- `assets/about/cd-draw.jpg` (1)
- `apps/tracedraw/src/ui/about.rs` (1)
- `apps/tracedraw-thumbnailer/src/lib.rs` (1)
- `CHANGELOG.md` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | Merge of upstream `main` v0.53.0 into this branch (whole tree), then the bottom bar (page row, document palette: `ui/window_bars.rs`, `ui/palette.rs`) | 2026-11-26 | Owner's order. One merge commit, no rebase of pushed history; keep `3c3d92c4` open-end fix |

## Uncommitted when generated

     M apps/tracedraw/lang/en.toml
     M apps/tracedraw/lang/pt-BR.toml
     M apps/tracedraw/src/help.rs
     M apps/tracedraw/src/help_shots.rs
    M  apps/tracedraw/src/interaction.rs
    M  apps/tracedraw/src/pick_drag_tests.rs
     M apps/tracedraw/src/ui/dialogs.rs
     M docs/help/ar/reference/menus.md
     M docs/help/ar/welcome/whats-new.md
     M docs/help/bn/reference/menus.md
     M docs/help/bn/welcome/whats-new.md
     M docs/help/contents.txt
     M docs/help/cs/bitmaps/resample-and-straighten.md
     M docs/help/cs/customize/options-app.md
     M docs/help/cs/customize/scripts.md
     M docs/help/cs/reference/menus.md
     M docs/help/cs/welcome/whats-new.md
     M docs/help/de/file-formats/export.md
     M docs/help/de/reference/menus.md
    M  docs/help/de/welcome/about-and-updates.md
     M docs/help/de/welcome/whats-new.md
     M docs/help/en/bitmaps/ai-photo.md
     M docs/help/en/bitmaps/remove-background.md
     M docs/help/en/customize/options-app.md
     M docs/help/en/customize/scripts.md
     M docs/help/en/effects/blend.md
     M docs/help/en/file-formats/export.md
     M docs/help/en/file-formats/package.md
     M docs/help/en/file-formats/supported-formats.md
     M docs/help/en/get-started/open-and-save.md
    D  docs/help/en/get-started/tablets-and-android.md
     M docs/help/en/lines-shapes/pen-pressure.md
     M docs/help/en/lines-shapes/polygons-stars-spirals.md
     M docs/help/en/objects/charts.md
     M docs/help/en/objects/formulas.md
     M docs/help/en/objects/light-flare.md
     M docs/help/en/objects/paste-special.md
     M docs/help/en/printing/booklet.md
     M docs/help/en/printing/print.md
     M docs/help/en/reference/dockers.md
     M docs/help/en/reference/menus.md
     M docs/help/en/text/fonts.md
     M docs/help/en/text/missing-fonts.md
     M docs/help/en/text/writing-tools.md
     M docs/help/en/web-graphics/export-docker.md
    M  docs/help/en/welcome/about-and-updates.md
     M docs/help/en/welcome/whats-new.md
     M docs/help/es/bitmaps/resample-and-straighten.md
     M docs/help/es/customize/options-app.md
     M docs/help/es/customize/scripts.md
     M docs/help/es/effects/blend.md
     M docs/help/es/reference/menus.md
     M docs/help/es/welcome/whats-new.md
     M docs/help/fr/bitmaps/resample-and-straighten.md
     M docs/help/fr/customize/options-app.md
     M docs/help/fr/get-started/open-and-save.md
     M docs/help/fr/reference/dockers.md
     M docs/help/fr/reference/menus.md
     M docs/help/fr/welcome/whats-new.md
     M docs/help/hi/reference/menus.md
     M docs/help/hi/welcome/whats-new.md
     M docs/help/id/bitmaps/resample-and-straighten.md
     M docs/help/id/customize/options-app.md
     M docs/help/id/customize/scripts.md
     M docs/help/id/reference/menus.md
     M docs/help/id/welcome/whats-new.md
     M docs/help/it/bitmaps/resample-and-straighten.md
     M docs/help/it/customize/options-app.md
     M docs/help/it/customize/scripts.md
     M docs/help/it/effects/blend.md
     M docs/help/it/reference/menus.md
     M docs/help/it/welcome/whats-new.md
     M docs/help/ja/bitmaps/resample-and-straighten.md
     M docs/help/ja/color/color-management.md
     M docs/help/ja/get-started/open-and-save.md
     M docs/help/ja/reference/dockers.md
     M docs/help/ja/reference/menus.md
     M docs/help/ja/welcome/whats-new.md
     M docs/help/nl/bitmaps/resample-and-straighten.md
     M docs/help/nl/customize/options-app.md
     M docs/help/nl/customize/scripts.md
     M docs/help/nl/reference/menus.md
     M docs/help/nl/welcome/whats-new.md
     M docs/help/pl/bitmaps/resample-and-straighten.md
     M docs/help/pl/customize/options-app.md
     M docs/help/pl/customize/scripts.md
     M docs/help/pl/reference/menus.md
     M docs/help/pl/welcome/whats-new.md
     M docs/help/pt-BR/bitmaps/ai-photo.md
     M docs/help/pt-BR/bitmaps/remove-background.md
     M docs/help/pt-BR/bitmaps/resample-and-straighten.md
     M docs/help/pt-BR/color/fills.md
     M docs/help/pt-BR/customize/options-app.md
     M docs/help/pt-BR/customize/scripts.md
     M docs/help/pt-BR/effects/blend.md
     M docs/help/pt-BR/file-formats/export.md
     M docs/help/pt-BR/file-formats/package.md
     M docs/help/pt-BR/file-formats/supported-formats.md
     M docs/help/pt-BR/get-started/open-and-save.md
    D  docs/help/pt-BR/get-started/tablets-and-android.md
     M docs/help/pt-BR/get-started/workspace.md
     M docs/help/pt-BR/lines-shapes/lines.md
     M docs/help/pt-BR/lines-shapes/pen-pressure.md
     M docs/help/pt-BR/lines-shapes/polygons-stars-spirals.md
     M docs/help/pt-BR/objects/charts.md
     M docs/help/pt-BR/objects/formulas.md
     M docs/help/pt-BR/objects/light-flare.md
     M docs/help/pt-BR/printing/booklet.md
     M docs/help/pt-BR/printing/print.md
     M docs/help/pt-BR/reference/dockers.md
     M docs/help/pt-BR/reference/keyboard-shortcuts.md
     M docs/help/pt-BR/reference/menus.md
     M docs/help/pt-BR/text/fonts.md
     M docs/help/pt-BR/text/missing-fonts.md
     M docs/help/pt-BR/text/writing-tools.md
    M  docs/help/pt-BR/welcome/about-and-updates.md
     M docs/help/pt-BR/welcome/whats-new.md
     M docs/help/ru/bitmaps/resample-and-straighten.md
     M docs/help/ru/customize/options-app.md
     M docs/help/ru/customize/scripts.md
     M docs/help/ru/effects/blend.md
     M docs/help/ru/reference/menus.md
     M docs/help/ru/welcome/whats-new.md
     M docs/help/tr/bitmaps/resample-and-straighten.md
     M docs/help/tr/customize/options-app.md
     M docs/help/tr/customize/scripts.md
     M docs/help/tr/reference/menus.md
     M docs/help/tr/welcome/whats-new.md
     M docs/help/zh-CN/bitmaps/resample-and-straighten.md
     M docs/help/zh-CN/color/color-management.md
     M docs/help/zh-CN/customize/options-app.md
     M docs/help/zh-CN/customize/scripts.md
     M docs/help/zh-CN/effects/blend.md
     M docs/help/zh-CN/reference/dockers.md
     M docs/help/zh-CN/reference/menus.md
     M docs/help/zh-CN/welcome/whats-new.md
     M docs/help/zh-TW/bitmaps/resample-and-straighten.md
     M docs/help/zh-TW/color/color-management.md
     M docs/help/zh-TW/get-started/open-and-save.md
     M docs/help/zh-TW/reference/dockers.md
     M docs/help/zh-TW/reference/menus.md
     M docs/help/zh-TW/welcome/whats-new.md
    ?? docs/agents/STATUS.md.tmp
