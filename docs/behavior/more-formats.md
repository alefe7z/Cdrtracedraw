# XAML, FXG, Synfig, XCF, SVGZ, canvas pages, ODG, POV-Ray, PSTricks, CGM, Xfig, WPG and Visio

- `crates/io/src/flat.rs` reads the page's own SVG back as plain curves,
  paints and clips and writes them as XAML, FXG, Synfig (`.sif`) or a web
  page that draws on HTML5 canvases. Pictures, blurs and filters are left
  out of XAML, FXG and Synfig; the canvas page has no filters.
- `crates/io/src/xcf.rs`: GIMP file with the layers of the PSD export.
- `crates/io/src/slim_svg.rs`: "Smaller file" of the SVG export and every
  `.svgz`: no comments or spare spaces, numbers to a thousandth.
- `crates/io/src/cgm.rs` (binary CGM) and `fig.rs` (Xfig 3.2) read lines,
  curves, areas and text. The text encoding of CGM is not read.
- `crates/io/src/flat_more.rs`: OpenDocument drawing, POV-Ray scene and
  PSTricks. Clips are cut out of the curves, lines under a clip as areas.
  ODG keeps pictures and gradients (LibreOffice 7.6 and later show more
  than two colours). In POV-Ray every object is a prism `Depth` thick, each
  `Step` above the last, lit and seen from above. PSTricks draws gradients
  as 64 bands; a see-through gradient takes its mean opacity. POV-Ray and
  PSTricks have no pictures.
- `crates/io/src/visio.rs` (`.vsdx` and `.vdx`, and the drawing of all
  three) and `visio_bin.rs` (`.vsd` versions 6 and 11; older ones give an
  error that says so). Look and shape come from the sheet, its master and
  its styles in that order. Themes of `.vsdx` are read for their colours
  only. File > Open makes a page of each page.
- `crates/io/src/wpg.rs`: WordPerfect Graphics 1 and 2, by record.
- New export formats go at the end of `EXPORT_FORMATS`: settings keep a
  format by its place.
