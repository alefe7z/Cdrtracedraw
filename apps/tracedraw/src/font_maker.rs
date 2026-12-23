//! Font from Objects (Text menu): the selected drawings become the
//! characters of a font, saved as a TrueType or an SVG font file.
//!
//! The objects are read row by row, left to right, and take the
//! characters typed in the dialog in that order; an object whose name is
//! a single character is that character. See docs/behavior/font-from-objects.md.

use crate::app::App;
use crate::i18n::{tr, trf};
use tracedraw_core::geometry::{Affine, BezPath, Rect, Shape as _};
use tracedraw_core::{Fill, Shape, ShapeKind};
use tracedraw_io::font_file::{to_svg_font, to_ttf, wind, FontSpec, Glyph};

/// The characters asked for first.
const FIRST: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,;:!?-()\"'";
/// Font units: the em, and how tall the capitals come out.
const UNITS: f64 = 1000.0;
const CAPS: f64 = 700.0;

/// The dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct FontMaker {
    pub family: String,
    pub characters: String,
    /// Percent of the height of the capitals.
    pub gap: f64,
    pub space: f64,
    /// An SVG font rather than a TrueType one.
    pub svg: bool,
    /// Use the font in the program at once.
    pub install: bool,
}

impl Default for FontMaker {
    fn default() -> Self {
        FontMaker {
            family: String::new(),
            characters: FIRST.into(),
            gap: 12.0,
            space: 40.0,
            svg: false,
            install: true,
        }
    }
}

/// A drawing for a character: its name, its box and its outline, on the page.
struct Piece {
    name: Option<char>,
    area: Rect,
    path: BezPath,
}

/// What an object fills on the page, its outline's band included.
fn filled(s: &Shape, parent: Affine, out: &mut BezPath) {
    if !s.visible {
        return;
    }
    let t = parent * s.transform;
    let drawn = tracedraw_core::live::evaluate(s);
    for extra in &drawn.below {
        filled(extra, parent, out);
    }
    match &drawn.main.kind {
        ShapeKind::Group { children } => children.iter().for_each(|c| filled(c, t, out)),
        ShapeKind::ClipFrame { frame, .. } => filled(frame, t, out),
        ShapeKind::Bitmap { .. } => {}
        _ => {
            let path = drawn.main.local_path();
            if !path.is_finite() {
                return;
            }
            if !matches!(drawn.main.fill, Fill::None) {
                out.extend(wind(&(t * path.clone())));
            }
            if let Some(k) = &drawn.main.stroke {
                out.extend(wind(&(t * tracedraw_core::shaping::stroke_area(&path, k))));
            }
        }
    }
    for extra in &drawn.above {
        filled(extra, parent, out);
    }
}

/// The boxes in reading order: rows from the top, each left to right.
fn rows(areas: &[Rect]) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..areas.len()).collect();
    // The tallest first, so commas and dots join the letters' row.
    order.sort_by(|a, b| areas[*b].height().total_cmp(&areas[*a].height()));
    let mut out: Vec<(Rect, Vec<usize>)> = Vec::new();
    for i in order {
        let y = areas[i].center().y;
        // The nearest row whose tallest object it stands beside.
        let near = out
            .iter_mut()
            .filter(|(r, _)| {
                let slack = r.height() * 0.15;
                y > r.y0 - slack && y < r.y1 + slack
            })
            .min_by(|a, b| {
                let d = |r: &Rect| (r.center().y - y).abs();
                d(&a.0).total_cmp(&d(&b.0))
            });
        match near {
            Some((_, row)) => row.push(i),
            None => out.push((areas[i], vec![i])),
        }
    }
    out.sort_by(|a, b| b.0.center().y.total_cmp(&a.0.center().y));
    out.into_iter()
        .map(|(_, mut row)| {
            row.sort_by(|a, b| areas[*a].x0.total_cmp(&areas[*b].x0));
            row
        })
        .collect()
}

/// The line a row stands on: the foot most of its objects share.
fn baseline(row: &[usize], areas: &[Rect]) -> f64 {
    let tall = row.iter().map(|i| areas[*i].height()).fold(0.0, f64::max);
    let near = |y: f64| {
        row.iter()
            .filter(|i| (areas[**i].y0 - y).abs() < tall * 0.06)
            .count()
    };
    // Round letters reach a little below it: of equals, the higher.
    row.iter()
        .map(|i| areas[*i].y0)
        .max_by(|a, b| near(*a).cmp(&near(*b)).then(a.total_cmp(b)))
        .unwrap_or(0.0)
}

/// Each object's character, in the order of `named` (reading order): the
/// one it is named after, or the next of `typed` that no object has.
pub fn characters(named: &[Option<char>], typed: &str) -> Vec<Option<char>> {
    let mut used: Vec<char> = named.iter().flatten().copied().collect();
    let mut next = typed.chars().filter(|c| !c.is_whitespace() && !c.is_control());
    named
        .iter()
        .map(|n| {
            n.or_else(|| {
                let c = next.by_ref().find(|c| !used.contains(c))?;
                used.push(c);
                Some(c)
            })
        })
        .collect()
}

/// The font of the pieces, with how many got no character.
fn font_of(st: &FontMaker, pieces: &[Piece]) -> (FontSpec, usize) {
    let areas: Vec<Rect> = pieces.iter().map(|p| p.area).collect();
    let rows = rows(&areas);
    let order: Vec<usize> = rows.iter().flatten().copied().collect();
    let named: Vec<Option<char>> = order.iter().map(|i| pieces[*i].name).collect();
    let chars = characters(&named, &st.characters);
    let foot: Vec<f64> = rows
        .iter()
        .flat_map(|r| std::iter::repeat_n(baseline(r, &areas), r.len()))
        .collect();
    // Capitals and figures set the size; without them the tallest.
    let height = |plain: bool| {
        order
            .iter()
            .zip(&chars)
            .zip(&foot)
            .filter(|((_, c), _)| !plain || c.is_some_and(|c| c.is_uppercase() || c.is_numeric()))
            .map(|((i, _), y)| areas[*i].y1 - y)
            .collect::<Vec<f64>>()
    };
    let mut tall = height(true);
    tall.sort_by(f64::total_cmp);
    let cap = match tall.get(tall.len() / 2) {
        Some(h) if *h > 1e-6 => *h,
        _ => height(false).into_iter().fold(1e-6, f64::max),
    };
    let k = CAPS / cap;
    let side = CAPS * st.gap.clamp(-50.0, 200.0) / 200.0;
    let mut glyphs = Vec::new();
    for ((i, c), y) in order.iter().zip(&chars).zip(&foot) {
        let Some(ch) = *c else { continue };
        let b = areas[*i];
        let to = Affine::translate((side, 0.0)) * Affine::scale(k) * Affine::translate((-b.x0, -y));
        glyphs.push(Glyph {
            ch,
            advance: (b.width() * k + 2.0 * side).max(1.0),
            path: to * pieces[*i].path.clone(),
        });
    }
    let left_out = chars.iter().filter(|c| c.is_none()).count();
    let family = st.family.trim();
    let spec = FontSpec {
        family: if family.is_empty() { tr("font_maker.my_font") } else { family.into() },
        units: UNITS as u16,
        ascent: 800.0,
        descent: 200.0,
        cap_height: CAPS,
        space: CAPS * st.space.clamp(1.0, 500.0) / 100.0,
        glyphs,
    };
    (spec, left_out)
}

impl App {
    fn font_pieces(&self) -> Vec<Piece> {
        self.selected_rc()
            .iter()
            .filter_map(|s| {
                let mut path = BezPath::new();
                filled(s, Affine::IDENTITY, &mut path);
                if path.elements().is_empty() {
                    return None;
                }
                let mut name = s.name.as_deref().unwrap_or("").trim().chars();
                let one = name.next().filter(|_| name.next().is_none());
                Some(Piece {
                    name: one,
                    area: path.bounding_box(),
                    path,
                })
            })
            .collect()
    }

    /// The characters the selection gives now, in reading order, and how
    /// many objects have none.
    pub(crate) fn font_maker_reading(&self, st: &FontMaker) -> (String, usize) {
        let (spec, left) = font_of(st, &self.font_pieces());
        (spec.glyphs.iter().map(|g| g.ch).collect(), left)
    }

    /// The font file's bytes, or why there is none.
    pub fn font_from_selection(&self, st: &FontMaker) -> Result<Vec<u8>, String> {
        let (spec, _) = font_of(st, &self.font_pieces());
        if spec.glyphs.is_empty() {
            return Err(tr("font_maker.nothing"));
        }
        if st.svg {
            return Ok(to_svg_font(&spec).into_bytes());
        }
        to_ttf(&spec).ok_or_else(|| tr("font_maker.nothing"))
    }

    /// Save the font where the person says, and use it at once if asked.
    pub(crate) fn save_font_from_selection(&mut self, st: &FontMaker) {
        let bytes = match self.font_from_selection(st) {
            Ok(b) => b,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let ext = if st.svg { "svg" } else { "ttf" };
        let family = st.family.trim();
        let name = if family.is_empty() { tr("font_maker.my_font") } else { family.to_string() };
        let install = st.install && !st.svg;
        crate::files::Dialog::new()
            .set_title(crate::files::Dialog::command_title("menu.text.font_maker"))
            .add_filter(tr(if st.svg { "font_maker.svg" } else { "font_maker.ttf" }), &[ext])
            .set_file_name(format!("{}.{ext}", crate::export_assets::file_stem(&name)))
            .save_file(self, move |app, path| {
                if let Err(e) = crate::files::write(&path, bytes) {
                    app.status = e.to_string();
                    return;
                }
                if install {
                    let _ = tracedraw_text::fonts().install_paths(&[path.clone()]);
                }
                app.status = trf(
                    if install { "font_maker.saved_ready" } else { "font_maker.saved" },
                    &[("name", &path.display().to_string())],
                );
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(app: &mut App, r: Rect, name: &str) {
        let id = app
            .new_shape(ShapeKind::Rect { rect: r, radius: 0.0, corners: None })
            .expect("rect");
        app.run(tracedraw_core::Command::SetFill {
            shapes: vec![id],
            fill: Fill::Solid(tracedraw_core::Color::BLACK),
        });
        app.run(tracedraw_core::Command::SetStroke { shapes: vec![id], stroke: None });
        if !name.is_empty() {
            app.run(tracedraw_core::Command::SetShapeName { shape: id, name: Some(name.into()) });
        }
    }

    #[test]
    fn rows_are_read_and_stand_on_their_line() {
        let mut app = App::headless();
        // Drawn out of order: the second row first; a comma that hangs
        // under its row's line and a letter named after itself.
        boxed(&mut app, Rect::new(0.0, 0.0, 10.0, 20.0), "");
        boxed(&mut app, Rect::new(40.0, 50.0, 50.0, 70.0), "Z");
        boxed(&mut app, Rect::new(0.0, 50.0, 10.0, 70.0), "");
        boxed(&mut app, Rect::new(20.0, 50.0, 40.0, 70.0), "");
        boxed(&mut app, Rect::new(60.0, 47.0, 62.0, 53.0), "");
        app.select_all();
        let st = FontMaker { characters: "AZB,C".into(), gap: 0.0, ..FontMaker::default() };
        assert_eq!(app.font_maker_reading(&st), ("ABZ,C".into(), 0));
        let (spec, _) = font_of(&st, &app.font_pieces());
        let g = |c: char| spec.glyphs.iter().find(|g| g.ch == c).unwrap();
        assert!((g('A').advance - 350.0).abs() < 1.0);
        assert!((g('B').advance - 700.0).abs() < 1.0);
        assert!((g('C').path.bounding_box().y1 - 700.0).abs() < 1.0);
        assert!((g(',').path.bounding_box().y0 + 105.0).abs() < 1.0);
        let bytes = app.font_from_selection(&st).unwrap();
        assert_eq!(&bytes[..4], [0, 1, 0, 0]);
        let svg = app.font_from_selection(&FontMaker { svg: true, ..st.clone() }).unwrap();
        assert!(String::from_utf8(svg).unwrap().contains("<glyph unicode=\"Z\""));
        // More objects than characters: said, not guessed.
        let few = FontMaker { characters: "A".into(), ..st };
        assert_eq!(app.font_maker_reading(&few).1, 3);
        app.select(vec![]);
        assert!(app.font_from_selection(&few).is_err());
    }

    #[test]
    fn the_font_writes_text_in_the_program() {
        let mut app = App::headless();
        boxed(&mut app, Rect::new(0.0, 0.0, 10.0, 20.0), "A");
        app.select_all();
        let st = FontMaker { family: "Feita Agora".into(), ..FontMaker::default() };
        let bytes = app.font_from_selection(&st).unwrap();
        let added = tracedraw_text::fonts().add_fonts(vec![bytes]);
        assert_eq!(added, ["Feita Agora"]);
    }
}
