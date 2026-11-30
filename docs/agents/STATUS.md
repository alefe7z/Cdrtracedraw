# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `37b4064b Last test fixes after the v0.53.0 merge`
- Commits on the branch: 2229

## Last 20 commits

- `37b4064b` 2026-11-30 16:30 Claude: Last test fixes after the v0.53.0 merge
- `4aa67ed1` 2026-11-30 16:10 Claude: Zoom toolbar is 0.53's customizable one; tests note what waits
- `340c1222` 2026-11-30 16:06 Claude: Font sizes in points again; tests follow CD Draw's units and title
- `8c225c0c` 2026-11-30 15:56 Claude: Print dialog reads the printer list again; tests follow the CD Draw screens
- `8eb32537` 2026-11-30 15:09 Claude: Bring back 0.53 fixes the merge lost in the bars and the window
- `625edf9a` 2026-11-30 14:25 Claude: No local port for a second start; tests follow CD Draw's icons and toolbox
- `74cedbff` 2026-11-30 14:08 Claude: Log the v0.53.0 merge state in the agents' context
- `de09a075` 2026-11-30 14:08 Claude: Layout and Bitmaps menu titles; tests follow CD Draw's twelve menus
- `69f30a55` 2026-11-30 13:52 Claude: Menus: merge v0.53.0 into CD Draw's menus three-way
- `3c9bb620` 2026-11-30 13:21 Claude: Help: redo the v0.53.0 merge of the pages, offline
- `2883bf46` 2026-11-30 13:21 Claude: The crash report stays on the computer
- `c58cdc72` 2026-11-30 13:21 Claude: Space is a key of the Pick tool again, next to 1
- `aaf5c995` 2026-11-30 12:56 Claude: Page row under the scrollbar; named swatches in the document palette
- `535af8c8` 2026-11-30 12:56 Claude: Adapt two tests to CD Draw after the v0.53.0 merge
- `dc58fa42` 2026-11-30 12:34 Claude: Merge branch 'claude/rebrand-cd-draw' of https://github.com/alefe7z/Cdrtracedraw into claude/dazzling-gauss-f5ilgt
- `bee7184c` 2026-11-26 15:03 Claude: Keep the earlier bottom bar attempt in the history (based on 0.11; redone after the merge)
- `bd9fbb4e` 2026-11-26 15:03 Claude: Merge upstream v0.53.0 into CD Draw (work in progress)
- `80ae6791` 2026-11-26 10:08 Codex: Show supplied CD Draw artwork in About
- `219939a7` 2026-11-26 12:38 Claude: Claim the v0.53.0 upstream merge and the bottom bar

## Files changed in the last 10 commits

- `apps/tracedraw/src/ui/menus.rs` (4)
- `apps/tracedraw/src/pick_drag_tests.rs` (4)
- `apps/tracedraw/src/ui/print_merge_docker.rs` (3)
- `apps/tracedraw/src/ui/mod.rs` (3)
- `docs/agents/CONTEXT.md` (2)
- `apps/tracedraw/src/ui/toolbar.rs` (2)
- `apps/tracedraw/src/ui/tip_audit.rs` (2)
- `apps/tracedraw/src/ui/print_dialog.rs` (2)
- `apps/tracedraw/src/ui/options.rs` (2)
- `apps/tracedraw/src/ui/dockers.rs` (2)
- `docs/help/zh-TW/welcome/whats-new.md` (1)
- `docs/help/zh-TW/reference/menus.md` (1)
- `docs/help/zh-TW/reference/dockers.md` (1)
- `docs/help/zh-TW/get-started/open-and-save.md` (1)
- `docs/help/zh-TW/color/color-management.md` (1)
- `docs/help/zh-TW/bitmaps/resample-and-straighten.md` (1)
- `docs/help/zh-CN/welcome/whats-new.md` (1)
- `docs/help/zh-CN/reference/menus.md` (1)
- `docs/help/zh-CN/reference/dockers.md` (1)
- `docs/help/zh-CN/effects/blend.md` (1)
- `docs/help/zh-CN/customize/scripts.md` (1)
- `docs/help/zh-CN/customize/options-app.md` (1)
- `docs/help/zh-CN/color/color-management.md` (1)
- `docs/help/zh-CN/bitmaps/resample-and-straighten.md` (1)
- `docs/help/tr/welcome/whats-new.md` (1)
- `docs/help/tr/reference/menus.md` (1)
- `docs/help/tr/customize/scripts.md` (1)
- `docs/help/tr/customize/options-app.md` (1)
- `docs/help/tr/bitmaps/resample-and-straighten.md` (1)
- `docs/help/ru/welcome/whats-new.md` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | Merge of upstream `main` v0.53.0 into this branch (whole tree), then the bottom bar (page row, document palette: `ui/window_bars.rs`, `ui/palette.rs`) | 2026-11-26 | Owner's order. One merge commit, no rebase of pushed history; keep `3c3d92c4` open-end fix |

## Uncommitted when generated

    M  apps/tracedraw/src/app.rs
    M  apps/tracedraw/src/autocorrect.rs
    M  apps/tracedraw/src/dimensions.rs
    M  apps/tracedraw/src/export.rs
    M  apps/tracedraw/src/files.rs
    M  apps/tracedraw/src/fx/sketch.rs
    M  apps/tracedraw/src/gpu.rs
    M  apps/tracedraw/src/guides.rs
    M  apps/tracedraw/src/hang_watch.rs
    M  apps/tracedraw/src/i18n.rs
    M  apps/tracedraw/src/imposition.rs
    M  apps/tracedraw/src/mockup_tests.rs
    M  apps/tracedraw/src/multipage.rs
    M  apps/tracedraw/src/ops.rs
    M  apps/tracedraw/src/pick_drag_tests.rs
    M  apps/tracedraw/src/printers.rs
    M  apps/tracedraw/src/raster.rs
    M  apps/tracedraw/src/segment_delete.rs
    M  apps/tracedraw/src/shape_gen_tool.rs
    M  apps/tracedraw/src/shortcuts.rs
    M  apps/tracedraw/src/spell.rs
    M  apps/tracedraw/src/table_tool.rs
    M  apps/tracedraw/src/theme.rs
    M  apps/tracedraw/src/thumbnails.rs
    M  apps/tracedraw/src/trace.rs
    M  apps/tracedraw/src/trace_fit.rs
    M  apps/tracedraw/src/tracecut_send.rs
    M  apps/tracedraw/src/ui/bar_items.rs
    M  apps/tracedraw/src/ui/btn_icons.rs
    M  apps/tracedraw/src/ui/chrome.rs
    M  apps/tracedraw/src/ui/context_menu_branches.rs
    M  apps/tracedraw/src/ui/context_menu_editor.rs
    M  apps/tracedraw/src/ui/context_menus.rs
    M  apps/tracedraw/src/ui/dialogs.rs
    M  apps/tracedraw/src/ui/dockers.rs
    M  apps/tracedraw/src/ui/font_list.rs
    M  apps/tracedraw/src/ui/font_size_popup.rs
    M  apps/tracedraw/src/ui/hints.rs
    M  apps/tracedraw/src/ui/menus.rs
    M  apps/tracedraw/src/ui/palette.rs
    M  apps/tracedraw/src/ui/preview.rs
    M  apps/tracedraw/src/ui/prop_icons.rs
    M  apps/tracedraw/src/ui/properties_docker.rs
    M  apps/tracedraw/src/ui/screen_margins.rs
    M  apps/tracedraw/src/ui/slider.rs
    M  apps/tracedraw/src/ui/status.rs
    M  apps/tracedraw/src/ui/text_field_menu.rs
    M  apps/tracedraw/src/ui/toolbar.rs
    M  apps/tracedraw/src/upscale.rs
    ?? docs/agents/STATUS.md.tmp
