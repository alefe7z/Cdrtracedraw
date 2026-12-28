# Tech Sheet (Ficha Técnica)

Studio and Modules > Footwear > Tech Sheet: a production sheet
page built from the drawing itself. One command makes a new page
after the current one, named "Tech Sheet", holding the sheet of
the current page, and makes it the current page. Everything on
the sheet is a plain editable object (texts, lines, rectangles),
made in one undo step. All lengths are millimetres.

## What the sheet holds

- The title "Tech Sheet".
- A header block: the document's title, today's date, and three
  fields the user fills in on the sheet itself, Material, Model
  and Responsible, each a text object with a ruled blank.
- A table of the page's pieces: number, name, perimeter, area and
  quantity 1. A piece is an object whose outlines hold at least
  one closed subpath; its perimeter and area are TraceCut's own
  measures (`measure::measure_object` over
  `tracedraw_tracecut::outlines`), the numbers the cutter works
  with: the outline length, and the net area with holes taken
  away. A group counts as one piece, by its members' outlines. An
  unnamed piece is listed as "Piece N".
- A totals row: the sums of the perimeters and the areas, and
  the count of pieces.
- An Observations label and an empty box to write in.

Text objects and bitmaps are annotations, not pieces, and are
left out of the table.

## Layout

The sheet takes the source page's size, with a 15 mm margin.
Rows are 7 mm high and compress toward 4.5 mm when the pieces do
not fit over the observations block; a drawing with more pieces
than fit at that height runs past the bottom margin. The texts
are set in DejaVu Sans, the font the imposition marks use: the
title at 16 pt, the header at 10 pt, the table at 9 pt.

The sheet's builders (`tech_sheet::text_shape`, `rect_shape`,
`line_shape`, `path_shape`) are the footwear sector's shared
shape builders: the grading summary page is drawn by the same
code, so the two sheets read alike.
