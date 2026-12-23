//! A transparent, fixed-camera PNG sequence for interchange with animation tools.
use super::{tr, Clip, Document, PageId};
use std::{io::Write, path::Path};
pub(super) fn write(doc: &Document, page: PageId, c: &Clip, dir: &Path) -> Result<(), String> {
    let region = tracedraw_render::whole_page_area(doc, page).ok_or_else(|| tr("anim.invalid"))?;
    let zoom = 1920. / region.width().max(region.height());
    if !zoom.is_finite() || zoom <= 0. {
        return Err(tr("anim.invalid"));
    }
    let height = (region.height() * zoom).round().clamp(1., 1920.) as u32;
    let options = tracedraw_render::RenderOptions {
        width: (region.width() * zoom).round().clamp(1., 1920.) as u32,
        height,
        view: tracedraw_render::ViewTransform {
            zoom,
            origin_x: -region.x0 * zoom,
            origin_y: height as f64 + region.y0 * zoom,
            stretch_y: 1.,
        },
        ..Default::default()
    };
    std::fs::create_dir(dir).map_err(|e| e.to_string())?;
    for (index, f) in c.sequence().enumerate() {
        let frame = c.frame(doc, page, f).ok_or_else(|| tr("anim.invalid"))?;
        let pix = tracedraw_render::render_page(&frame, page, &options)
            .ok_or_else(|| tr("anim.invalid"))?;
        let data = pix.encode_png().map_err(|e| e.to_string())?;
        let path = dir.join(format!("frame_{index:05}.png"));
        let mut file = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
        if let Err(e) = file.write_all(&data) {
            drop(file);
            let _ = std::fs::remove_file(path);
            return Err(e.to_string());
        }
    }
    Ok(())
}
#[test]
fn sequence_alpha_and_no_overwrite() {
    let app = super::App::headless();
    let c = Clip {
        end: 2,
        ping_pong: true,
        ..Default::default()
    };
    let path = std::env::temp_dir().join(format!("cd-seq-{}", std::process::id()));
    write(app.doc(), app.page, &c, &path).unwrap();
    assert!(write(app.doc(), app.page, &c, &path).is_err());
    assert_eq!(std::fs::read_dir(&path).unwrap().count(), 4);
    for i in 0..4 {
        let file = path.join(format!("frame_{i:05}.png"));
        let png = tiny_skia::Pixmap::load_png(&file).unwrap();
        assert_eq!(png.width().max(png.height()), 1920);
        assert_eq!(png.pixels()[0].alpha(), 0);
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(path).unwrap();
}
