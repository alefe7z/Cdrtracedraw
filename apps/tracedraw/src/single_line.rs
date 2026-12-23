//! Single-line fonts: letters made of one stroke, for cutters, engravers,
//! pens and lasers, which would trace both sides of an ordinary letter.
//! The fonts are SVG fonts in `assets/fonts/single-line` (see
//! `ATTRIBUTION.md`), read once when first used.

use std::collections::HashMap;
use std::sync::OnceLock;
use tracedraw_core::geometry::{Affine, BezPath, Point};
use tracedraw_core::{Shape, ShapeKind, TextAlign};

/// The fonts' names, as the menu lists them (names are not translated).
pub const NAMES: &[&str] = &[
    "path_fx.font_readability",
    "path_fx.font_tech",
    "path_fx.font_nixish",
    "path_fx.font_osmotron",
    "path_fx.font_allure",
    "path_fx.font_sans",
    "path_fx.font_script",
];

const FILES: [&str; 7] = [
    include_str!("../assets/fonts/single-line/EMSReadability.svg"),
    include_str!("../assets/fonts/single-line/EMSTech.svg"),
    include_str!("../assets/fonts/single-line/EMSNixish.svg"),
    include_str!("../assets/fonts/single-line/EMSOsmotron.svg"),
    include_str!("../assets/fonts/single-line/EMSAllure.svg"),
    include_str!("../assets/fonts/single-line/HersheySans1.svg"),
    include_str!("../assets/fonts/single-line/HersheyScript1.svg"),
];

struct Font {
    /// Units per em.
    em: f64,
    /// Each character's advance and strokes, y up.
    glyphs: HashMap<char, (f64, BezPath)>,
}

/// An attribute's value in one tag.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut rest = tag;
    while let Some(i) = rest.find(name) {
        let after = rest.get(i + name.len()..)?;
        let own = i == 0 || rest.as_bytes().get(i - 1).is_some_and(u8::is_ascii_whitespace);
        if let (true, Some(v)) = (own, after.strip_prefix("=\"")) {
            return v.split('"').next();
        }
        rest = after;
    }
    None
}

/// The one character of a `unicode` attribute, entities decoded.
fn character(v: &str) -> Option<char> {
    let code = match v {
        "&amp;" => return Some('&'),
        "&apos;" => return Some('\''),
        "&quot;" => return Some('"'),
        "&lt;" => return Some('<'),
        "&gt;" => return Some('>'),
        _ => v.strip_prefix("&#x").and_then(|h| h.strip_suffix(';')),
    };
    match code {
        Some(h) => char::from_u32(u32::from_str_radix(h, 16).ok()?),
        None => {
            let mut c = v.chars();
            c.next().filter(|_| c.next().is_none())
        }
    }
}

fn parse(svg: &str) -> Font {
    let number = |t: &str, n: &str| attr(t, n).and_then(|v| v.parse::<f64>().ok());
    let head = svg.split("<glyph").next().unwrap_or("");
    let em = number(head, "units-per-em").filter(|v| *v > 0.0).unwrap_or(1000.0);
    let usual = number(head, "horiz-adv-x").unwrap_or(em / 2.0);
    let mut glyphs = HashMap::new();
    for tag in svg.split("<glyph").skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        let Some(c) = attr(tag, "unicode").and_then(character) else {
            continue;
        };
        let path = attr(tag, "d")
            .and_then(|d| BezPath::from_svg(d).ok())
            .unwrap_or_default();
        glyphs.insert(c, (number(tag, "horiz-adv-x").unwrap_or(usual), path));
    }
    Font { em, glyphs }
}

fn font(i: usize) -> &'static Font {
    static FONTS: [OnceLock<Font>; 7] = [const { OnceLock::new() }; 7];
    let i = i.min(FILES.len() - 1);
    FONTS[i].get_or_init(|| parse(FILES[i]))
}

/// The width of `text`, in ems.
fn width(f: &Font, text: &str) -> f64 {
    text.chars()
        .map(|c| f.glyphs.get(&c).map_or(f.em * 0.3, |g| g.0))
        .sum::<f64>()
        / f.em
}

/// A text object's words as strokes, in the object's own space, its
/// first line on the same baseline; paragraph text wrapped to its frame.
/// None for other objects and for a text with no letter of the font.
pub fn outline(s: &Shape, which: usize, scale: f64) -> Option<BezPath> {
    let ShapeKind::Text {
        spans,
        origin,
        frame,
        align,
        ..
    } = &s.kind
    else {
        return None;
    };
    let f = font(which);
    let size = spans.first()?.size_pt * 25.4 / 72.0 * scale;
    if !(size > 1e-6 && size < 1e6) {
        return None;
    }
    let text = tracedraw_core::spans_text(spans);
    let mut lines: Vec<String> = Vec::new();
    for para in text.split(['\n', '\r', '\u{2028}', '\u{2029}']) {
        let Some(room) = frame.map(|b| b.width / size) else {
            lines.push(para.to_string());
            continue;
        };
        let mut line = String::new();
        for word in para.split(' ') {
            let next = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if width(f, &next) > room && !line.is_empty() {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = next;
            }
        }
        lines.push(line);
    }
    let mut out = BezPath::new();
    // A frame's first baseline lies an ascent below its top.
    let mut y = origin.y - if frame.is_some() { size * 0.8 } else { 0.0 };
    for l in &lines {
        let w = width(f, l) * size;
        let room = frame.map_or(0.0, |b| b.width);
        let mut x = origin.x
            + match align {
                TextAlign::Center => (room - w) / 2.0,
                TextAlign::Right => room - w,
                _ => 0.0,
            };
        for c in l.chars() {
            let Some((advance, path)) = f.glyphs.get(&c) else {
                x += size * 0.3;
                continue;
            };
            let k = size / f.em;
            let t = Affine::translate(Point::new(x, y).to_vec2()) * Affine::scale(k);
            out.extend(t * path.clone());
            x += advance * k;
        }
        y -= size * 1.2;
    }
    (!out.elements().is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Shape as _;
    use tracedraw_core::{ShapeId, TextSpan};

    fn text(t: &str) -> Shape {
        Shape::new(
            ShapeId(1),
            ShapeKind::Text {
                spans: vec![TextSpan::new(t, "Arial".to_string(), 72.0)],
                origin: Point::new(10.0, 20.0),
                frame: None,
                align: TextAlign::Left,
                para: Default::default(),
                on_path: None,
            },
        )
    }

    #[test]
    fn every_font_writes_portuguese() {
        for i in 0..FILES.len() {
            let f = font(i);
            for c in "ABCabc0123ãõçéêáíóúâôàÃÇÉ".chars() {
                let g = f.glyphs.get(&c).unwrap_or_else(|| panic!("{} {c}", NAMES[i]));
                assert!(!g.1.elements().is_empty(), "{} {c}", NAMES[i]);
            }
        }
    }

    #[test]
    fn letters_stand_on_the_texts_baseline_at_its_size() {
        let b = outline(&text("H"), 5, 1.0).expect("H").bounding_box();
        assert!((b.y0 - 20.0).abs() < 1.0 && b.x0 > 9.0, "{b:?}");
        // 72 pt is 25.4 mm; a capital is most of it.
        assert!(b.height() > 12.0 && b.height() < 25.4, "{b:?}");
        let two = outline(&text("H\nH"), 5, 1.0).expect("HH").bounding_box();
        assert!(two.y0 < b.y0 - 25.0);
    }
}
