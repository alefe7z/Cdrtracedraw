# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `fce07a400 Shape tool corner rings on again, with their boxes in Nodes and Handles`
- Commits on the branch: 2859

## Last 20 commits

- `fce07a400` 2026-12-14 17:13 Claude: Shape tool corner rings on again, with their boxes in Nodes and Handles
- `57ea9c2d7` 2026-12-14 16:09 Claude: Commands page: find a shortcut by pressing it
- `bab6109d4` 2026-12-14 16:04 Claude: Options get a search field: every setting by name, a click opens its page
- `10dec4cd7` 2026-12-14 15:29 Claude: Add Panel list gets a search field with a magnifier
- `8ff3f9115` 2026-12-14 15:15 Claude: Document palette row with names leads with the No Color well
- `96cc8e79d` 2026-12-14 15:06 Claude: Toolbox flyout is wide enough for each tool's name and shortcut
- `4ad29e949` 2026-12-14 13:57 Claude: Print dialog Ctrl+T picks Current page; Shift+Z shows Wireframe, Z brings the view back
- `5e13f4648` 2026-12-14 12:34 Claude: Request installers [exe]
- `c35ae313e` 2026-12-14 12:11 Claude: Options: the zoom rate, typed freely, in Tools > Zoom and in Display > Navigation
- `b56ccdb2e` 2026-12-13 22:39 Claude: CONTEXT: the v0.60.2 merge is done and published
- `30ae775d3` 2026-12-13 22:31 Claude: Thumbnailer: skip the Preview Pane and property handler setup tests, as the thumbnail one
- `32dd462c0` 2026-12-13 22:10 Claude: Menus keep 0.60.2's behaviour inside CD Draw's layout; replaced-screen tests skipped with a reason
- `b71482e02` 2026-12-13 21:44 Claude: Keep CD Draw's menus and add upstream's new commands to them; fix tests and languages after the 0.60.2 merge
- `8a6e1d3af` 2026-12-13 21:08 Claude: Merge upstream v0.60.2: tool and feature updates, CD Draw look kept, offline
- `d7eea2d62` 2026-12-13 20:32 Claude: CONTEXT: claim the upstream v0.60.2 merge
- `eecd122c8` 2026-12-12 23:18 TraceDraw Maintainers: Preview Pane: the drawing is read and drawn off the window's thread (#5735)
- `302ab9394` 2026-12-13 00:02 TraceDraw Maintainers: Options: settings unlike the usual editing start off
- `8dc9fb621` 2026-12-13 01:02 Claude: CHANGELOG: outside contributors' fixes for 0.61.0
- `461236523` 2026-12-13 01:02 ratmanz0000: Upload only exposed strips on same-scale pans (#6086) (#6093)
- `95d5b920d` 2026-12-12 22:51 ratmanz0000: Draw solid text directly from cached glyph outlines (#5731)

## Files changed in the last 10 commits

- `apps/tracedraw/src/ui/options.rs` (4)
- `apps/tracedraw/lang/zh-TW.toml` (4)
- `apps/tracedraw/lang/zh-CN.toml` (4)
- `apps/tracedraw/lang/vi.toml` (4)
- `apps/tracedraw/lang/uk.toml` (4)
- `apps/tracedraw/lang/tr.toml` (4)
- `apps/tracedraw/lang/ru.toml` (4)
- `apps/tracedraw/lang/pt-BR.toml` (4)
- `apps/tracedraw/lang/pl.toml` (4)
- `apps/tracedraw/lang/nl.toml` (4)
- `apps/tracedraw/lang/lo.toml` (4)
- `apps/tracedraw/lang/ko.toml` (4)
- `apps/tracedraw/lang/ja.toml` (4)
- `apps/tracedraw/lang/it.toml` (4)
- `apps/tracedraw/lang/id.toml` (4)
- `apps/tracedraw/lang/hi.toml` (4)
- `apps/tracedraw/lang/fr.toml` (4)
- `apps/tracedraw/lang/es.toml` (4)
- `apps/tracedraw/lang/eo.toml` (4)
- `apps/tracedraw/lang/en.toml` (4)
- `apps/tracedraw/lang/de.toml` (4)
- `apps/tracedraw/lang/cs.toml` (4)
- `apps/tracedraw/lang/bn.toml` (4)
- `apps/tracedraw/lang/ar.toml` (4)
- `apps/tracedraw/src/ui/docker_catalog.rs` (2)
- `docs/agents/CONTEXT.md` (1)
- `apps/tracedraw/src/ui/toolbox.rs` (1)
- `apps/tracedraw/src/ui/print_dialog.rs` (1)
- `apps/tracedraw/src/ui/palette.rs` (1)
- `apps/tracedraw/src/ui/mod.rs` (1)

## Open claims (from CONTEXT.md)

None.

## Uncommitted when generated

    M  apps/tracedraw/lang/ar.toml
    M  apps/tracedraw/lang/bn.toml
    M  apps/tracedraw/lang/cs.toml
    M  apps/tracedraw/lang/de.toml
    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/eo.toml
    M  apps/tracedraw/lang/es.toml
    M  apps/tracedraw/lang/fr.toml
    M  apps/tracedraw/lang/hi.toml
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
    M  apps/tracedraw/src/canvas.rs
    A  apps/tracedraw/src/fill_path.rs
    M  apps/tracedraw/src/fill_tool.rs
    M  apps/tracedraw/src/interaction.rs
    M  apps/tracedraw/src/interaction2.rs
    M  apps/tracedraw/src/lib.rs
    M  apps/tracedraw/src/ui/dockers.rs
    M  apps/tracedraw/src/ui/toolbar.rs
    M  apps/tracedraw/src/ui/transparency_docker.rs
    M  crates/cdr/src/write.rs
    M  crates/core/src/style.rs
    M  crates/io/src/svg.rs
    M  crates/render/src/lib.rs
    M  docs/agents/CONTEXT.md
    M  docs/behavior/gradient-fill.md
    M  docs/features.md
    ?? docs/agents/STATUS.md.tmp
