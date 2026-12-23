//! Xfig import (`.fig`, formats 3.0 to 3.2): ellipses, polylines, boxes,
//! polygons, splines, arcs and texts, with their colours, shades, dashes
//! and depths. Compounds are taken apart; pictures linked from other
//! files are skipped with a warning.

pub use crate::plt::Imported;

use tracedraw_core::document::{ParagraphStyle, Shape, ShapeKind, TextAlign, TextSpan};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Size, Vec2};
use tracedraw_core::id::IdSource;
use tracedraw_core::style::{LineCap, LineJoin, Stroke};
use tracedraw_core::{Color, Fill};

/// Objects and points at most.
const MOST: usize = 2_000_000;

/// The 32 colours every file has.
const COLORS: [u32; 32] = [
    0x000000, 0x0000ff, 0x00ff00, 0x00ffff, 0xff0000, 0xff00ff, 0xffff00, 0xffffff, 0x000090,
    0x0000b0, 0x0000d0, 0x87ceff, 0x009000, 0x00b000, 0x00d000, 0x009090, 0x00b0b0, 0x00d0d0,
    0x900000, 0xb00000, 0xd00000, 0x900090, 0xb000b0, 0xd000d0, 0x803000, 0xa04000, 0xc06000,
    0xff8080, 0xffa0a0, 0xffc0c0, 0xffe0e0, 0xffd700,
];

const FONTS: [&str; 35] = [
    "Times New Roman", "Times New Roman", "Times New Roman", "Times New Roman", "AvantGarde",
    "AvantGarde", "AvantGarde", "AvantGarde", "Bookman", "Bookman", "Bookman", "Bookman",
    "Courier New", "Courier New", "Courier New", "Courier New", "Arial", "Arial", "Arial",
    "Arial", "Arial Narrow", "Arial Narrow", "Arial Narrow", "Arial Narrow", "Century Schoolbook",
    "Century Schoolbook", "Century Schoolbook", "Century Schoolbook", "Palatino", "Palatino",
    "Palatino", "Palatino", "Symbol", "Zapf Chancery", "Zapf Dingbats",
];

/// True when the bytes begin as an Xfig file does.
pub fn is_fig(b: &[u8]) -> bool {
    b.starts_with(b"#FIG ")
}

struct Look {
    fill: Fill,
    stroke: Option<Stroke>,
}

struct Reader<'a> {
    lines: std::iter::Peekable<std::vec::IntoIter<&'a str>>,
    colors: Vec<(i64, u32)>,
    /// mm for a unit.
    k: f64,
    ids: &'a mut IdSource,
    out: Vec<(i64, Shape)>,
    warnings: Vec<String>,
}

fn numbers(s: &str) -> Vec<f64> {
    s.split_ascii_whitespace()
        .map_while(|v| v.parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect()
}

fn mix(a: u32, b: u32, t: f64) -> Color {
    let at = |i: u32| {
        let (a, b) = (f64::from(a >> i & 255), f64::from(b >> i & 255));
        (a + (b - a) * t).round() as u8
    };
    Color::rgb8(at(16), at(8), at(0))
}

impl Reader<'_> {
    fn color(&self, i: i64) -> u32 {
        if let Some(c) = self.colors.iter().find(|c| c.0 == i) {
            return c.1;
        }
        usize::try_from(i).ok().and_then(|i| COLORS.get(i)).copied().unwrap_or(0)
    }

    /// `n` numbers, from the next lines.
    fn take(&mut self, n: usize) -> Vec<f64> {
        let mut v = Vec::new();
        while v.len() < n.min(MOST) {
            let Some(l) = self.lines.peek() else { break };
            let more = numbers(l);
            if more.is_empty() {
                break;
            }
            v.extend(more);
            self.lines.next();
        }
        v
    }

    fn at(&self, x: f64, y: f64) -> Point {
        Point::new(x * self.k, -y * self.k)
    }

    /// `v`: line style, thickness, pen colour, fill colour, depth, pen
    /// style, area fill, dash length, as each object gives them.
    fn look(&self, v: &[f64], cap: i64, join: i64) -> Look {
        let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
        let (style, width) = (g(0) as i64, g(1));
        // Thickness in 80ths of an inch.
        let mm = width * 25.4 / 80.0;
        let dash = (g(7) * 25.4 / 80.0).max(0.1) / mm.max(1e-6);
        let stroke = (width > 0.0).then(|| Stroke {
            width: mm.min(1000.0),
            color: mix(self.color(g(2) as i64), 0, 0.0),
            dash: match style {
                1 => vec![dash, dash],
                2 => vec![0.2, dash],
                3 => vec![dash, dash / 2.0, 0.2, dash / 2.0],
                4 => vec![dash, dash / 3.0, 0.2, dash / 3.0, 0.2, dash / 3.0],
                5 => vec![dash, dash / 4.0, 0.2, dash / 4.0, 0.2, dash / 4.0, 0.2, dash / 4.0],
                _ => Vec::new(),
            },
            cap: match cap {
                1 => LineCap::Round,
                2 => LineCap::Square,
                _ => LineCap::Butt,
            },
            join: match join {
                1 => LineJoin::Round,
                2 => LineJoin::Bevel,
                _ => LineJoin::Miter,
            },
            ..Default::default()
        });
        let (index, area) = (g(3) as i64, g(6) as i64);
        let c = self.color(index);
        let fill = match area {
            // Black and the default colour go from white to black.
            0..=20 if index <= 0 => Fill::Solid(mix(0xffffff, 0, area as f64 / 20.0)),
            0..=20 => Fill::Solid(mix(0, c, area as f64 / 20.0)),
            21..=40 => Fill::Solid(mix(c, 0xffffff, (area - 20) as f64 / 20.0)),
            // A pattern: its colour, plain.
            41.. => Fill::Solid(mix(c, 0, 0.0)),
            _ => Fill::None,
        };
        Look { fill, stroke }
    }

    fn push(&mut self, depth: f64, path: BezPath, closed: bool, look: Look) {
        if path.elements().len() < 2 || !path.is_finite() || self.out.len() >= MOST {
            return;
        }
        if look.fill == Fill::None && look.stroke.is_none() {
            return;
        }
        let mut s = Shape::new(self.ids.shape(), ShapeKind::Path { path, closed });
        s.fill = look.fill;
        s.stroke = look.stroke;
        self.out.push((depth as i64, s));
    }

    fn arrows(&mut self, forward: bool, backward: bool) {
        for _ in 0..usize::from(forward) + usize::from(backward) {
            self.lines.next();
        }
    }

    fn object(&mut self, line: &str) {
        let v = numbers(line);
        let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
        match g(0) as i64 {
            0 => {
                let mut it = line.split_ascii_whitespace().skip(1);
                if let (Some(n), Some(c)) = (it.next(), it.next()) {
                    if let (Ok(n), Ok(c)) =
                        (n.parse(), u32::from_str_radix(c.trim_start_matches('#'), 16))
                    {
                        self.colors.push((n, c));
                    }
                }
            }
            1 if v.len() >= 16 => {
                let look = self.look(&v[2..10], 0, 0);
                let e = kurbo::Ellipse::new(self.at(g(12), g(13)), (g(14) * self.k, g(15) * self.k), g(11));
                self.push(g(6), kurbo::Shape::to_path(&e, 0.01), true, look);
            }
            2 if v.len() >= 16 => {
                let kind = g(1) as i64;
                self.arrows(g(13) != 0.0, g(14) != 0.0);
                if kind == 5 {
                    self.lines.next();
                    self.warnings.push("a linked picture was left out".into());
                }
                let c = self.take((g(15).max(0.0) as usize).saturating_mul(2));
                if kind == 5 {
                    return;
                }
                let pts: Vec<Point> = c.chunks_exact(2).map(|p| self.at(p[0], p[1])).collect();
                let look = self.look(&v[2..10], g(11) as i64, g(10) as i64);
                if pts.is_empty() {
                    return;
                }
                let closed = matches!(kind, 2..=4);
                let path = if kind == 4 {
                    // The corner radius in 80ths of an inch.
                    let r = g(12) * 25.4 / 80.0;
                    let b = pts.iter().fold(Rect::from_points(pts[0], pts[0]), |b, p| b.union_pt(*p));
                    kurbo::Shape::to_path(&b.to_rounded_rect(r), 0.01)
                } else {
                    let mut p = BezPath::new();
                    for (i, q) in pts.iter().enumerate() {
                        if i == 0 {
                            p.move_to(*q);
                        } else if !(closed && i + 1 == pts.len() && (*q - pts[0]).hypot() < 1e-9) {
                            p.line_to(*q);
                        }
                    }
                    if closed {
                        p.close_path();
                    }
                    p
                };
                self.push(g(6), path, closed, look);
            }
            3 if v.len() >= 14 => {
                let kind = g(1) as i64;
                self.arrows(g(11) != 0.0, g(12) != 0.0);
                let n = g(13).max(0.0) as usize;
                let c = self.take(n.saturating_mul(2));
                let pull = self.take(n);
                let pts: Vec<Point> = c.chunks_exact(2).map(|p| self.at(p[0], p[1])).collect();
                let look = self.look(&v[2..10], g(10) as i64, 1);
                let closed = kind % 2 == 1;
                let path = spline(&pts, &pull, closed, matches!(kind, 2 | 3));
                self.push(g(6), path, closed, look);
            }
            4 if v.len() >= 13 => {
                let Some(text) = after_fields(line, 13) else {
                    return;
                };
                let text = unescape(text);
                if text.is_empty() {
                    return;
                }
                let flags = g(8) as i64;
                let font = g(5) as i64;
                // 4: the font is a PostScript one.
                let family = if flags & 4 != 0 {
                    usize::try_from(font).ok().and_then(|f| FONTS.get(f)).copied()
                } else {
                    ["Times New Roman", "Times New Roman", "Times New Roman", "Times New Roman", "Arial", "Courier New"]
                        .get(font.max(0) as usize)
                        .copied()
                }
                .unwrap_or("Times New Roman");
                let mut span =
                    TextSpan::new(text, family.to_string(), g(6).clamp(0.5, 10_000.0));
                if flags & 4 != 0 && (0..32).contains(&font) {
                    span.italic = font % 2 == 1;
                    span.bold = font % 4 >= 2;
                }
                let mut s = Shape::new(
                    self.ids.shape(),
                    ShapeKind::Text {
                        spans: vec![span],
                        origin: Point::ZERO,
                        frame: None,
                        align: match g(1) as i64 {
                            1 => TextAlign::Center,
                            2 => TextAlign::Right,
                            _ => TextAlign::Left,
                        },
                        para: ParagraphStyle::default(),
                        on_path: None,
                    },
                );
                s.fill = Fill::Solid(mix(self.color(g(2) as i64), 0, 0.0));
                s.stroke = None;
                s.transform =
                    Affine::translate(self.at(g(11), g(12)).to_vec2()) * Affine::rotate(g(7));
                self.out.push((g(3) as i64, s));
            }
            5 if v.len() >= 22 => {
                self.arrows(g(12) != 0.0, g(13) != 0.0);
                let look = self.look(&v[2..10], g(10) as i64, 0);
                let c = self.at(g(14), g(15));
                let (a, b) = (self.at(g(16), g(17)), self.at(g(20), g(21)));
                let r = (a - c).hypot();
                let (t0, t1) = ((a - c).atan2(), (b - c).atan2());
                // Direction 1 is counterclockwise as seen.
                let turn = std::f64::consts::TAU;
                let sweep = if g(11) as i64 == 1 {
                    (t1 - t0).rem_euclid(turn)
                } else {
                    -((t0 - t1).rem_euclid(turn))
                };
                let arc = kurbo::Arc::new(c, (r, r), t0, sweep, 0.0);
                let mut p = BezPath::new();
                p.move_to(a);
                p.extend(arc.append_iter(0.01));
                let wedge = g(1) as i64 == 2;
                if wedge {
                    p.line_to(c);
                    p.close_path();
                }
                self.push(g(6), p, wedge, look);
            }
            _ => {}
        }
    }
}

/// `line` from its field `n` on, past one space.
fn after_fields(line: &str, n: usize) -> Option<&str> {
    let mut rest = line.trim_start();
    for _ in 0..n {
        let end = rest.find(char::is_whitespace)?;
        rest = &rest[end..];
        let next = rest.trim_start();
        if next.is_empty() {
            return None;
        }
        // The text itself may begin with spaces.
        rest = next;
    }
    Some(rest)
}

/// Octal codes and the end mark `\001` of a text.
fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut c = s.chars().peekable();
    while let Some(ch) = c.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let mut code = 0u32;
        let mut n = 0;
        while let Some(d) = c.peek().and_then(|d| d.to_digit(8)).filter(|_| n < 3) {
            code = code * 8 + d;
            n += 1;
            c.next();
        }
        match (n, code) {
            (0, _) => out.extend(c.next()),
            (_, 1) => break,
            (_, v) => out.extend(char::from_u32(v & 255)),
        }
    }
    out
}

/// A curve by its points: near them, or through them, each point pulling
/// as its factor says (over 0 near, under 0 through, 0 a corner).
fn spline(p: &[Point], pull: &[f64], closed: bool, through: bool) -> BezPath {
    let mut out = BezPath::new();
    let n = p.len();
    // Fewer than three points draw no curve.
    if n < 3 {
        for (i, q) in p.iter().enumerate() {
            if i == 0 {
                out.move_to(*q);
            } else {
                out.line_to(*q);
            }
        }
        return out;
    }
    let f = |i: usize| {
        let end = !closed && (i == 0 || i + 1 == n);
        if end {
            return 0.0;
        }
        pull.get(i).copied().unwrap_or(if through { -1.0 } else { 1.0 }).clamp(-1.0, 1.0)
    };
    // Where the curve passes by each point, and the way it goes there.
    let near = |i: usize| {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let s = f(i);
        let way = (c - a) * (s.abs() / 6.0);
        if s > 0.0 {
            (b + ((a - b) + (c - b)) * (s / 6.0), way)
        } else {
            (b, way)
        }
    };
    let (first, mut way) = near(0);
    out.move_to(first);
    let mut at = first;
    let last = if closed { n } else { n - 1 };
    for i in 1..=last {
        let (q, w) = near(i % n);
        let line = way == Vec2::ZERO && w == Vec2::ZERO;
        if line {
            out.line_to(q);
        } else {
            out.curve_to(at + way, q - w, q);
        }
        (at, way) = (q, w);
    }
    if closed {
        out.close_path();
    }
    out
}

/// Read an Xfig file. The page is as large as what is drawn.
pub fn parse(b: &[u8], ids: &mut IdSource) -> Result<Imported, String> {
    if !is_fig(b) {
        return Err("not an Xfig file".into());
    }
    let text: String = match std::str::from_utf8(b) {
        Ok(s) => s.into(),
        Err(_) => b.iter().map(|b| char::from(*b)).collect(),
    };
    let version = text[5..].split_ascii_whitespace().next().unwrap_or("").to_string();
    if !version.starts_with('3') {
        return Err(format!("Xfig format {version}; 3.0 to 3.2 are read"));
    }
    let lines: Vec<&str> = text
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    // The units line: "1200 2" after the words of the header.
    let head = lines
        .iter()
        .take(12)
        .position(|l| {
            let v = numbers(l);
            v.len() == 2 && v[0] > 0.0 && l.split_ascii_whitespace().count() == 2
        })
        .ok_or("the file's units are missing")?;
    let per_inch = numbers(lines[head])[0];
    let mut r = Reader {
        lines: lines[head + 1..].to_vec().into_iter().peekable(),
        colors: Vec::new(),
        k: 25.4 / per_inch,
        ids,
        out: Vec::new(),
        warnings: Vec::new(),
    };
    while let Some(l) = r.lines.next() {
        r.object(l);
    }
    if r.out.is_empty() {
        return Err("nothing drawn in the file".into());
    }
    // The deepest first.
    r.out.sort_by_key(|(d, _)| std::cmp::Reverse(*d));
    let mut shapes: Vec<Shape> = r.out.into_iter().map(|o| o.1).collect();
    let b = shapes
        .iter()
        .map(Shape::bounds)
        .filter(|b| b.is_finite())
        .reduce(|a, b| a.union(b))
        .unwrap_or(Rect::new(0.0, 0.0, 100.0, 100.0));
    let edge = 5.0;
    let t = Affine::translate((edge - b.x0, edge - b.y0));
    shapes.iter_mut().for_each(|s| s.transform_by(t));
    r.warnings.dedup();
    Ok(Imported {
        shapes,
        size: Size::new(
            (b.width() + 2.0 * edge).clamp(1.0, 50_000.0),
            (b.height() + 2.0 * edge).clamp(1.0, 50_000.0),
        ),
        warnings: r.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "#FIG 3.2  Produced by xfig\nPortrait\nCenter\nMetric\nA4\n100.00\nSingle\n-2\n1200 2\n0 32 #abcdef\n6 0 0 10 10\n2 2 0 1 0 32 50 -1 20 0.000 0 0 -1 0 0 5\n\t 0 0 1200 0 1200 600 0 600 0 0\n-6\n1 3 0 2 4 7 60 -1 -1 0.000 1 0.0000 600 600 300 300 600 600 900 600\n3 0 0 1 1 7 50 -1 -1 0.000 0 0 0 3\n\t 0 0 600 600 1200 0\n\t 0.000 1.000 0.000\n5 1 0 1 0 7 50 -1 -1 0.000 0 1 0 0 600.000 600.000 900 600 600 300 300 600\n4 1 1 40 -1 16 12 0.0000 4 135 450 600 300 Caf\\351 a\\001\n2 1 1 1 0 7 50 -1 -1 4.000 0 0 -1 1 0 2\n\t1 1 1.00 60.00 120.00\n\t 0 0 0 1200\n";

    #[test]
    fn every_kind_of_object_is_read() {
        let i = parse(FILE.as_bytes(), &mut IdSource::default()).unwrap();
        assert_eq!(i.shapes.len(), 6);
        // Depth 60 lies behind all, the text (40) before all.
        assert_eq!(i.shapes[0].stroke.as_ref().unwrap().color, Color::rgb8(255, 0, 0));
        let ShapeKind::Text { spans, .. } = &i.shapes[5].kind else {
            panic!()
        };
        assert_eq!(spans[0].text, "Café a");
        let boxed = &i.shapes[1];
        assert_eq!(boxed.fill, Fill::Solid(Color::rgb8(0xab, 0xcd, 0xef)));
        let b = boxed.bounds();
        assert!((b.width() - 25.4).abs() < 1.0 && (b.height() - 12.7).abs() < 1.0, "{b:?}");
        // The arc runs over the top.
        let arc = i.shapes[3].bounds();
        assert!((arc.height() - 6.35).abs() < 0.6, "{arc:?}");
        assert!(!i.shapes[4].stroke.as_ref().unwrap().dash.is_empty());
    }

    #[test]
    fn broken_files_never_stop_the_program() {
        for cut in 0..FILE.len() {
            if FILE.is_char_boundary(cut) {
                let _ = parse(&FILE.as_bytes()[..cut], &mut IdSource::default());
            }
        }
        let mut seed = 9u32;
        for _ in 0..3000 {
            let mut f = FILE.as_bytes().to_vec();
            for _ in 0..5 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = 9 + seed as usize / 7 % (f.len() - 9);
                f[at] = b"0123456789 -.\n#a"[(seed >> 24) as usize % 16];
            }
            let _ = parse(&f, &mut IdSource::default());
        }
    }
}
