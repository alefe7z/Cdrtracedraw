# Path effects, quick colours and arrangements

`crates/core/src/path_fx.rs` (what each makes), `apps/tracedraw/src/path_fx.rs`
(the app); dialog `ui/path_fx_dialog.rs`; preview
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
- Keep editable: the effect goes on each selected object as
  `Effect::LivePath` instead of changing its curve; several stack in
  order. Its values are in the Effects panel, under its name. Number
  Nodes and Write Length and Area make texts and are always new objects;
  a live Ruler has no numbers. Lengths grow with the object. Two-curve
  effects take the first two sub-paths of one object.
- Knot cuts one strand at each crossing, over and under in turn.
- Spiro Curve (`crates/core/src/spiro.rs`): the curve through the same
  nodes whose bend changes evenly between them (Euler spirals), solved for
  the angle at each node; Keep corners leaves cusp nodes as ends.
- Embroidery Stitches: areas become rows of straight stitches at an angle,
  no stitch longer than the length set, each row's holes shifted from the
  row before; open curves become running stitches. Join the rows makes one
  thread.
- Fractal of the Curve: each segment of the curve is replaced by the whole
  curve, its ends on the segment's, for the steps set, up to a limit of
  points.
- Fill Between Curves joins the selected curves end to end into one closed
  area, light grey with the line; Attach Curve Ends runs the first curve's
  ends to points of the others, leaving along its own direction.
- Place by Two Nodes turns and sizes a curve so that two nodes stand at the
  distance and angle set; Fractal by Guide Lines uses the first line as the
  measure and each other as the place of a copy, step by step.
- Dashes Between Nodes fits its dashes to each stretch between nodes.
- Outline with Drawn Corners makes a filled form of the outline, its outer
  corners run on as arcs of the sides' own bend or to a point; never live.
