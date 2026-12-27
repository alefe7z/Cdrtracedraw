# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/typography-hub`
- Last commit before this one: `fd55f896f Interpolate variable replacements, add table and instruction editing and generate layout features`
- Commits on the branch: 3674

## Last 20 commits

- `fd55f896f` 2026-12-27 08:54 Alefe Miranda Silveira: Interpolate variable replacements, add table and instruction editing and generate layout features
- `9ac33bd22` 2026-12-27 08:29 Alefe Miranda Silveira: Render pixel size proofs and record Font Studio verification
- `730cc3f63` 2026-12-27 08:25 Alefe Miranda Silveira: Retain offset components and check transitive point dependencies
- `9ac06dcac` 2026-12-27 08:23 Alefe Miranda Silveira: Restore selected glyphs and preserve variable font axes on outline replacement
- `54c262642` 2026-12-26 17:42 Alefe Miranda Silveira: Document font production changes, test evidence and limitations
- `d275fd1c7` 2026-12-26 17:41 Alefe Miranda Silveira: Exercise FontForge integration with pinned Windows installer
- `e1f66f3ab` 2026-12-26 17:39 Alefe Miranda Silveira: Add compiled-point hint editor, width masters, table inspector and pinned wheels
- `190402465` 2026-12-26 17:37 Alefe Miranda Silveira: Improve Matriz coverage, OpenType editing, master selection and Windows verification
- `2256a45a8` 2026-12-25 07:56 Alefe Miranda Silveira: Record Font Studio checks, capture, Windows results and remaining limits
- `9edaf3329` 2026-12-25 07:55 Alefe Miranda Silveira: Force UTF-8 for FontBakery progress output on Windows
- `05da32c29` 2026-12-25 07:54 Alefe Miranda Silveira: Add glyph workspace, advanced OpenType exports, offline runtime and Windows tests
- `12747cf60` 2026-12-25 07:37 Alefe Miranda Silveira: Expand Font Studio with glyph editing, font exchange, variable masters and OpenType controls
- `8789dfba3` 2026-12-25 06:56 Alefe Miranda Silveira: Build editable font projects from selected artwork, export via FontTools and FontForge, and guard WOFF2 decoding
- `3c86b5a09` 2026-12-25 03:41 Alefe Miranda Silveira: Record typography workflows, screenshots, checks and remaining integration work

## Files changed in the last 10 commits

- `scripts/typography/build_family.py` (4)
- `scripts/typography/test_production.py` (3)
- `apps/tracedraw/src/ui/typography/studio.rs` (3)
- `apps/tracedraw/lang/pt-BR.toml` (3)
- `apps/tracedraw/lang/en.toml` (3)
- `scripts/typography/README.md` (2)
- `docs/agents/handoffs/README.md` (2)
- `docs/agents/CONTEXT.md` (2)
- `.github/workflows/typography-windows.yml` (2)
- `scripts/typography/worker_guard.py` (1)
- `scripts/typography/windows_smoke.py` (1)
- `scripts/typography/test_workshop.py` (1)
- `scripts/typography/test_studio.py` (1)
- `scripts/typography/test_masters.py` (1)
- `scripts/typography/studio.lock` (1)
- `scripts/typography/runtime.py` (1)
- `scripts/typography/Matriz.cdfont` (1)
- `scripts/typography/Matriz-900.cdfont` (1)
- `docs/agents/handoffs/2026-12-27-font-axes.md` (1)
- `docs/agents/handoffs/2026-12-26-matriz.json` (1)
- `docs/agents/handoffs/2026-12-26-font-production.png` (1)
- `docs/agents/handoffs/2026-12-26-font-production.md` (1)
- `apps/tracedraw/src/ui/typography/studio/board.rs` (1)
- `apps/tracedraw/src/ui/typography/files.rs` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | whole tree: merge of upstream v0.63.0 + later commits | 2026-12-23 | please do not push code until this closes |

## Uncommitted when generated

    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/src/ui/typography/files.rs
    M  apps/tracedraw/src/ui/typography/studio.rs
    M  docs/agents/CONTEXT.md
    A  docs/agents/handoffs/2026-12-27-font-masters.md
    M  docs/agents/handoffs/README.md
    ?? docs/agents/STATUS.md.tmp
    ?? scripts/typography/__pycache__/
