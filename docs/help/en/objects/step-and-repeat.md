# Making copies with Repeat Copies

The [[docker.step_and_repeat]] panel makes several copies of the selection,
each moved by the same distance from the one before: a row of buttons, a
column of lines, a grid of tiles. Open it with
[[menu.edit > menu.edit.step_and_repeat]] (<kbd>Ctrl+Shift+D</kbd>).

![The Repeat Copies panel](../../img/objects-step-and-repeat.png)

## To make copies {#copies}

1. Select the objects to copy.
2. Set the number of [[docker.copies]] (1 to 999).
3. Under [[docker.horizontal_settings]], choose how the copies are spaced
   across:
   - [[docker.offset]]: the distance from one copy to the next, measured from
     the same point of each;
   - [[docker.spacing]]: the gap between one copy and the next, so the copies
     never overlap whatever their size.

   Then type the distance. 0 keeps the copies in line. Choose **Right** or
   **Left** for the way the copies go.
4. Do the same under [[docker.vertical_settings]], with **Down** or **Up**.

   Untick the horizontal or the vertical settings to make copies along the
   other direction only: a row across, or a column up or down.
5. Click [[docker.apply]].

While you work in the panel (the pointer is on it, you are typing in one of
its fields, or your last click was in it) the copies [[docker.apply]] would
make are outlined on the page, dashed in blue, and follow each value as you
change it. Nothing is added until you click [[docker.apply]], and one
[[menu.edit.undo]] takes all the copies away again. A click elsewhere, or
closing or hiding the panel, takes the outlines away. Very many copies of a
detailed object are outlined as their boxes.

The copies are added to the active layer and selected. Distances are in the
drawing units.

The values stay as you typed them: after an Apply (the copies it made are
selected) and for the next objects you select, the panel keeps the same
number of copies, distances and modes until you change them. With nothing
selected the fields wait, keeping their values. A new session starts from
one copy, 6.35 mm across and 0 down.

## To fill the page {#fill-page}

[[docker.sr_mode_fill]] tiles the selection over the page in a grid, as
many copies as fit: labels, stickers, business cards and tags printed
together on one sheet.

1. Select the object (or objects) to repeat.
2. At the top of the panel choose [[docker.sr_mode_fill]]. The panel shows
   the page size.
3. Choose to fill the [[docker.fillpage_area_page]], or an
   [[docker.fillpage_area_custom]] of it set by its left and bottom edge,
   width and height.
4. Set the [[docker.fillpage_margins]] kept clear inside the edges (one
   value for all sides, or clear [[docker.fillpage_same]] to set each
   side), and the [[docker.fillpage_gap]] between the copies (one value,
   or [[docker.fillpage_gap_x]] and [[docker.fillpage_gap_y]]).
5. For staggered rows, set [[docker.fillpage_row_shift]].
6. Under [[docker.fillpage_turn]], each choice shows how many copies fit,
   for example "4 x 6 = 24 copies". Choose
   [[docker.fillpage_as_is]], [[docker.fillpage_turned]], or
   [[docker.fillpage_best]].
7. Tick [[docker.fillpage_marks]] for marks at every cut line outside the
   copies, and set their length and distance.
8. Click [[docker.apply]].

The selection moves to the first place of the grid and copies fill the
others, centred in the room inside the margins; one [[menu.edit.undo]]
puts everything back. While you work in the panel, every place is
outlined on the page.

To copy with a rotation or a scale at each step, use the [[dialog.copies]]
field of the [[docker.transformations]] panel; see
[Moving, scaling, rotating and skewing](transforming.md#transformations-docker).

## Tiled copies {#tiled-copies}

[[menu.edit > menu.edit.tiled_copies]] fills an area with copies of the
selection. The page shows them while you change the settings, and one Undo
takes them all back.

- [[tiler.start_from]] sets up a grid, a circle, a spiral or mirrored tiles
  to go on from.
- [[tiler.symmetry]] is one of the 17 ways a pattern can repeat: shifted,
  mirrored, turned by 180, 90, 120 or 60 degrees.
- Count the columns and rows, or tick [[tiler.cover]] and give the width and
  height to fill. One run makes 5000 tiles at most.
- The table changes the copies as they go: place, size, turn, fade, blur and
  colour, with each row, each column or at random.
- [[tiler.beneath]] reads the drawing under every copy and gives its darkness
  or colour to the size, colour, opacity or presence of the copy: a portrait
  made of little stars, for example.
- [[tiler.linked]] makes copies that follow the original afterwards (up to
  1000).

For a mosaic that stays one object you can keep changing, use
[[menu.effects > menu.effects.tiles]].
