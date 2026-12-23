# Path effects, quick colours and arrangements

`apps/tracedraw/src/path_fx.rs`; dialog `ui/path_fx_dialog.rs`; preview
`dialog_preview.rs`. Every row is a command that can take a shortcut and
has no access letter, so the letters of the older rows stay.

- `Op::params` lists an effect's settings; `compute` is a pure function
  of the settings and the page-space outlines, used by the preview, OK
  and the tests. Settings are kept until the program closes. An effect
  without settings (Dashes to Curves) runs at once.
- Outlines: every unlocked rectangle, ellipse, polygon, curve and text of
  the selection, inside groups too. Those that change an outline turn it
  into a curve; those that add make one new object (a group when there
  are several parts). One undo step.
- Restack, trading places and the other arrangements work on the selected
  objects as wholes.
- Quick Colors changes each colour of the selection once through
  `ReplaceColors`; RGB, CMYK and grey stay in their model, spot inks and
  registration stay as they are. Pictures are not changed.
- Braille: uncontracted, six dots, Portuguese signs; capitals take dots
  4-6, numbers 3-4-5-6 before the first figure.
- Single-line text (`single_line.rs`): SVG fonts of one stroke. The size
  is the first character's; paragraph text wraps at its frame. Text on a
  path is laid straight.
