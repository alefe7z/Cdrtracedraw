# XAML, FXG, Synfig, XCF, SVGZ, canvas pages, CGM and Xfig

- `crates/io/src/flat.rs` reads the page's own SVG back as plain curves,
  paints and clips and writes them as XAML, FXG, Synfig (`.sif`) or a web
  page that draws on HTML5 canvases. Pictures, blurs and filters are left
  out of XAML, FXG and Synfig; the canvas page has no filters.
- `crates/io/src/xcf.rs`: GIMP file with the layers of the PSD export.
- `crates/io/src/slim_svg.rs`: "Smaller file" of the SVG export and every
  `.svgz`: no comments or spare spaces, numbers to a thousandth.
- `crates/io/src/cgm.rs` (binary CGM) and `fig.rs` (Xfig 3.2) read lines,
  curves, areas and text. The text encoding of CGM is not read.
- New export formats go at the end of `EXPORT_FORMATS`: settings keep a
  format by its place.
