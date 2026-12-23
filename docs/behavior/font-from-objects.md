# Font from Objects

`apps/tracedraw/src/font_maker.rs`, dialog `ui/font_maker_dialog.rs`,
files `crates/io/src/font_file.rs`; Text > Font from Objects.

- The selected objects are read row by row, left to right, and take the
  typed characters in that order; an object named with a single character
  is that character. A row's baseline is the foot most of its objects
  share, so letters that hang below keep hanging.
- Fills and outlines become the character's outline; colours and pictures
  are left out. Inner outlines become holes.
- TrueType: 1000 units per em, capitals 700 high, `cmap` formats 4 and 12,
  no kerning and no hinting. SVG font: SVG 1.1 `<font>`.
- With "Use it here right away" the saved file joins the program's fonts
  until it closes.
