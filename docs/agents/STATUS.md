# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `codex/toolbar-svg`
- Last commit before this one: `57fe23147 Previous Zoom and Next Zoom; an icon for the path effects' Another button`
- Commits on the branch: 3800

## Last 20 commits

- `57fe23147` 2026-12-23 12:59 Claude: Previous Zoom and Next Zoom; an icon for the path effects' Another button
- `2bdfdc0ef` 2026-12-23 12:38 Claude: Path effects, quick colours, arrangements, technical shapes and single-line text
- `d1a7ec57b` 2026-12-23 11:55 Claude: Handoff: Repeat Size verified, claim closed
- `a837fb0a4` 2026-12-23 11:34 Claude: Edit > Repeat Size: the size of the last object worked on
- `abaabc8f0` 2026-12-23 11:02 Claude: Claim: Edit > Repeat Size
- `950e911e1` 2026-12-23 10:37 Claude: Merge the animation interface concepts from the branch
- `32cbff267` 2026-12-23 10:37 Claude: Merge upstream TraceDraw v0.63.0 and later commits (bb52b0e0d)
- `fb8870add` 2026-12-23 07:15 Alefe Miranda Silveira: Document animation and rig interface concepts
- `fca794805` 2026-12-23 09:39 Claude: Claim: merge upstream v0.63.0
- `02e7f3d09` 2026-12-23 09:27 Claude: Handoff: remove fill and outline colour commands
- `9393129a1` 2026-12-23 09:13 Claude: Object > Remove Fill Color and Remove Outline Color as commands
- `39ffae055` 2026-12-23 09:00 Claude: Claim: commands to remove fill and outline colour
- `bb52b0e0d` 2026-12-22 21:48 TraceDraw Maintainers: Repeat does the Transformations panel's Apply again
- `6d41eea71` 2026-12-22 21:43 TraceDraw Maintainers: Edit a clip frame's contents while editing a symbol
- `8be8a71b2` 2026-12-22 21:26 TraceDraw Maintainers: .cdr save: test a transparent curve inside a clip frame
- `88da22b92` 2026-12-22 20:56 TraceDraw Maintainers: Wireframe: the Shape tool picks a segment only on its thin line
- `a303202a2` 2026-12-22 20:08 TraceDraw Maintainers: Corner scaling mirrors along the diagonal; one Backspace per press
- `ff4586631` 2026-12-22 19:23 TraceDraw Maintainers: CHANGELOG: .cdr paragraph lines keep their alignment (#5740)
- `d001f9802` 2026-12-22 19:23 HrshD1eux: CDR export: keep paragraph alignment on lines written without frames

## Files changed in the last 10 commits

- `docs/agents/CONTEXT.md` (4)
- `docs/agents/handoffs/README.md` (3)
- `apps/tracedraw/src/ui/menus.rs` (3)
- `apps/tracedraw/lang/zh-TW.toml` (3)
- `apps/tracedraw/lang/zh-CN.toml` (3)
- `apps/tracedraw/lang/vi.toml` (3)
- `apps/tracedraw/lang/uk.toml` (3)
- `apps/tracedraw/lang/tr.toml` (3)
- `apps/tracedraw/lang/ru.toml` (3)
- `apps/tracedraw/lang/pt-BR.toml` (3)
- `apps/tracedraw/lang/pl.toml` (3)
- `apps/tracedraw/lang/nl.toml` (3)
- `apps/tracedraw/lang/lo.toml` (3)
- `apps/tracedraw/lang/ko.toml` (3)
- `apps/tracedraw/lang/ja.toml` (3)
- `apps/tracedraw/lang/it.toml` (3)
- `apps/tracedraw/lang/id.toml` (3)
- `apps/tracedraw/lang/hu.toml` (3)
- `apps/tracedraw/lang/hi.toml` (3)
- `apps/tracedraw/lang/fr.toml` (3)
- `apps/tracedraw/lang/es.toml` (3)
- `apps/tracedraw/lang/eo.toml` (3)
- `apps/tracedraw/lang/en.toml` (3)
- `apps/tracedraw/lang/de.toml` (3)
- `apps/tracedraw/lang/cs.toml` (3)
- `apps/tracedraw/lang/bn.toml` (3)
- `apps/tracedraw/lang/ar.toml` (3)
- `docs/features.md` (2)
- `docs/agents/handoffs/2026-12-23-repetir-tamanho.md` (2)
- `docs/agents/handoffs/2026-12-23-funcoes-do-inkscape.md` (2)

## Open claims (from CONTEXT.md)

| Agent | Area / files | Since | Note |
| --- | --- | --- | --- |
| Claude | Functions Inkscape has and CD Draw lacks, written anew: Shape Generator kinds (`shape_gen_tech.rs`), path, arrange, colour and text commands (`path_fx.rs`), menus, 24 lang files | 2026-12-23 | claude/dazzling-gauss-f5ilgt |

## Uncommitted when generated

    M  Cargo.lock
    M  apps/tracedraw/Cargo.toml
    M  apps/tracedraw/src/help_shots.rs
    M  apps/tracedraw/src/ui/icons.rs
    M  apps/tracedraw/src/ui/reference_icons.rs
    M  assets/icons/reference-bar/README.md
    M  assets/icons/reference-bar/abrir.svg
    M  assets/icons/reference-bar/altura-pagina.svg
    M  assets/icons/reference-bar/colar.svg
    M  assets/icons/reference-bar/configuracoes.svg
    M  assets/icons/reference-bar/copiar.svg
    M  assets/icons/reference-bar/desfazer.svg
    M  assets/icons/reference-bar/duplicacao-x.svg
    M  assets/icons/reference-bar/duplicacao-y.svg
    A  assets/icons/reference-bar/excluir.svg
    M  assets/icons/reference-bar/exportar.svg
    A  assets/icons/reference-bar/grade.svg
    A  assets/icons/reference-bar/guias.svg
    M  assets/icons/reference-bar/importar.svg
    M  assets/icons/reference-bar/imprimir.svg
    A  assets/icons/reference-bar/iniciar.svg
    M  assets/icons/reference-bar/largura-pagina.svg
    M  assets/icons/reference-bar/novo.svg
    M  assets/icons/reference-bar/orientacao-horizontal.svg
    M  assets/icons/reference-bar/orientacao-vertical.svg
    M  assets/icons/reference-bar/pagina-atual.svg
    M  assets/icons/reference-bar/painel-lateral.svg
    M  assets/icons/reference-bar/passo-movimento.svg
    M  assets/icons/reference-bar/pdf.svg
    M  assets/icons/reference-bar/recortar.svg
    M  assets/icons/reference-bar/refazer.svg
    A  assets/icons/reference-bar/reguas.svg
    M  assets/icons/reference-bar/salvar.svg
    A  assets/icons/reference-bar/tela-cheia.svg
    M  assets/icons/reference-bar/todas-paginas.svg
     M docs/agents/CONTEXT.md
    ?? docs/agents/STATUS.md.tmp
