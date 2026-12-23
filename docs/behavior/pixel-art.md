# Pixel Art to Curves

`apps/tracedraw/src/pixel_vector.rs`, dialog `ui/pixel_vector_dialog.rs`.

- Blocks of equal pixels (a picture enlarged by whole steps) count once;
  then at most 512 x 512 pixels.
- Neighbours of like colour (YUV within 48, 7 and 6 of 255, same alpha) are
  joined, also across corners. Of two crossing joins the heavier stays:
  length of the line it is part of, fewer pixels of its colour in the 8 x 8
  around, a lone pixel. Equal weights cut both.
- Areas are joined pixels of one very colour. Their edges run through the
  pixel corners; a kept diagonal join cuts the corner by a quarter pixel.
- Smooth: edge points become control points of a quadratic B-spline after
  steps are evened out (at most 0.6 pixel); right angles between sides of
  at least two and three pixels stay corners; where three areas meet, the
  straightest two edges run on and the third starts on them. Neighbours
  share the same points, so no gap opens.
- Clear pixels make nothing. Result: one group over the picture, in one
  undo step.
