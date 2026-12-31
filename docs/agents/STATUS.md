# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/typography-hub`
- Last commit before this one: `d12e126d5 Update the agents' status file`
- Commits on the branch: 3692

## Last 20 commits

- `7533f066c` 2026-12-30 14:54 Alefe Miranda Silveira: Preview compiled OpenType shaping and edit persistent glyph and lam-alef anchors
- `5c743b372` 2026-12-28 15:09 Alefe Miranda Silveira: Generate Arabic lam-alef substitutions and position combining marks in automatic layout
- `d53fbad54` 2026-12-28 15:05 Alefe Miranda Silveira: Add multilingual glyph repertoires, local outline references and Unicode round-trip checks
- `fbffadf22` 2026-12-28 11:41 Alefe Miranda Silveira: Build the font creation workspace with a glyph grid, floating outline editor and live proof
- `ba12b33cc` 2026-12-28 11:24 Alefe Miranda Silveira: Preserve existing fonts across rebuilds and test isolated writes on macOS 15
- `49547c385` 2026-12-28 07:49 Alefe Miranda Silveira: Record installation boundary, validation coverage and remaining platform checks
- `3232648ec` 2026-12-28 07:47 Alefe Miranda Silveira: Route confirmed Studio installation through a separate standard library process
- `d8cae18c3` 2026-12-28 07:45 Alefe Miranda Silveira: Separate font installation, restrict conversion writes and check TrueType programs
- `3b8048c5a` 2026-12-27 12:47 Alefe Miranda Silveira: Persist glyph revisions and optional masters and expose OpenType rules
- `0d8818faa` 2026-12-27 12:43 Alefe Miranda Silveira: Support local OpenType rules, stacked marks and native worker limits
- `9f56bae79` 2026-12-27 08:56 Alefe Miranda Silveira: Expose master editing, per-glyph history and binary editing in Font Studio
- `fd55f896f` 2026-12-27 08:54 Alefe Miranda Silveira: Interpolate variable replacements, add table and instruction editing and generate layout features

## Files changed in the last 10 commits

- `docs/agents/handoffs/README.md` (4)
- `docs/agents/CONTEXT.md` (4)
- `apps/tracedraw/lang/pt-BR.toml` (4)
- `apps/tracedraw/lang/en.toml` (4)
- `scripts/typography/build_family.py` (3)
- `apps/tracedraw/src/ui/typography/studio/workbench.rs` (3)
- `apps/tracedraw/src/ui/typography/studio.rs` (3)
- `apps/tracedraw/src/help_shots.rs` (3)
- `scripts/typography/test_masters.py` (2)
- `apps/tracedraw/src/ui/typography/studio/board.rs` (2)
- `scripts/typography/windows_smoke.py` (1)
- `scripts/typography/test_workspace.py` (1)
- `scripts/typography/test_lab.py` (1)
- `scripts/typography/test_isolation.py` (1)
- `scripts/typography/install_font.py` (1)
- `docs/agents/handoffs/2026-12-30-anchors.png` (1)
- `docs/agents/handoffs/2026-12-30-anchors.md` (1)
- `docs/agents/handoffs/2026-12-28-repertoire.png` (1)
- `docs/agents/handoffs/2026-12-28-repertoire.md` (1)
- `docs/agents/handoffs/2026-12-28-kanji.png` (1)
- `docs/agents/handoffs/2026-12-28-font-grid.png` (1)
- `docs/agents/handoffs/2026-12-28-font-editor.png` (1)
- `docs/agents/handoffs/2026-12-28-font-desk.md` (1)
- `docs/agents/handoffs/2026-12-28-egypt.png` (1)
- `docs/agents/handoffs/2026-12-28-arabic.png` (1)
- `docs/agents/handoffs/2026-12-28-arabic-layout.md` (1)
- `apps/tracedraw/src/ui/typography/studio/workbench/repertoire.rs` (1)
- `apps/tracedraw/src/ui/typography/studio/live.rs` (1)
- `apps/tracedraw/src/ui/typography.rs` (1)
- `.github/workflows/typography-windows.yml` (1)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | whole tree: merge of upstream v0.63.0 + later commits | 2026-12-23 | please do not push code until this closes |

## Uncommitted when generated

    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/src/help_shots.rs
    M  apps/tracedraw/src/ui/typography.rs
    M  apps/tracedraw/src/ui/typography/studio.rs
    M  apps/tracedraw/src/ui/typography/studio/board.rs
    M  apps/tracedraw/src/ui/typography/studio/live.rs
    A  apps/tracedraw/src/ui/typography/studio/rules.rs
    M  apps/tracedraw/src/ui/typography/studio/workbench.rs
    M  docs/agents/CONTEXT.md
    A  docs/agents/handoffs/2026-12-31-visual-rules.md
    A  docs/agents/handoffs/2026-12-31-visual-rules.png
    M  docs/agents/handoffs/README.md
    A  scripts/typography/Matriz-Rules.cdfont
    M  scripts/typography/build_family.py
    A  scripts/typography/test_visual_rules.py
    ?? docs/agents/STATUS.md.tmp
    ?? scripts/typography/__pycache__/
