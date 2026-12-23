# Ready Effects

`apps/tracedraw/src/ready_effects.rs`; gallery `ui/ready_gallery.rs`;
menu Effects > Ready Effects. The groups and most names follow the kinds
of filters Inkscape offers; the recipes are CD Draw's own, made of the
effects it already had.

- A recipe is a list of bitmap effects and a list of live effects. Lengths
  are fractions of the object's smaller side, so a small and a large
  object look alike. A bevel takes the colour laid over the object.
- Applying adds to the effects the object has, in one undo step. Every
  part stays an ordinary effect: listed, edited, hidden and removed in the
  Effects docker.
- The live effects come first: the picture of the bitmap effects is made
  of the object already wearing them.
- Command keys start with `menu.`, or they take no shortcut.
- `READY_SHEET=file.png` with the test
  `every_ready_effect_changes_the_look` saves all of them on one sheet.
