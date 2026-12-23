# Web Page from Slices

`apps/tracedraw/src/web_page.rs`; File > Export For > Web Page from
Slices. Writes `index.html`, `style.css` and a picture for each slice into
a folder.

- Slices: the ticked areas of the Export panel on the current page;
  without any, the boxes of the selected objects; with nothing selected,
  the page. PNG, JPEG, WebP, GIF and SVG keep their format; others go as
  PNG.
- Each picture is placed in whole pixels at the drawing's resolution.
  What lies between slices is not exported.
- A slice links to the address of the object with a link that covers most
  of it; only http, https, mailto, tel and relative addresses are used.
- An `index.html` or `style.css` already there stops the export; pictures
  take another name.
