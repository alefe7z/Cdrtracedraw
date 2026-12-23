# Perspective Box tool

`apps/tracedraw/src/perspective_box.rs`.

- A drag gives the front face (Shift: the depth, from where the face was).
  Without Shift the depth is 0.6 of the shorter side, at most 0.6 of the way
  to the vanishing point.
- Edges run to three homogeneous points: finite ones are vanishing points,
  the others directions (parallel edges). First ones: one page and a half
  apart on a horizon at 60 % of the page, uprights parallel; Draw in
  Perspective gives its own while it is on.
- The result is a group of six closed curves, the faces turned away first.
  Nothing else is stored: `PageBox::read` knows a box by its corners (eight,
  each shared by three four-cornered faces). The steepest axis is "up", of
  the others the one running left is "across". With all edges parallel the
  topmost face tells near from far.
- A corner moves with the opposite corner of its face fixed; Shift slides it
  along its depth edge. A vanishing point moves with the nearest corner and
  the lengths of its edges fixed; selected boxes that share it follow.
- Faces keep their fill and outline; faces of new boxes are shades of the
  default fill, or of a blue when that is no plain colour.
