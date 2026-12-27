# Production Check

Studio and Modules > Footwear > Production Check: a check of the
drawing for the faults that ruin a cutting die, found before the
die is made. It reads the current page, or the selection when
something is selected, and never changes the drawing: the window
lists what it finds, and each finding's Select button selects the
object at fault (both objects, for a pair finding). Fixing is the
user's work, on the objects it selects.

The geometry is the page-space outline TraceCut cuts by
(`tracedraw_tracecut::outlines`) and the measures are TraceCut's
own (`measure::measure_object`): the numbers here are the numbers
the cutter works with.

## The checks

- **Open path**: an object with a subpath that does not close (no
  close element, and it does not end where it starts). An open
  outline cuts as a line, not as a piece.
- **Duplicate**: two objects with the same box (within 0.05 mm on
  every side) and the same area (within 0.5 %): the same piece
  drawn twice, which the die would cut twice.
- **Tight curve**: a place where the outline bends tighter than
  the minimum radius. The radius is read from three sampled
  points (the circumradius) every 0.25 mm of arc. A run of at
  least three tight vertices in a row reports once, at its
  tightest point: a single tight vertex is a corner of the
  drawing, which a die takes as a corner, not as a bend. At most
  ten findings per object.
- **Near lines**: two different objects closer than the minimum
  gap, the closest pair of points sampled every 1 mm of arc (by
  way of a grid of cells the size of the gap). One finding per
  pair of objects. A pair already reported as duplicates is not
  reported again here.
- **Tiny piece**: a closed object whose net area (outer minus
  holes) is under the minimum: too small to cut and weed cleanly.

## The thresholds

Practice values of the die trade, not a norm: no public norm
fixes them, and the window's three fields change them.

- Minimum curve radius **1.0 mm**: the design rule for steel rule
  dies (inside corner radius at least 1.0 mm, outside 0.5 mm;
  bending machines bend 2 pt rule to 0.4 to 0.5 mm and 3 pt rule
  to 1.0 mm at 90 degrees; a feature should be at least 3 mm).
  Rule thicknesses in the trade are 0.71, 1.07 and 1.42 mm.
- Minimum gap **2.5 mm**: the smallest bridge of material to
  leave between a cut and an edge or another cut (1.5 mm on
  rotary dies). The bridges cut into the rule itself are a
  different thing: 5 to 10 mm wide notches that hold the rule in
  its board.
- Minimum piece area **25 mm²**.

## Limits

- The radius and the gap are read from samples, so they are
  approximations: a radius can read a little under the true one
  on a curve the samples cut across, and the closest gap is the
  closest pair of sample points, never more than a sample step
  (1 mm) from the true closest pair.
- A run of work is capped: a check run samples at most 200,000
  points over all objects together. On a heavier page the sample
  step grows until the run fits, and the gap read coarsens with
  it. The radius check keeps its own 0.25 mm step and does not
  grow; on a very heavy page it is the slow part of the run, and
  it still runs on the interface thread, so a page of many long
  outlines can take a moment.
- The duplicate read compares boxes and areas, not point by
  point: two different pieces with the same box and the same area
  would read as duplicates.
