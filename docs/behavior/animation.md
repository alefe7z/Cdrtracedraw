# Animation

`apps/tracedraw/src/ui/motion.rs` and `ui/motion/`.

- Tracks are kept in the drawing's metadata (`animation_v1`), by page and
  object number; only `.tdraw` files hold them. The drawing itself does not
  change: a frame is a copy with the objects moved.
- Preview and every file show the page, the same in each frame. GIF 800,
  video 1080 and PNG 1920 pixels on the longer side.
- MP4 and WebM run an FFmpeg installed apart (`CD_DRAW_FFMPEG` or the
  PATH). GIF and PNG need nothing.
- A file is written beside its place and takes the name once it is whole.
- Rigid bodies use convex outlines, 64 at most, and become keyframes.
