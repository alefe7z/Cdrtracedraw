# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/typography-hub`
- Last commit before this one: `7dbf141b5 Update the agents' status file`
- Commits on the branch: 3686

## Last 20 commits

- `fbffadf22` 2026-12-28 11:41 Alefe Miranda Silveira: Build the font creation workspace with a glyph grid, floating outline editor and live proof
- `ba12b33cc` 2026-12-28 11:24 Alefe Miranda Silveira: Preserve existing fonts across rebuilds and test isolated writes on macOS 15
- `49547c385` 2026-12-28 07:49 Alefe Miranda Silveira: Record installation boundary, validation coverage and remaining platform checks
- `3232648ec` 2026-12-28 07:47 Alefe Miranda Silveira: Route confirmed Studio installation through a separate standard library process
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

## Files changed in the last 10 commits

- `docs/agents/handoffs/README.md` (3)
- `docs/agents/CONTEXT.md` (3)
- `apps/tracedraw/src/ui/typography/studio.rs` (3)
- `scripts/typography/worker_guard.py` (2)
- `scripts/typography/windows_smoke.py` (2)
- `scripts/typography/test_lab.py` (2)
- `scripts/typography/test_isolation.py` (2)
- `scripts/typography/install_font.py` (2)
- `scripts/typography/build_family.py` (2)
- `apps/tracedraw/lang/pt-BR.toml` (2)
- `apps/tracedraw/lang/en.toml` (2)
- `.github/workflows/typography-windows.yml` (2)
- `scripts/typography/test_workspace.py` (1)
- `scripts/typography/test_workshop.py` (1)
- `scripts/typography/README.md` (1)
- `docs/agents/handoffs/2026-12-28-font-isolation.md` (1)
- `docs/agents/handoffs/2026-12-28-font-grid.png` (1)
- `docs/agents/handoffs/2026-12-28-font-editor.png` (1)
- `docs/agents/handoffs/2026-12-28-font-desk.md` (1)
- `docs/agents/handoffs/2026-12-27-font-workspace.md` (1)
- `apps/tracedraw/src/ui/typography/studio/workbench.rs` (1)
- `apps/tracedraw/src/ui/typography/studio/board.rs` (1)
- `apps/tracedraw/src/ui/typography/files.rs` (1)
- `apps/tracedraw/src/ui/typography.rs` (1)
- `apps/tracedraw/src/help_shots.rs` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | whole tree: merge of upstream v0.63.0 + later commits | 2026-12-23 | please do not push code until this closes |

## Uncommitted when generated

    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/src/help_shots.rs
    M  apps/tracedraw/src/ui/typography/studio.rs
    M  apps/tracedraw/src/ui/typography/studio/workbench.rs
    A  apps/tracedraw/src/ui/typography/studio/workbench/repertoire.rs
    M  docs/agents/CONTEXT.md
    A  docs/agents/handoffs/2026-12-28-arabic.png
    A  docs/agents/handoffs/2026-12-28-egypt.png
    A  docs/agents/handoffs/2026-12-28-kanji.png
    A  docs/agents/handoffs/2026-12-28-repertoire.md
    A  docs/agents/handoffs/2026-12-28-repertoire.png
    M  docs/agents/handoffs/README.md
    M  scripts/typography/build_family.py
    M  scripts/typography/test_workspace.py
    ?? docs/agents/STATUS.md.tmp
    ?? scripts/typography/__pycache__/
