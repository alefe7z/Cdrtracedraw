//! View > Previous Zoom and Next Zoom: the views of the drawing that
//! came before, gone through back and forth.
//!
//! A view is kept once its zoom has stood still for a moment, so turning
//! the wheel leaves one step, not one for each notch. Moving about at the
//! same zoom updates the step in place. Each drawing and page starts its
//! own trail.

use crate::app::App;
use crate::view::View;

/// How long the zoom must stand still to count, seconds.
const STILL: f64 = 0.35;
/// The most steps kept.
const MOST: usize = 50;

#[derive(Debug, Default, Clone)]
pub struct ZoomTrail {
    past: Vec<View>,
    /// The view the last step ended in.
    now: Option<View>,
    future: Vec<View>,
    /// The zoom seen last and since when.
    seen: Option<(f32, f64)>,
    /// The drawing and page the trail belongs to.
    of: Option<(usize, tracedraw_core::PageId)>,
}

impl ZoomTrail {
    /// Takes in the view at `time`; the seconds to look again after, while
    /// the zoom is changing.
    fn watch(&mut self, view: View, of: (usize, tracedraw_core::PageId), time: f64) -> Option<f64> {
        if self.of != Some(of) {
            *self = ZoomTrail {
                now: Some(view),
                of: Some(of),
                ..Default::default()
            };
            return None;
        }
        let now = *self.now.get_or_insert(view);
        if now.zoom() == view.zoom() {
            self.now = Some(view);
            self.seen = None;
            return None;
        }
        match self.seen {
            Some((z, since)) if z == view.zoom() => {
                if time - since < STILL {
                    return Some(STILL - (time - since));
                }
                self.settle(view);
                None
            }
            _ => {
                self.seen = Some((view.zoom(), time));
                Some(STILL)
            }
        }
    }

    /// `view` becomes a step of its own.
    fn settle(&mut self, view: View) {
        self.seen = None;
        if let Some(old) = self.now.filter(|o| o.zoom() != view.zoom()) {
            self.past.push(old);
            if self.past.len() > MOST {
                self.past.remove(0);
            }
            self.future.clear();
        }
        self.now = Some(view);
    }

    fn step(&mut self, view: View, back: bool) -> Option<View> {
        self.settle(view);
        let (from, to) = if back {
            (&mut self.past, &mut self.future)
        } else {
            (&mut self.future, &mut self.past)
        };
        let next = from.pop()?;
        to.push(view);
        self.now = Some(next);
        Some(next)
    }
}

impl App {
    /// Follows the zoom, once a frame.
    pub(crate) fn watch_zoom(&mut self, ctx: &egui::Context) {
        let time = ctx.input(|i| i.time);
        let of = (self.active_doc, self.page);
        if let Some(wait) = self.zoom_trail.watch(self.view, of, time) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
    }

    /// The view before the last change of zoom, or (`back` off) the one
    /// that was left by going back.
    pub fn zoom_trail_step(&mut self, back: bool) {
        if let Some(view) = self.zoom_trail.step(self.view, back) {
            self.view = view;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;

    fn v(zoom: f32) -> View {
        View::new(zoom, Pos2::new(zoom, 0.0))
    }

    #[test]
    fn back_and_forth_through_the_views() {
        let of = (0, tracedraw_core::PageId(1));
        let mut t = ZoomTrail::default();
        assert!(t.watch(v(1.0), of, 0.0).is_none());
        // A turn of the wheel through several zooms is one step.
        for (i, z) in [1.2, 1.4, 2.0].into_iter().enumerate() {
            assert!(t.watch(v(z), of, 1.0 + 0.1 * i as f64).is_some());
        }
        assert!(t.watch(v(2.0), of, 2.0).is_none());
        assert_eq!(t.past, vec![v(1.0)]);
        // A step asked for before the zoom has stood still counts it.
        assert_eq!(t.step(v(5.0), true), Some(v(2.0)));
        assert_eq!(t.step(v(2.0), true), Some(v(1.0)));
        assert_eq!(t.step(v(1.0), true), None);
        assert_eq!(t.step(v(1.0), false), Some(v(2.0)));
        assert_eq!(t.step(v(2.0), false), Some(v(5.0)));
        assert_eq!(t.step(v(5.0), false), None);
        // A new zoom after going back drops the views ahead.
        assert_eq!(t.step(v(5.0), true), Some(v(2.0)));
        t.settle(v(3.0));
        assert_eq!(t.step(v(3.0), false), None);
        // Another page starts anew.
        t.watch(v(9.0), (0, tracedraw_core::PageId(2)), 3.0);
        assert_eq!(t.step(v(9.0), true), None);
    }

    #[test]
    fn the_commands_go_back_to_the_view_before() {
        let mut app = App::headless();
        app.canvas_rect =
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let ctx = egui::Context::default();
        app.watch_zoom(&ctx);
        let before = app.view;
        app.set_zoom_percent(400.0);
        let after = app.view;
        app.zoom_trail_step(true);
        assert_eq!(app.view, before);
        app.zoom_trail_step(false);
        assert_eq!(app.view, after);
    }
}
