# Grading (Gradeamento)

Studio and Modules > Footwear > Grading: size grading of shoe pieces,
the work the dedicated footwear CADs (Shoemaster, Caligola, Icad,
MindCAD) are built around and a general vector editor does not do.
The menu row is greyed with nothing selected. The dialog grades the
selection from a base size over a run of sizes; the originals are not
touched, and the whole run is one undo step (two on the one-page
layout: its layer, then its objects). All lengths are millimetres.

## Grading is not scaling

Each point of a piece moves in proportion to its distance from the
grading origin, and the two axes grow by different steps:

- Along the length axis (the longer axis of the selection's box),
  one full size is the point system's length step.
- Across it, the increment depends on the band the point sits in,
  the share `t` of the cross extent measured from the top of the
  piece: the top band (`t < 0.25`) grows by the height step, the
  middle by the width step, and the bottom band (`t > 0.85`) does
  not grow at all while the heel band is fixed (the width step
  there when it is not). Each boundary blends smoothly over 0.10
  of the cross extent (`grading::cross_increment`).

A point at the origin does not move; a point at the far end of the
length axis moves the full step per size. Curve control points take
the map of their own place, as separable grading does. The graded
copies are new Path objects holding the graded page-space outlines,
the same outlines TraceCut cuts by (`tracedraw_tracecut::outlines`),
with the original's fill, outline and name, the name taking the
size ("Vamp 38"). A group grades as one piece, by its members'
outlines as the cutter sees them.

## Point systems and segment tables

The dialog's defaults, all of them fields the user can change:

| System | Length | Perimeter | Width |
| --- | --- | --- | --- |
| French (Paris point) | 6.67 | 5.0 | 3.33 |
| English (barleycorn) | 8.47 | 6.35 | 4.24 |
| American (Brannock) | 8.47 | 6.35 | 4.24 |
| Chinese (GB/T 3293-2017) | 10.0 | 7.0 | 7.0 |
| Custom | the user's step | the user's step | the user's step |

The height step defaults to 1.0 mm in every table. Segments: Men
and Women take the table as it stands; Children take 0.8 of the
perimeter and width steps (the juvenile girth step). Half sizes
grade by half the steps. Sizes are the numbers of the system in
use: Brazilian numbers under the French point (size = foot length
in mm / 6.66, with no fitting allowance built in, so BR 35 = IT 36
= FR 37), American numbers under Brannock, millimetres under the
Chinese series (and for Mondopoint runs, through Custom).

Where the sources disagree, and what the defaults do about it:

- The French length step: SENAI writes 6.66 mm, the French and
  German sources 6.67 (two thirds of a centimetre). The default is
  6.67.
- The English perimeter step is 6.35 mm in theory (a quarter inch)
  and 6.0 mm in English practice. The default is the theoretical
  6.35; a house that works the practical value types it in, or
  keeps it in a preset.
- Perimeter is not width. The girth step goes round the whole
  last; about a third of it reaches the sole and the pattern is a
  half, which is how the English whole-upper width step of 4.24 mm
  (twice the half pattern's 2.12 mm) and the French sole width step
  of 3.33 mm (CTC) arise. The dialog keeps the perimeter step with
  the table because a house table is read from it, but the flat
  piece grows across by the width and height steps, never by the
  perimeter step directly.
- Children's girth steps by the French scale: baby 3 to 4 mm,
  juvenile 4 mm, adult 5 mm. The Children segment defaults to the
  juvenile 4.0 mm (0.8 of the adult step); a baby table types 3.0
  to 3.5 in, or keeps a preset.
- The back height grows about 1 mm per size (SENAI's point F is
  size + 20 mm for men and size + 18 mm for women, so its step is
  1 mm in both). One source gives 1 mm per American half size; the
  default follows SENAI, per full size.
- Heel height and toe spring do not grade (the consensus of the
  English and Spanish sources; the 5 mm figures in the Chinese and
  ISO tables are steps between heel categories, not per size).
  That is why the heel band is fixed by default.
- Margins never grade: seam and lasting allowances stay at their
  millimetres in every size. The engine grades the piece exactly
  as drawn, so a piece drawn with its allowances in should have
  the allowances drawn after grading, or the run checked against
  this rule; the dialog does not separate net pattern from
  allowance.

## The dialog

Point system and segment (picking either resets the steps to that
table), base size, the run's first and last sizes, half sizes, the
four steps, the grading origin (heel corner, centre, toe corner,
top heel corner, top toe corner of the selection's box), the heel
band and mirror pair switches, and the output: all sizes on the
current page, or one page per size. Before anything is applied,
the summary table lists each size with the length and width it
will have, from `grading::graded_extents` (the graded corners of
the selection's box); the summary page of the per-size output is
drawn from the same function.

Output on one page: the copies flow to the right of the original
with a 10 mm gap and wrap under the row, on a layer named
"Grading". A long run can flow past the page's edges; the objects
are on the page's layer either way. Output per size: one page per
size after the current page, named "Size N", each copy placed
10 mm from the page's near corner, and a summary page last.

Mirror pair: each graded copy is also made mirrored left to right
about the vertical line through its own box's centre, named with
"left" after the size: the other foot.

Presets: the dialog's values (system, segment, the four steps,
heel band, origin, mirror pair, output) can be saved under a name
into the settings (`Settings::grading_presets`, the pattern of the
saved palettes and the print layout presets), picked again later,
and deleted. Saving under an existing name replaces it.

## Limits

- One joint box frames the whole selection: grade one piece at a
  time for piece-true results. Pieces selected together grade
  together, keeping their places to each other.
- The bands are shares of the piece's box, not traced lines of the
  piece: a piece whose top line is not near its box's top grades
  its top by the band the line falls in. The blend keeps the
  result smooth either way.
- The copies are outlines, not live copies of the original kinds:
  a rectangle's copy is a path, a group's copy is its members'
  outlines as paths. Effects that warp an outline are followed as
  drawn, as TraceCut follows them.
