//! Object > Object Code (SVG): the selected objects as the text of an SVG
//! file, to read and change by hand; what was changed comes back as
//! objects in the same place, in one undo step.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::ui::dialogs::{ok_cancel, window, Dialog};
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use tracedraw_core::geometry::{Affine, Vec2};
use tracedraw_core::{Command, Shape, ShapeId, ShapeKind};
use tracedraw_io::svg::{page_to_svg_with, SvgOptions, SvgText};

/// The dialog's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SvgCode {
    pub text: String,
    /// The text as it was first, and its objects.
    first: String,
    shapes: Vec<ShapeId>,
    /// The long data of pictures, shown as `[picture n]`.
    pictures: Vec<String>,
    /// Where the text's lower left corner lies on the page.
    at: Vec2,
    pub find: String,
    pub error: Option<String>,
}

/// Each picture's data taken out of the text.
fn shorten(text: &str) -> (String, Vec<String>) {
    const MARK: &str = ";base64,";
    let mut out = String::with_capacity(text.len().min(1 << 16));
    let mut data = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(MARK) {
        let (before, after) = rest.split_at(i + MARK.len());
        out.push_str(before);
        let end = after.find(['"', '\'', ')', '<']).unwrap_or(after.len());
        if end > 200 {
            data.push(after[..end].to_string());
            out.push_str(&format!("[picture {}]", data.len()));
        } else {
            out.push_str(&after[..end]);
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    (out, data)
}

impl SvgCode {
    fn whole(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (i, d) in self.pictures.iter().enumerate() {
            out = out.replace(&format!("[picture {}]", i + 1), d);
        }
        out
    }
}

impl App {
    pub fn open_svg_code(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        let (doc, bounds) = crate::export::selection_document(self);
        let opts = SvgOptions { text: SvgText::Text };
        let (text, pictures) = shorten(&page_to_svg_with(&doc, 0, &opts));
        self.dialog = Dialog::SvgCode(Box::new(SvgCode {
            first: text.clone(),
            text,
            shapes: self.selected_shapes().iter().map(|s| s.id).collect(),
            pictures,
            at: Vec2::new(bounds.x0, bounds.y0),
            ..Default::default()
        }));
    }

    /// Bring the changed text back as objects. An error keeps the text.
    pub fn apply_svg_code(&mut self, st: &SvgCode) -> Result<(), String> {
        if st.text == st.first {
            return Ok(());
        }
        let read = |text: &str| {
            tracedraw_io::svg_import::parse(&st.whole(text), &mut tracedraw_core::id::IdSource::default())
                .map(|i| i.shapes)
        };
        let new = read(&st.text)?;
        // Objects whose part of the text says what it said stay as they
        // are, with what an SVG file cannot hold.
        let old = read(&st.first).unwrap_or_default();
        // A lone group round everything is the file's, not the drawing's.
        let have: Vec<ShapeId> = st.shapes.iter().copied().filter(|id| self.doc().find_shape(*id).is_some()).collect();
        let Some(first) = have.first().copied() else {
            return Err(tr("svg_code.gone"));
        };
        let place = Affine::translate(st.at);
        let put = |app: &mut App, s: Shape, id: ShapeId| {
            let mut s = crate::app::reid_pub(s, id, &mut app.engine);
            s.transform_by(place);
            s
        };
        // Into the coordinates of the group the object lies in.
        let inside = |app: &App, id: ShapeId| {
            let page = app.selected_shapes().iter().find(|s| s.id == id).map(|s| s.transform)?;
            let own = app.doc().find_shape(id)?.transform;
            (own.determinant().abs() > 1e-12).then(|| (page * own.inverse()).inverse()).filter(|t| t.is_finite())
        };
        self.select(have.clone());
        let mut cmds = Vec::new();
        let mut now = have.clone();
        if new.is_empty() {
            cmds.push(Command::DeleteShapes { shapes: have });
            now.clear();
        } else if new.len() == have.len() && old.len() == have.len() {
            let mut replacements = Vec::new();
            for ((s, was), id) in new.into_iter().zip(old).zip(&have) {
                if same(&s, &was) {
                    continue;
                }
                let mut s = put(self, s, *id);
                if let Some(t) = inside(self, *id) {
                    s.transform_by(t);
                }
                if s.name.is_none() {
                    s.name = self.doc().find_shape(*id).and_then(|o| o.name.clone());
                }
                replacements.push((*id, s));
            }
            if replacements.is_empty() {
                return Ok(());
            }
            cmds.push(Command::ReplaceShapes { replacements });
        } else {
            let gid = self.engine.new_shape_id();
            let children: Vec<Shape> = new
                .into_iter()
                .map(|s| {
                    let id = self.engine.new_shape_id();
                    put(self, s, id)
                })
                .collect();
            let mut one = match <[Shape; 1]>::try_from(children) {
                Ok([s]) => s,
                Err(children) => Shape::new(gid, ShapeKind::Group { children }),
            };
            if let Some(t) = inside(self, first) {
                one.transform_by(t);
            }
            now = vec![one.id];
            cmds.push(Command::ReplaceShapes { replacements: vec![(first, one)] });
            if have.len() > 1 {
                cmds.push(Command::DeleteShapes { shapes: have[1..].to_vec() });
            }
        }
        self.engine.run_batch("Object Code", &cmds).map_err(|e| e.to_string())?;
        self.select(now);
        Ok(())
    }
}

/// Whether two objects read from a text are the same, their numbers
/// aside.
fn same(a: &Shape, b: &Shape) -> bool {
    fn bare(s: &Shape) -> Shape {
        let mut s = s.clone();
        s.id = ShapeId(0);
        match &mut s.kind {
            ShapeKind::Group { children } => children.iter_mut().for_each(|c| *c = bare(c)),
            ShapeKind::ClipFrame { frame, contents } => {
                **frame = bare(frame);
                contents.iter_mut().for_each(|c| *c = bare(c));
            }
            _ => {}
        }
        s
    }
    bare(a) == bare(b)
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut SvgCode, close: &mut bool) {
    let title = tr("menu.object.svg_code");
    let mut ok = false;
    window(ctx, title.trim_end_matches('.').to_string()).beside_drawing().show(ctx, |ui| {
        ui.set_width(560.0);
        ui.horizontal(|ui| {
            ui.label(tr("svg_code.find"));
            ui.add(egui::TextEdit::singleline(&mut st.find).desired_width(200.0))
                .rich_tip(keyed("svg_code.find"));
            if !st.find.is_empty() {
                let n = st.text.matches(st.find.as_str()).count();
                ui.label(trf("svg_code.found", &[("n", &n.to_string())]));
            }
        });
        let find = st.find.clone();
        // What is looked for shows marked.
        let mut marked = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap: f32| {
            let font = egui::TextStyle::Monospace.resolve(ui.style());
            let plain = egui::TextFormat { font_id: font.clone(), color: ui.visuals().text_color(), ..Default::default() };
            let hit = egui::TextFormat {
                font_id: font,
                color: ui.visuals().selection.stroke.color,
                background: ui.visuals().selection.bg_fill,
                ..Default::default()
            };
            let mut job = egui::text::LayoutJob::default();
            let s = text.as_str();
            let mut from = 0;
            if !find.is_empty() {
                for (i, m) in s.match_indices(find.as_str()) {
                    job.append(&s[from..i], 0.0, plain.clone());
                    job.append(m, 0.0, hit.clone());
                    from = i + m.len();
                }
            }
            job.append(&s[from..], 0.0, plain);
            job.wrap.max_width = f32::INFINITY;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        egui::ScrollArea::both().id_salt("svg_code_text").max_height(380.0).auto_shrink([false, false]).show(ui, |ui| {
            let r = ui
                .add(
                    egui::TextEdit::multiline(&mut st.text)
                        .code_editor()
                        .desired_rows(22)
                        .desired_width(f32::INFINITY)
                        .layouter(&mut marked),
                )
                .rich_tip(keyed("svg_code.text"));
            if r.changed() {
                st.error = None;
            }
        });
        ui.label(tr("svg_code.note"));
        if let Some(e) = &st.error {
            ui.colored_label(ui.visuals().error_fg_color, trf("svg_code.error", &[("why", e)]));
        }
        ui.add_space(4.0);
        ok = ok_cancel(ui, close);
    });
    if ok {
        if let Err(e) = app.apply_svg_code(st) {
            st.error = Some(e);
            *close = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::{Color, Fill};

    fn rect(app: &mut App, x: f64) -> ShapeId {
        let id = app
            .new_shape(ShapeKind::Rect { rect: Rect::new(x, 20.0, x + 10.0, 30.0), radius: 0.0, corners: None })
            .expect("rect");
        app.run(Command::SetFill { shapes: vec![id], fill: Fill::Solid(Color::rgb8(255, 0, 0)) });
        id
    }

    fn code(app: &mut App) -> SvgCode {
        app.open_svg_code();
        match std::mem::replace(&mut app.dialog, Dialog::None) {
            Dialog::SvgCode(st) => *st,
            _ => panic!("no dialog"),
        }
    }

    #[test]
    fn a_changed_color_comes_back_to_the_one_object_in_place() {
        let mut app = App::headless();
        let (a, b) = (rect(&mut app, 10.0), rect(&mut app, 40.0));
        app.select(vec![a, b]);
        let before = app.doc().find_shape(b).cloned();
        let mut st = code(&mut app);
        let i = st.text.to_lowercase().find("#ff0000").unwrap_or_else(|| panic!("{}", st.text));
        st.text.replace_range(i..i + 7, "#0000ff");
        app.apply_svg_code(&st).expect("read");
        let s = app.doc().find_shape(a).expect("there").clone();
        let Fill::Solid(c) = &s.fill else { panic!("{:?}", s.fill) };
        assert_eq!(c.to_rgb8(), [0, 0, 255]);
        let r = s.bounds();
        assert!((r.x0 - 10.0).abs() < 0.01 && (r.y0 - 20.0).abs() < 0.01 && (r.width() - 10.0).abs() < 0.01, "{r:?}");
        assert_eq!(app.doc().find_shape(b).cloned(), before, "the other is left alone");
        app.undo();
        let Fill::Solid(c) = &app.doc().find_shape(a).expect("there").fill else { panic!() };
        assert_eq!(c.to_rgb8(), [255, 0, 0]);
    }

    #[test]
    fn wrong_code_changes_nothing_and_added_objects_make_a_group() {
        let mut app = App::headless();
        let a = rect(&mut app, 10.0);
        app.select(vec![a]);
        let mut st = code(&mut app);
        let good = st.text.clone();
        st.text = good.replace("</svg>", "<g>");
        assert!(app.apply_svg_code(&st).is_err());
        assert!(app.doc().find_shape(a).is_some());
        st.text = good.replace("</svg>", "<circle cx=\"5\" cy=\"5\" r=\"3\"/></svg>");
        app.apply_svg_code(&st).expect("read");
        let s = app.selected_shapes();
        assert!(matches!(&s[0].kind, ShapeKind::Group { children } if children.len() == 2), "{s:?}");
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn picture_data_is_shortened_and_put_back() {
        let long = format!("<image href=\"data:image/png;base64,{}\"/>", "A".repeat(500));
        let (short, pictures) = shorten(&long);
        assert_eq!(short, "<image href=\"data:image/png;base64,[picture 1]\"/>");
        assert_eq!(SvgCode { pictures, ..Default::default() }.whole(&short), long);
    }
}
