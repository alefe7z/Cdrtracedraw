# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/typography-hub`
- Last commit before this one: `e4147e238 Update the agents' status file`
- Commits on the branch: 3658

## Last 20 commits

- `8789dfba3` 2026-12-25 06:56 Alefe Miranda Silveira: Build editable font projects from selected artwork, export via FontTools and FontForge, and guard WOFF2 decoding
- `3c86b5a09` 2026-12-25 03:41 Alefe Miranda Silveira: Record typography workflows, screenshots, checks and remaining integration work
- `0d600a107` 2026-12-25 03:41 Alefe Miranda Silveira: Add a typography hub with OpenType proofs, variable instances, font I/O and pinned source references
- `a4cacd2e4` 2026-12-23 19:10 Alefe Miranda Silveira: Add seven non-destructive mechanical constructions with preview and handoff
- `a002edad1` 2026-12-23 18:53 Alefe Miranda Silveira: Document Studio extensions, screenshots, coverage and menu regression trace
- `5270853f3` 2026-12-23 18:40 Alefe Miranda Silveira: Size Studio windows for available height and retain scrolling
- `b40c4fb01` 2026-12-23 18:22 Alefe Miranda Silveira: Add optional VectorCraft layouts, vector halftones and curve inspection to Studio
- `c95e8d66c` 2026-12-23 13:02 Alefe Miranda Silveira: Document arm controls and provide an editable example, GIF and screenshot
- `89547cb54` 2026-12-23 13:02 Alefe Miranda Silveira: Key a two-link arm with inverse or forward kinematics and hinge moving bodies
- `61843a499` 2026-12-23 12:39 Alefe Miranda Silveira: Document motion integrations and verified interoperability
- `0256ec928` 2026-12-23 12:39 Alefe Miranda Silveira: Add motion easing, reflected playback, fixed pivots and PNG interchange adapters
- `6c9b79370` 2026-12-23 09:14 Alefe Miranda Silveira: Document physics and video setup and test results
- `eea34d865` 2026-12-23 09:14 Alefe Miranda Silveira: Bake 2D rigid body simulations and export MP4 and WebM through FFmpeg

## Files changed in the last 10 commits

- `docs/agents/handoffs/README.md` (4)
- `docs/agents/CONTEXT.md` (4)
- `apps/tracedraw/lang/pt-BR.toml` (3)
- `apps/tracedraw/lang/en.toml` (3)
- `scripts/typography/requirements.txt` (2)
- `scripts/typography/font_io.py` (2)
- `scripts/typography/build_family.py` (2)
- `scripts/typography/README.md` (2)
- `apps/tracedraw/src/ui/typography/files.rs` (2)
- `apps/tracedraw/src/ui/typography.rs` (2)
- `apps/tracedraw/src/ui/mod.rs` (2)
- `apps/tracedraw/src/ui/menus.rs` (2)
- `apps/tracedraw/src/help_shots.rs` (2)
- `scripts/typography/test_studio.py` (1)
- `scripts/typography/test_font_io.py` (1)
- `scripts/typography/test_build_family.py` (1)
- `scripts/typography/check_proof.py` (1)
- `scripts/typography/Matriz.cdfont` (1)
- `references/typography/ttf-parser` (1)
- `references/typography/rustybuzz` (1)
- `references/typography/notices/ttf-parser.txt` (1)
- `references/typography/notices/skrifa.txt` (1)
- `references/typography/notices/rustybuzz.txt` (1)
- `references/typography/harfbuzz` (1)
- `references/typography/freetype` (1)
- `references/typography/fonttools` (1)
- `references/typography/fontra` (1)
- `references/typography/fontforge` (1)
- `references/typography/fontbakery` (1)
- `references/typography/fontations` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | whole tree: merge of upstream v0.63.0 + later commits | 2026-12-23 | please do not push code until this closes |

## Uncommitted when generated

    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/src/help_shots.rs
    M  apps/tracedraw/src/ui/typography.rs
    M  apps/tracedraw/src/ui/typography/files.rs
    M  apps/tracedraw/src/ui/typography/studio.rs
    M  docs/agents/CONTEXT.md
    A  docs/agents/handoffs/2026-12-25-font-workshop.md
    A  docs/agents/handoffs/2026-12-25-font-workshop.png
    M  docs/agents/handoffs/README.md
    A  scripts/typography/Matriz-900.cdfont
    M  scripts/typography/README.md
    M  scripts/typography/build_family.py
    A  scripts/typography/requirements-studio.txt
    A  scripts/typography/test_workshop.py
    ?? docs/agents/STATUS.md.tmp
    ?? scripts/typography/__pycache__/
