# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/typography-hub`
- Last commit before this one: `d8cae18c3 Separate font installation, restrict conversion writes and check TrueType programs`
- Commits on the branch: 3680

## Last 20 commits

- `d8cae18c3` 2026-12-28 07:45 Alefe Miranda Silveira: Separate font installation, restrict conversion writes and check TrueType programs
- `3b8048c5a` 2026-12-27 12:47 Alefe Miranda Silveira: Persist glyph revisions and optional masters and expose OpenType rules
- `0d8818faa` 2026-12-27 12:43 Alefe Miranda Silveira: Support local OpenType rules, stacked marks and native worker limits
- `9f56bae79` 2026-12-27 08:56 Alefe Miranda Silveira: Expose master editing, per-glyph history and binary editing in Font Studio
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

## Files changed in the last 10 commits

- `scripts/typography/build_family.py` (4)
- `scripts/typography/worker_guard.py` (3)
- `docs/agents/handoffs/README.md` (3)
- `docs/agents/CONTEXT.md` (3)
- `apps/tracedraw/src/ui/typography/studio.rs` (3)
- `apps/tracedraw/lang/pt-BR.toml` (3)
- `apps/tracedraw/lang/en.toml` (3)
- `scripts/typography/README.md` (2)
- `scripts/typography/windows_smoke.py` (1)
- `scripts/typography/test_workspace.py` (1)
- `scripts/typography/test_workshop.py` (1)
- `scripts/typography/test_production.py` (1)
- `scripts/typography/test_masters.py` (1)
- `scripts/typography/test_lab.py` (1)
- `scripts/typography/test_isolation.py` (1)
- `scripts/typography/install_font.py` (1)
- `docs/agents/handoffs/2026-12-27-font-workspace.md` (1)
- `docs/agents/handoffs/2026-12-27-font-masters.md` (1)
- `docs/agents/handoffs/2026-12-27-font-axes.md` (1)
- `apps/tracedraw/src/ui/typography/files.rs` (1)
- `.github/workflows/typography-windows.yml` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | whole tree: merge of upstream v0.63.0 + later commits | 2026-12-23 | please do not push code until this closes |

## Uncommitted when generated

    M  apps/tracedraw/src/ui/typography/files.rs
    M  apps/tracedraw/src/ui/typography/studio.rs
     M docs/agents/CONTEXT.md
     M docs/agents/handoffs/README.md
    ?? docs/agents/STATUS.md.tmp
    ?? docs/agents/handoffs/2026-12-28-font-isolation.md
    ?? scripts/typography/__pycache__/
