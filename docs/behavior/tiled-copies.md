# Tiled Copies

Edit > Tiled Copies (`clone_tiler.rs`) repeats the selection in one of the
17 wallpaper groups. The maps are worked out from the groups' definitions:
a test checks that each set of maps is closed (the step from one copy to
another, applied to a third, lands on a copy).

- The selection is the first tile and is never changed. Rows go down.
- P1 to CMM lay the tile's box edge to edge. P4, P4M and P4G use a square of
  the box's longer side; P4M and P4G draw two tiles in it, mirrored over its
  diagonal. P3 to P6M turn about the box's lower left corner in columns of
  hexagons, 1.5 box widths apart.
- Shifts, turn, fade, blur and colour add up as `value x n^pace`; sizes
  multiply, so a spiral keeps its form. "Every other" gives odd rows or
  columns the change once.
- The random draws of a copy do not depend on which others are left out, so
  the same seed gives the same picture.
- Follow the picture beneath renders the page once without the selection and
  averages up to 16 x 16 readings under each copy. Off the page there are no
  copies. A copy fainter than 0.1 % or smaller than 0.5 % is not made.
- Limits: 5000 tiles, 1000 linked clones (more come as plain copies).
- One undo step, "Tiled Copies". Linked clones are those of
  [clones](clones.md): one given its own colours keeps them.

Effects > Tiles gives the Grid layer effect 4 x 4 without gaps and opens its
settings; an object that has a Grid effect keeps it.
