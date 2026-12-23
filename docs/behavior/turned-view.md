# Turn View

`apps/tracedraw/src/turned_view.rs`; View > Turn View (seven commands that
can take shortcuts). The drawing is turned or mirrored on screen alone:
the document, exports, prints and the saved file do not change, and no
undo step is made. The state is the program's, not the drawing's, and is
upright again when the program opens.

- `View` (page to screen) stays upright. While the view is turned,
  `Pass::begin` gives the tools an upright area large enough to cover the
  window (`Turned::cover`) and moves the pointer back onto it
  (`PointerState::map_positions`, vendored egui); `Pass::end` turns every
  shape painted since then and puts the real pointer back. With the view
  upright neither runs.
- Buttons and menus over the drawing are laid out after the pass, upright.
  Drops from panels go through `App::page_at`.
- Rulers are left out while the view is turned. A button in the corner of
  the drawing shows the angle and sets the view upright.
- Labels painted by the tools turn, but are never mirrored.
- Mirroring swaps left and right as they show, whatever the angle.
