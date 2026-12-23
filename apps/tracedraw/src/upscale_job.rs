//! Bitmaps > Upscale Image (#5562, an option): the selected bitmap is
//! enlarged on this computer, without any service, on a thread of its own;
//! the frame only looks at the channel ([`App::poll_upscale`]) and puts
//! the larger picture in the bitmap's place, at the same size on the page,
//! as one undo step.

use crate::app::App;
use crate::i18n::{tr, trf};
use tracedraw_core::{Command, ShapeId, ShapeKind};

/// An upscale running on its thread.
pub struct UpscaleJob {
    pub shape: ShapeId,
    rx: std::sync::mpsc::Receiver<Result<Vec<u8>, String>>,
}

impl App {
    /// The one selected bitmap and its picture.
    pub(crate) fn upscale_source_bitmap(&self) -> Option<(ShapeId, tracedraw_core::SharedBytes)> {
        let sel = self.selected_shapes();
        let [s] = sel.as_slice() else {
            return None;
        };
        match &s.kind {
            ShapeKind::Bitmap { png, .. } => Some((s.id, png.clone())),
            _ => None,
        }
    }

    /// The selected bitmap enlarged `factor` times; [`Self::poll_upscale`]
    /// puts it in place.
    pub fn upscale_simple(&mut self, factor: u32) {
        if self.upscale_job.is_some() {
            return;
        }
        let Some((shape, png)) = self.upscale_source_bitmap() else {
            self.status = tr("aiimg.need_bitmap");
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let work = move || {
            let pic = crate::bitmap_fx::decode(&png).ok_or_else(|| tr("aiimg.unreadable_image"))?;
            let big = crate::upscale_simple::upscale(&pic, factor)
                .ok_or_else(|| tr("upscale_simple.too_big"))?;
            crate::bitmap_fx::encode(&big).ok_or_else(|| tr("aiimg.unreadable_image"))
        };
        if std::thread::Builder::new()
            .name("cddraw-upscale".into())
            .spawn(move || {
                let _ = tx.send(work());
            })
            .is_err()
        {
            return;
        }
        self.upscale_job = Some(UpscaleJob { shape, rx });
        self.status = tr("upscale_simple.working");
    }

    /// The answer of a running upscale, if it came: the bitmap gets the
    /// larger picture. True while one runs.
    pub fn poll_upscale(&mut self) -> bool {
        let Some(job) = self.upscale_job.as_ref() else {
            return false;
        };
        let answer = match job.rx.try_recv() {
            Ok(a) => a,
            Err(std::sync::mpsc::TryRecvError::Empty) => return true,
            Err(_) => Err(tr("upscale_simple.too_big")),
        };
        let shape = job.shape;
        self.upscale_job = None;
        match answer {
            Ok(bytes) => self.upscale_receive(shape, &bytes),
            Err(e) => self.status = e,
        }
        false
    }

    pub(crate) fn upscale_receive(&mut self, shape: ShapeId, bytes: &[u8]) {
        let Some(ShapeKind::Bitmap { rect, .. }) =
            self.doc().find_shape(shape).map(|s| s.kind.clone())
        else {
            self.status = tr("aiimg.source_gone");
            return;
        };
        let Some(pic) = crate::bitmap_fx::decode(bytes) else {
            self.status = tr("aiimg.unreadable_image");
            return;
        };
        let Some(png) = crate::bitmap_fx::encode(&pic) else {
            return;
        };
        let cmd = Command::SetShapeKind {
            shape,
            kind: ShapeKind::Bitmap {
                rect,
                width_px: pic.width(),
                height_px: pic.height(),
                png: png.into(),
                fx: None,
            },
        };
        match self.engine.run_batch("Upscale", &[cmd]) {
            Ok(_) => {
                self.status = trf(
                    "upscale_simple.done",
                    &[("w", &pic.width().to_string()), ("h", &pic.height().to_string())],
                )
            }
            Err(e) => self.status = e.to_string(),
        }
    }
}
