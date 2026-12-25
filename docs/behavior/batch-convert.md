# Convert several files

File > Convert Several Files (`menu.file.batch_convert`, `batch_convert.rs`).

- Reads each file with `read_any::read`, off the program's own thread, one after another; writes it with the exporters (`ExportWork::of_document`).
- `FORMATS`: PDF, SVG, PNG, JPEG, CDR (with its version), TDRAW, EPS, AI, DXF, PLT, TIFF, WebP, EMF and PSD. Formats of one page get a file per page.
- No file is replaced: a name taken gets a number. A file that fails is marked with the reason; the rest go on.
- A PDF or drawing with a password cannot be converted here.
