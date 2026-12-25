//! A drawing file read whole on its own: no tab opened, no question
//! asked, no recent file kept, on any thread. File > Convert Several
//! Files and File > Compare with Another Version read this way.

use crate::app::{reid_with, App, LINE_DRAWINGS, PICTURE_EXTENSIONS};
use crate::i18n::{tr, trf};
use std::path::Path;
use tracedraw_core::document::{Document, Layer, Page};
use tracedraw_core::geometry::{Rect, Size};
use tracedraw_core::id::IdSource;
use tracedraw_core::{Shape, ShapeId, ShapeKind};

/// The files read.
pub const EXTENSIONS: &[&str] = &[
    "cdr", "cdt", "cdrt", "cmx", "tdraw", "svg", "svgz", "pdf", "ai", "eps", "ps", "prn", "dxf",
    "psd", "psb", "emf", "wmf", "plt", "hpgl", "hgl", "cgm", "fig", "wpg", "vsd", "vsdx", "png",
    "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff", "jxl",
];

/// A drawing of pages of objects, each at its own size.
fn document(title: String, pages: Vec<(Vec<Shape>, Size)>) -> Document {
    let first = pages.first().map_or(tracedraw_core::document::paper::A4, |p| p.1);
    let mut doc = App::localized_document(title, first);
    let layer_name = doc.pages[0].layers[0].name.clone();
    let mut ids = doc.ids().clone();
    for (i, (shapes, size)) in pages.into_iter().enumerate() {
        let shapes: Vec<Shape> = shapes.into_iter().map(|s| reid_with(s, &mut ids)).collect();
        if i == 0 {
            doc.pages[0].layers[0].shapes = shapes;
            continue;
        }
        let mut layer = Layer::new(ids.layer(), layer_name.clone());
        layer.shapes = shapes;
        doc.pages.push(Page {
            id: ids.page(),
            name: trf("doc.page_n", &[("n", &(i + 1).to_string())]),
            size,
            layers: vec![layer],
            guides: Vec::new(),
            background: None,
        });
    }
    doc.set_ids(ids);
    doc
}

/// A picture as a drawing its size, at the resolution the file records.
fn picture(title: String, bytes: &[u8]) -> Result<Document, String> {
    let img = crate::files::decode_picture(bytes).map_err(|e| e.to_string())?;
    let (w, h) = (img.width().max(1), img.height().max(1));
    let (dx, dy) = crate::image_dpi::resolution(bytes)
        .filter(|(x, y)| *x > 1.0 && *y > 1.0)
        .unwrap_or((96.0, 96.0));
    let (dx, dy) = if crate::files::picture_turns_sideways(bytes) { (dy, dx) } else { (dx, dy) };
    let size = Size::new(f64::from(w) * 25.4 / dx, f64::from(h) * 25.4 / dy);
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let kind = ShapeKind::Bitmap {
        rect: Rect::from_origin_size((0.0, 0.0), size),
        width_px: w,
        height_px: h,
        png: png.into(),
        fx: None,
    };
    Ok(document(title, vec![(vec![Shape::new(ShapeId(1), kind)], size)]))
}

fn warned(kind: &str, warnings: &[String]) {
    for w in warnings {
        log::warn!("{kind}: {w}");
    }
}

/// The drawing in the file at `path`. A PDF that wants a password and a
/// file of no known kind are errors.
pub fn read(path: &Path) -> Result<Document, String> {
    let ext = App::file_kind(path);
    let title = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let bytes = || crate::files::read(path).map_err(|e| e.to_string());
    let mut ids = IdSource::default();
    let doc = match ext.as_str() {
        "tdraw" => {
            let json = tracedraw_core::document::tdraw_text(&bytes()?).map_err(|e| e.to_string())?;
            Document::from_json(&json).map_err(|e| e.to_string())?
        }
        "cdr" | "cmx" => App::open_cdr(path)?.0,
        "svg" | "svgz" => {
            let i = tracedraw_io::svg_import::parse(&App::read_svg_text(path)?, &mut ids)?;
            document(title, vec![(i.shapes, i.size)])
        }
        "psd" | "psb" => {
            let i = tracedraw_io::psd::parse(&bytes()?, &mut ids)?;
            warned("psd", &i.warnings);
            document(title, vec![(i.shapes, i.size)])
        }
        "emf" | "wmf" => {
            let i = tracedraw_io::emf::parse(&bytes()?, &mut ids)?;
            warned("metafile", &i.warnings);
            document(title, vec![(i.shapes, i.size)])
        }
        "eps" | "ps" => {
            let i = tracedraw_io::eps_import::parse(&bytes()?, &mut ids)?;
            warned("eps", &i.warnings);
            document(title, i.pages())
        }
        "dxf" => {
            let text = String::from_utf8_lossy(&bytes()?).into_owned();
            let i = tracedraw_io::dxf::parse(&text, &mut ids)?;
            warned("dxf", &i.warnings);
            tracedraw_io::dxf::to_document(i, &title)
        }
        "pdf" | "ai" => {
            use tracedraw_io::pdf_import::{parse_with_options, ImportError, ImportOptions};
            let mut i = parse_with_options(&bytes()?, &mut ids, "", ImportOptions::default()).map_err(|e| match e {
                ImportError::NeedsPassword => tr("read_any.password"),
                e => e.to_string(),
            })?;
            warned("pdf", &i.warnings);
            let inks = std::mem::take(&mut i.inks);
            let pages = i.pages.into_iter().map(|p| (p.shapes, p.size)).collect();
            let mut doc = document(i.title.unwrap_or(title), pages);
            doc.inks = inks;
            tracedraw_io::pdf_import::open_in_colour_mode(&mut doc);
            doc
        }
        e if LINE_DRAWINGS.contains(&e) => {
            let pages = crate::app::parse_line_pages(&bytes()?)?;
            document(title, pages.into_iter().map(|p| (p.shapes, p.size)).collect())
        }
        e if PICTURE_EXTENSIONS.contains(&e) => picture(title, &bytes()?)?,
        _ => return Err(trf("status.not_a_drawing", &[("ext", &ext)])),
    };
    if !doc.fonts.is_empty() {
        tracedraw_text::fonts().add_document_fonts(&doc.fonts);
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_file_is_read_on_its_own() {
        let dir = std::env::temp_dir().join(format!("cd_read_any_{}", std::process::id()));
        crate::files::create_dir_all(&dir).expect("folder");
        let put = |name: &str, bytes: Vec<u8>| {
            let p = dir.join(name);
            crate::files::write(&p, bytes).expect("written");
            p
        };
        let rect = |x: f64| Shape::new(
            ShapeId(1),
            ShapeKind::Rect { rect: Rect::new(x, 0.0, x + 10.0, 10.0), radius: 0.0, corners: None },
        );
        let doc = document("d".into(), vec![(vec![rect(0.0)], Size::new(50.0, 40.0)), (vec![rect(5.0)], Size::new(30.0, 30.0))]);
        let files = [
            put("a.cdr", tracedraw_cdr::write::document_to_cdr(&doc)),
            put("a.pdf", tracedraw_io::pdf::document_to_pdf(&doc)),
        ];
        for f in files {
            let back = read(&f).expect("read");
            assert_eq!(back.pages.len(), 2, "{}", f.display());
            assert!((back.pages[1].size.width - 30.0).abs() < 0.1);
            assert_eq!(back.pages[1].layers.iter().map(|l| l.shapes.len()).sum::<usize>(), 1);
        }
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(96, 48, image::Rgba([9, 9, 9, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("png");
        let back = read(&put("a.png", png)).expect("read");
        assert!((back.pages[0].size.width - 25.4).abs() < 0.1, "{:?}", back.pages[0].size);
        assert!(read(&put("a.zzz", vec![1, 2, 3])).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
