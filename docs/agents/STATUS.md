# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `8a6e1d3af Merge upstream v0.60.2: tool and feature updates, CD Draw look kept, offline`
- Commits on the branch: 2846

## Last 20 commits

- `8a6e1d3af` 2026-12-13 21:08 Claude: Merge upstream v0.60.2: tool and feature updates, CD Draw look kept, offline
- `d7eea2d62` 2026-12-13 20:32 Claude: CONTEXT: claim the upstream v0.60.2 merge
- `eecd122c8` 2026-12-12 23:18 TraceDraw Maintainers: Preview Pane: the drawing is read and drawn off the window's thread (#5735)
- `302ab9394` 2026-12-13 00:02 TraceDraw Maintainers: Options: settings unlike the usual editing start off
- `8dc9fb621` 2026-12-13 01:02 Claude: CHANGELOG: outside contributors' fixes for 0.61.0
- `461236523` 2026-12-13 01:02 ratmanz0000: Upload only exposed strips on same-scale pans (#6086) (#6093)
- `95d5b920d` 2026-12-12 22:51 ratmanz0000: Draw solid text directly from cached glyph outlines (#5731)
- `3308284b3` 2026-12-13 01:02 ratmanz0000: Limit the gradient dithering mask and pixel scan (#5729)
- `5b6eb3919` 2026-12-12 22:51 ratmanz0000: Cull offscreen flat shadows with blur and grain (#5691)
- `d6e47e064` 2026-12-13 01:02 ratmanz0000: Skip decoding bitmaps beyond the render target (#5690)
- `8c01ffadf` 2026-12-12 22:50 ratmanz0000: Reuse outline keys across text rendering bands (#5628)
- `6c71f0353` 2026-12-12 22:49 ratmanz0000: Reuse contour paths on prepared render pages (#5630)
- `d26f2bcf2` 2026-12-12 22:49 ratmanz0000: Split disconnected damage after object moves (#5635)
- `28f30607c` 2026-12-13 01:02 ratmanz0000: Return to a fully resident exact canvas without rendering (#5643)
- `68102f4d2` 2026-12-12 22:49 Jeel: .cdr: CMYK pictures follow Colour Management's rendering intent (#5450) (#5485)
- `c8c4737f1` 2026-12-12 22:49 Sofia Alves Figueredo: fix(guides): keep C, E and P as tool shortcuts outside the Pick tool (#5594) (#5917)
- `ab60aee66` 2026-12-12 22:49 Davi Fontes: Keep clip contents out of page snapping (#6054)
- `06c53ffa1` 2026-12-12 22:49 Davi Fontes: Fix Linux touchpad pinch zoom and short scroll gestures (#6177)
- `a035ce0e2` 2026-12-13 00:54 TraceDraw Maintainers: Release 0.60.2
- `89fd2697b` 2026-12-12 22:38 TraceDraw Maintainers: Start: the 1,000 stars thank-you plays only from Help > About

## Files changed in the last 10 commits

- `crates/render/src/lib.rs` (4)
- `CHANGELOG.md` (3)
- `docs/behavior/zoom-and-pan.md` (1)
- `docs/agents/CONTEXT.md` (1)
- `crates/text/src/lib.rs` (1)
- `crates/core/src/style.rs` (1)
- `crates/core/src/document.rs` (1)
- `apps/tracedraw/src/ui/writing_tools.rs` (1)
- `apps/tracedraw/src/ui/transparency_docker.rs` (1)
- `apps/tracedraw/src/ui/toolbar.rs` (1)
- `apps/tracedraw/src/ui/pattern_pick.rs` (1)
- `apps/tracedraw/src/ui/options.rs` (1)
- `apps/tracedraw/src/ui/mod.rs` (1)
- `apps/tracedraw/src/ui/edit_fill.rs` (1)
- `apps/tracedraw/src/ui/dockers.rs` (1)
- `apps/tracedraw/src/ui/color_docker.rs` (1)
- `apps/tracedraw/src/ui/chrome.rs` (1)
- `apps/tracedraw/src/ui/ai_ui.rs` (1)
- `apps/tracedraw/src/ui/ai_generate_docker.rs` (1)
- `apps/tracedraw/src/ui/ai_bar.rs` (1)
- `apps/tracedraw/src/tools2.rs` (1)
- `apps/tracedraw/src/shape_tool.rs` (1)
- `apps/tracedraw/src/settings.rs` (1)
- `apps/tracedraw/src/raster/pan_texture.rs` (1)
- `apps/tracedraw/src/raster.rs` (1)
- `apps/tracedraw/src/prefs.rs` (1)
- `apps/tracedraw/src/pick_drag_tests.rs` (1)
- `apps/tracedraw/src/ops2.rs` (1)
- `apps/tracedraw/src/multipage.rs` (1)
- `apps/tracedraw/src/guides.rs` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | Merge upstream v0.60.2 (whole app; owner's screens kept, offline) on `claude/dazzling-gauss-f5ilgt` | 2026-12-13 | owner's order; big merge, avoid app/src edits meanwhile |

## Uncommitted when generated

    M  apps/tracedraw/lang/ar.toml
    M  apps/tracedraw/lang/bn.toml
    M  apps/tracedraw/lang/cs.toml
    M  apps/tracedraw/lang/de.toml
    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/eo.toml
    M  apps/tracedraw/lang/fr.toml
    M  apps/tracedraw/lang/hi.toml
    M  apps/tracedraw/lang/id.toml
    M  apps/tracedraw/lang/it.toml
    M  apps/tracedraw/lang/ja.toml
    M  apps/tracedraw/lang/ko.toml
    M  apps/tracedraw/lang/lo.toml
    M  apps/tracedraw/lang/nl.toml
    M  apps/tracedraw/lang/pl.toml
    M  apps/tracedraw/lang/ru.toml
    M  apps/tracedraw/lang/tr.toml
    M  apps/tracedraw/lang/uk.toml
    M  apps/tracedraw/lang/vi.toml
    M  apps/tracedraw/lang/zh-CN.toml
    M  apps/tracedraw/lang/zh-TW.toml
    M  apps/tracedraw/src/app.rs
    M  apps/tracedraw/src/i18n.rs
    M  apps/tracedraw/src/ui/dialogs.rs
    M  apps/tracedraw/src/ui/docker_catalog.rs
    M  apps/tracedraw/src/ui/menus.rs
    M  apps/tracedraw/src/ui/options.rs
    M  apps/tracedraw/src/ui/propbar.rs
    M  apps/tracedraw/src/ui/toolbar.rs
    M  docs/help/zh-CN/customize/options-app.md
    ?? docs/agents/STATUS.md.tmp
