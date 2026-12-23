# Object Code (SVG)

`apps/tracedraw/src/ui/svg_code.rs`.

- The text is the SVG export of the selection, with text as `<text>`. Base64
  data over 200 characters shows as `[picture n]` and is put back on OK.
- On OK the first and the changed text are both read. With as many objects
  as before, only those that read differently are replaced, in place, with
  their number and name. With another count the whole result replaces the
  first object (a group when there are several) and the others go.
- An error leaves the dialog open and the drawing as it was.
