# Silk Screen

Studio and Modules > Silk Screen: the silk screen sector, the six tools
the owner named on 2026-12-25. Each tool works through commands and puts
real, editable objects on a new layer named "Silk Screen", so every
tool is undoable and nothing it draws is a picture. All lengths are
millimetres. Where a tool works on an area, the area is the selection's
box when something is selected and the whole page otherwise.

## Silk Marking

Eight registration marks: a circle of 3 mm radius with a crosshair of
12 mm through it, in the registration colour (it prints on every
separation). One mark sits in each corner of the area and one at the
middle of each edge, each inset 10 mm from the edges it belongs to (a
quarter of the smaller side on a small area, so the marks stay inside).

## Screen Engraving Height Line

The screen frame, a rectangle the size of the page, and the engraving
height line across it, 30 mm down from the top edge (half the height on
a shorter page). The offset is the constant
`silk_screen::ENGRAVING_HEIGHT_OFFSET_MM`. Both are plain objects: the
line can be selected and moved like any other.

## Silk Screens (screen sizes)

A submenu of the sizes the trade names, in centimetres: 30 x 40,
40 x 50, 50 x 60, 60 x 70, 70 x 90 and 80 x 100. Picking one makes the
current page that size, through the same resize as Layout > Switch
Page Orientation (the design stays centred on the page). Each size is a
command (`menu.studio.silk_screen.size_30x40` and so on), so it takes a
shortcut and shows in the search.

## Registration / Template

The gabarito of the area: its outer frame, a centre cross (a vertical
and a horizontal line through the centre) and a base line 15 mm above
the bottom edge, all hairlines in the registration colour.

## Corner Marks

An L at each corner of the area, 3 mm outside it, each arm 10 mm long,
in the registration colour.

## Halftone / Gradient

The selection takes the Halftone layer effect with silk defaults:
round dots (pattern 0), one colour (mode 2, black), 1 mm spacing,
45 degree screen angle, dots cut by the object's edge. It goes through
the Layer Effects path (`App::set_layer_effect_on`), so the effect
shows in the Layer Effects panel and can be tuned or removed there.
The row is greyed with nothing selected.
