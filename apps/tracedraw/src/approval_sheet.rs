//! Object > Approval Sheet: the selected art on a ready page for the
//! client to approve, with its size, scale, colours and fonts, a picture
//! of it on a product and room to sign.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::sheet::{today, Sheet, A4};
use crate::ui::dialogs::{window, Dialog};
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use tracedraw_core::document::TextAlign;
use tracedraw_core::{Color, Fill, Shape, ShapeKind};

/// The dialog's fields, kept for the session.
#[derive(Debug, Clone, PartialEq)]
pub struct Approval {
    pub company: String,
    pub client: String,
    pub job: String,
    pub notes: String,
    pub colors: bool,
    pub fonts: bool,
    pub mockup: bool,
    pub signature: bool,
}

impl Default for Approval {
    fn default() -> Self {
        Approval {
            company: String::new(),
            client: String::new(),
            job: String::new(),
            notes: String::new(),
            colors: true,
            fonts: true,
            mockup: true,
            signature: true,
        }
    }
}

/// The most colours listed.
const MOST: usize = 12;

fn fonts_in(shapes: &[Shape], out: &mut Vec<String>) {
    for s in shapes {
        match &s.kind {
            ShapeKind::Text { spans, .. } => {
                for f in spans.iter().map(|s| &s.font_family) {
                    if !out.contains(f) {
                        out.push(f.clone());
                    }
                }
            }
            ShapeKind::Group { children } => fonts_in(children, out),
            ShapeKind::ClipFrame { contents, .. } => fonts_in(contents, out),
            _ => {}
        }
    }
}

/// "1:4" for a drawing four times smaller than the thing, "2:1" for one
/// twice as large.
pub(crate) fn scale_text(k: f64) -> String {
    let short = |v: f64| {
        let r = (v * 10.0).round() / 10.0;
        if (r - r.round()).abs() < 1e-9 { format!("{r:.0}") } else { format!("{r:.1}") }
    };
    if k >= 1.0 { format!("{}:1", short(k)) } else { format!("1:{}", short(1.0 / k)) }
}

impl App {
    pub fn open_approval(&mut self) {
        let mut st = (*self.more.approval).clone();
        if st.job.is_empty() {
            st.job = self.document_title().trim_end_matches('*').to_string();
        }
        self.dialog = Dialog::Approval(Box::new(st));
    }

    /// The sheet as a drawing.
    pub fn approval_sheet(&mut self, st: &Approval) -> Option<tracedraw_core::Document> {
        let shapes = self.selected_shapes();
        let bounds = self.drawn_selection_box()?;
        let (w, m) = (A4.width, 12.0);
        let mut s = Sheet::new(self, trf("approval.title", &[("job", st.job.trim())]), A4);
        s.text(m, m, &tr("approval.heading"), 20.0, true, TextAlign::Left);
        s.text(w - m, m + 2.0, &st.company, 11.0, true, TextAlign::Right);
        s.line(m, 23.0, w - m, 23.0, 0.4);
        let mut y = 27.0;
        for (key, value) in [("approval.client", &st.client), ("approval.job", &st.job)] {
            if !value.trim().is_empty() {
                s.text(m, y, &format!("{}: {}", tr(key), value.trim()), 11.0, false, TextAlign::Left);
                y += 6.0;
            }
        }
        s.text(w - m, 27.0, &format!("{}: {}", tr("approval.date"), today()), 11.0, false, TextAlign::Right);
        y = y.max(33.0) + 2.0;
        let foot = if st.signature { A4.height - 52.0 } else { A4.height - m };
        let mock = st.mockup.then(|| {
            let settings = self.mockup.clone();
            self.mockup_preview(&settings, 900).map(|m| m.0)
        });
        let mock = mock.flatten();

        // What stands under the art.
        let mut colors = Vec::new();
        if st.colors {
            App::colors_of(&shapes, &mut colors);
            colors.dedup();
        }
        let more = colors.len().saturating_sub(MOST);
        colors.truncate(MOST);
        let rows = colors.len().div_ceil(2);
        let mut fonts = Vec::new();
        if st.fonts {
            fonts_in(&shapes, &mut fonts);
        }
        let notes = if st.notes.trim().is_empty() { 0.0 } else { 8.0 + 4.8 * (st.notes.lines().count() as f64 + st.notes.len() as f64 / 100.0) };
        let below = 14.0
            + if rows > 0 { 8.0 + rows as f64 * 8.0 } else { 0.0 }
            + if fonts.is_empty() { 0.0 } else { 12.0 }
            + notes;
        let high = (foot - y - below).max(50.0);
        let full = w - 2.0 * m;
        let (aw, mw) = if mock.is_some() { (full * 0.56, full * 0.42) } else { (full, 0.0) };
        s.area(m, y, aw, high, Fill::None, 0.2);
        let (iw, ih) = (aw - 14.0, high - 14.0);
        let img = self.art_for_sheet(iw, ih)?;
        s.picture(m + 7.0, y + 7.0, iw, ih, &img, &st.job);
        if let Some(img) = &mock {
            s.area(w - m - mw, y, mw, high, Fill::None, 0.2);
            s.picture(w - m - mw + 2.0, y + 2.0, mw - 4.0, high - 4.0, img, &tr("approval.mockup"));
        }
        y += high + 4.0;
        let k = (iw / bounds.width()).min(ih / bounds.height());
        let size = trf(
            "approval.size",
            &[
                ("w", &crate::tracecut_cut::fmt_len(self.units, bounds.width())),
                ("h", &crate::tracecut_cut::fmt_len(self.units, bounds.height())),
                ("scale", &scale_text(k)),
            ],
        );
        s.text(m, y, &size, 11.0, true, TextAlign::Left);
        y += 8.0;
        if !colors.is_empty() {
            let words = if more > 0 { trf("approval.colors_more", &[("n", &more.to_string())]) } else { tr("approval.colors") };
            s.text(m, y, &words, 11.0, true, TextAlign::Left);
            y += 7.0;
            for (i, c) in colors.iter().enumerate() {
                let x = m + (i % 2) as f64 * full / 2.0;
                let at = y + (i / 2) as f64 * 8.0;
                s.area(x, at, 10.0, 6.0, Fill::Solid(*c), 0.1);
                let mut words = crate::ui::palette::color_values(*c);
                if let Color::Spot { ink, .. } = c {
                    if let Some(k) = self.doc().inks.iter().find(|k| k.id == *ink) {
                        words = format!("{}  {words}", k.name);
                    }
                }
                s.text(x + 13.0, at + 1.2, &format!("{words}   {}", c.to_hex()), 9.0, false, TextAlign::Left);
            }
            y += rows as f64 * 8.0 + 1.0;
        }
        if !fonts.is_empty() {
            s.text(m, y, &format!("{}: {}", tr("approval.fonts"), fonts.join(", ")), 10.0, false, TextAlign::Left);
            y += 8.0;
        }
        if !st.notes.trim().is_empty() {
            s.paragraph(m, y, full, &format!("{}: {}", tr("approval.notes"), st.notes.trim()), 10.0);
        }
        if st.signature {
            let y = A4.height - 48.0;
            s.line(m, y - 3.0, w - m, y - 3.0, 0.4);
            for (x, key) in [(m, "approval.ok"), (w / 2.0, "approval.again")] {
                s.area(x, y, 5.0, 5.0, Fill::None, 0.3);
                s.text(x + 7.5, y + 0.6, &tr(key), 11.0, false, TextAlign::Left);
            }
            for (x, l, key) in [(m, 110.0, "approval.signature"), (w - m - 60.0, 60.0, "approval.date")] {
                s.line(x, y + 25.0, x + l, y + 25.0, 0.3);
                s.text(x, y + 26.5, &tr(key), 9.0, false, TextAlign::Left);
            }
        }
        // The spot colours the squares show keep their names.
        s.doc.inks = self.doc().inks.clone();
        Some(s.doc)
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Approval, close: &mut bool) {
    let mut make = None;
    let title = tr("menu.object.approval");
    window(ctx, title.trim_end_matches('.').to_string()).show(ctx, |ui| {
        ui.set_width(380.0);
        egui::Grid::new("approval").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
            for (key, v) in [
                ("approval.company", &mut st.company),
                ("approval.client", &mut st.client),
                ("approval.job", &mut st.job),
            ] {
                ui.label(tr(key));
                ui.add(egui::TextEdit::singleline(v).desired_width(260.0)).rich_tip(keyed(key));
                ui.end_row();
            }
            ui.label(tr("approval.notes"));
            ui.add(egui::TextEdit::multiline(&mut st.notes).desired_rows(3).desired_width(260.0))
                .rich_tip(keyed("approval.notes"));
            ui.end_row();
        });
        for (key, v) in [
            ("approval.colors", &mut st.colors),
            ("approval.fonts", &mut st.fonts),
            ("approval.mockup", &mut st.mockup),
            ("approval.signature", &mut st.signature),
        ] {
            ui.checkbox(v, tr(key)).rich_tip(keyed(key));
        }
        ui.add_space(6.0);
        make = sheet_buttons(ui, close);
    });
    if let Some(pdf) = make {
        *close = true;
        app.more.approval = Box::new(st.clone());
        match app.approval_sheet(st) {
            Some(doc) => app.open_sheet(doc, pdf),
            None => app.status = tr("approval.nothing"),
        }
    }
}

/// Make the page, make it with its PDF, or Cancel.
pub(crate) fn sheet_buttons(ui: &mut egui::Ui, close: &mut bool) -> Option<bool> {
    use crate::ui::btn_icons::IconUi as _;
    let mut made = None;
    ui.horizontal(|ui| {
        if ui.ibutton("approval.make").rich_tip(keyed("approval.make")).clicked() {
            made = Some(false);
        }
        if ui.ibutton("approval.make_pdf").rich_tip(keyed("approval.make_pdf")).clicked() {
            made = Some(true);
        }
        if ui.button(tr("dialog.cancel")).rich_tip(keyed("dialog.cancel")).clicked() {
            *close = true;
        }
    });
    made
}
