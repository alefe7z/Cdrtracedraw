# Supported file formats

## Saving {#save}

| Format | Notes |
|---|---|
| CD Draw (`.tdraw`) | the native format; keeps everything, including effects, styles, comments and fonts |
| CDR (`.cdr`) | versions 7 to 27 from Save As; keeps pages and their sizes, layers, shapes, curves, groups and their names, text, bitmaps, fills, outlines and transparency, and the fonts with [[dialog.embed_fonts]]. From version 14, blends, contours, distortions, envelopes, perspectives, extrusions, bevels, block shadows and symmetries open again in CD Draw as live effects; other programs see the objects the effects drew. Drop shadows are written as a picture of the shadow under the object |
| CD Draw template (`.tdt`) | from [[menu.file.save_as_template]] |
| A package (a folder) | from [[menu.file.package]]: the drawing, its linked pictures, its fonts and a report; see [Packaging a drawing](package.md) |
| The export formats | Save As also offers every format of the Exporting table below: the file is written with that format's export choices, and the drawing keeps its own file (it does not become a drawing in that format) |

## Opening and importing {#open}

| Format | What comes in |
|---|---|
| CD Draw (`.tdraw`, `.tdt`) | everything |
| CDR (`.cdr`), from the oldest versions to the newest | pages, layers, shapes, curves, groups, text, bitmaps (CMYK pictures in the CMYK mode), fills including mesh fills, outlines, transparency, blends, embedded objects drawn as pictures (such as barcodes), embedded fonts, the color profile |
| CMX | pages, layers, shapes, fills, outlines, images, clips, text |
| SVG, SVGZ | shapes, groups, clips, gradients, images, text |
| PDF, AI | paths, images, text, clips, shadings, patterns; password-protected files ask for the password |
| EPS, PS, PRN, older AI files | paths, images, text, clips, shadings; one page per printed page |
| DXF | lines, polylines, arcs, ellipses, splines, hatches, text, blocks |
| EMF, WMF | paths, pens, brushes, text, bitmaps, clips |
| PLT (HPGL) | plotter pen strokes |
| CGM (binary), Xfig (.fig) | lines, curves, areas, text |
| Visio (VSD from version 6, VSDX, VDX, stencils and templates) | shapes, connectors, text, pictures, one page for each page |
| WordPerfect pictures (WPG 1 and 2) | lines, curves, areas, text, bitmaps |
| PSD, PSB | the layers as bitmaps, with opacity, visibility and masks |
| PNG, JPEG, BMP, GIF, WebP, TIFF, JPEG XL | bitmaps |
| TXT, RTF, DOCX | paragraph text with its formatting |

Some applications keep the format of their own files closed, with no public
description to read them from (for example `.af`, `.afdesign`, `.afphoto` and
`.afpub` files). CD Draw does not open those; opening one says so. Export the
drawing from the application that made it as PDF, which keeps curves, text and
pictures editable, or as SVG, and open that file.

## Exporting {#export}

| Format | Kind |
|---|---|
| SVG, HTML | vector, for the web |
| PDF, AI | vector, for print and sharing; PDF/X-1a, X-3 and X-4 |
| EPS, PostScript (`.ps`), PRN | vector, for print |
| DXF, PLT | vector, for CAD, plotters and cutters |
| SVGZ, XAML, FXG, Synfig (.sif) | vector, for other programs |
| ODG | OpenDocument drawing, for LibreOffice Draw |
| POV | POV-Ray scene, each object a thin solid; without pictures |
| TEX | PSTricks, to use in LaTeX; without pictures |
| XCF | GIMP picture with layers |
| EMF, WMF | vector, for office programs |
| PNG, JPEG, WebP, GIF, BMP, TIFF, JPEG XL | bitmap |
| PSD | bitmap, one layer per layer of the drawing |

Scripts can add more formats to importing and exporting; see
[Scripts](../customize/scripts.md#filters).
