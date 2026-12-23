//! Writes a font from outlines: a TrueType file (`.ttf`), after the
//! OpenType specification's tables, and an SVG font (`.svg`), after the
//! Fonts chapter of SVG 1.1.

use std::fmt::Write as _;
use tracedraw_core::geometry::{BezPath, PathEl, PathSeg, Point, Shape as _};

/// A character's drawing, in font units (y up, the baseline at 0).
#[derive(Debug, Clone)]
pub struct Glyph {
    pub ch: char,
    /// How far the next character stands.
    pub advance: f64,
    /// Outlines whose insides follow the nonzero rule.
    pub path: BezPath,
}

/// A font to write.
#[derive(Debug, Clone)]
pub struct FontSpec {
    pub family: String,
    pub units: u16,
    /// Above and below the baseline (`descent` positive).
    pub ascent: f64,
    pub descent: f64,
    pub cap_height: f64,
    pub space: f64,
    pub glyphs: Vec<Glyph>,
}

const LIMIT: f64 = 16_000.0;

fn whole(v: f64) -> i16 {
    if v.is_finite() {
        v.round().clamp(-LIMIT, LIMIT) as i16
    } else {
        0
    }
}

/// The closed outlines of `path` with holes against the rest: an outline
/// inside an even number of others goes clockwise, the others the other
/// way, as TrueType fills need. The result looks as an even-odd fill of
/// outlines that do not cross.
pub fn wind(path: &BezPath) -> BezPath {
    let mut parts: Vec<BezPath> = Vec::new();
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) || parts.is_empty() {
            parts.push(BezPath::new());
        }
        if let Some(p) = parts.last_mut() {
            if p.elements().is_empty() && !matches!(el, PathEl::MoveTo(_)) {
                continue;
            }
            p.push(*el);
        }
    }
    for p in &mut parts {
        if !matches!(p.elements().last(), Some(PathEl::ClosePath)) {
            p.close_path();
        }
    }
    parts.retain(|p| p.is_finite() && p.area().abs() > 1e-9);
    let mut out = BezPath::new();
    for (i, p) in parts.iter().enumerate() {
        let Some(PathEl::MoveTo(at)) = p.elements().first().copied() else {
            continue;
        };
        let depth = parts
            .iter()
            .enumerate()
            .filter(|(j, q)| {
                *j != i && q.area().abs() > p.area().abs() && q.bounding_box().contains(at) && q.contains(at)
            })
            .count();
        // Clockwise with y up: a negative area.
        let turned = (p.area() > 0.0) == (depth % 2 == 0);
        out.extend(if turned { p.reverse_subpaths() } else { p.clone() });
    }
    out
}

#[derive(Default)]
struct Out(Vec<u8>);
impl Out {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend(v.to_be_bytes());
    }
    fn i16(&mut self, v: i16) {
        self.0.extend(v.to_be_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_be_bytes());
    }
    fn all(&mut self, v: &[u16]) {
        v.iter().for_each(|v| self.u16(*v));
    }
    fn pad(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
}

/// A glyph's points: contours of whole positions, each on the curve or a
/// quadratic handle.
type Contours = Vec<Vec<(i16, i16, bool)>>;

fn contours(path: &BezPath) -> Contours {
    let mut out: Contours = Vec::new();
    let mut now: Vec<(i16, i16, bool)> = Vec::new();
    fn end(now: &mut Vec<(i16, i16, bool)>, out: &mut Contours) {
        // The way back to the start is drawn by itself.
        while now.len() > 1 && now.first() == now.last() {
            now.pop();
        }
        if now.len() > 2 {
            out.push(std::mem::take(now));
        }
        now.clear();
    }
    let put = |now: &mut Vec<(i16, i16, bool)>, p: Point, on: bool| {
        let q = (whole(p.x), whole(p.y), on);
        if now.last() != Some(&q) {
            now.push(q);
        }
    };
    let mut last = None;
    for s in path.segments() {
        let start = kurbo::ParamCurve::start(&s);
        if last != Some(start) {
            end(&mut now, &mut out);
            put(&mut now, start, true);
        }
        last = Some(kurbo::ParamCurve::end(&s));
        match s {
            PathSeg::Line(l) => put(&mut now, l.p1, true),
            PathSeg::Quad(q) => {
                put(&mut now, q.p1, false);
                put(&mut now, q.p2, true);
            }
            PathSeg::Cubic(c) => {
                for (_, _, q) in c.to_quads(0.5) {
                    put(&mut now, q.p1, false);
                    put(&mut now, q.p2, true);
                }
            }
        }
    }
    end(&mut now, &mut out);
    // A file counts points in 16 bits.
    let mut points = 0;
    out.retain(|c| {
        points += c.len();
        points < 60_000
    });
    out
}

/// x min, y min, x max, y max.
fn bounds(c: &Contours) -> [i16; 4] {
    let mut b: Option<[i16; 4]> = None;
    for (x, y, _) in c.iter().flatten() {
        let n = b.get_or_insert([*x, *y, *x, *y]);
        *n = [n[0].min(*x), n[1].min(*y), n[2].max(*x), n[3].max(*y)];
    }
    b.unwrap_or_default()
}

fn glyf(c: &Contours) -> Vec<u8> {
    let mut o = Out::default();
    if c.is_empty() {
        return o.0;
    }
    o.i16(c.len() as i16);
    bounds(c).iter().for_each(|v| o.i16(*v));
    let mut n = 0u16;
    for k in c {
        n += k.len() as u16;
        o.u16(n - 1);
    }
    o.u16(0);
    c.iter().flatten().for_each(|p| o.u8(u8::from(p.2)));
    for x in [true, false] {
        let mut from = 0i16;
        for p in c.iter().flatten() {
            let v = if x { p.0 } else { p.1 };
            o.i16(v.wrapping_sub(from));
            from = v;
        }
    }
    o.pad();
    o.0
}

fn sum(b: &[u8]) -> u32 {
    b.chunks(4).fold(0u32, |s, c| {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        s.wrapping_add(u32::from_be_bytes(w))
    })
}

/// Runs of characters that follow each other, with the first's glyph.
fn char_runs(map: &[(u32, u16)]) -> Vec<(u32, u32, u16)> {
    let mut runs: Vec<(u32, u32, u16)> = Vec::new();
    for &(c, g) in map {
        match runs.last_mut() {
            Some((from, to, first)) if *to + 1 == c && u32::from(*first) + (c - *from) == u32::from(g) => {
                *to = c;
            }
            _ => runs.push((c, c, g)),
        }
    }
    runs
}

fn cmap(map: &[(u32, u16)]) -> Vec<u8> {
    let near: Vec<(u32, u16)> = map.iter().copied().filter(|m| m.0 < 0xFFFF).collect();
    let mut segs = char_runs(&near);
    segs.push((0xFFFF, 0xFFFF, 0));
    let n = segs.len() as u16;
    let mut four = Out::default();
    let power = 15 - n.leading_zeros() as u16;
    four.all(&[4, 16 + 8 * n, 0, n * 2, 2 << power, power, n * 2 - (2 << power)]);
    segs.iter().for_each(|s| four.u16(s.1 as u16));
    four.u16(0);
    segs.iter().for_each(|s| four.u16(s.0 as u16));
    segs.iter().for_each(|s| four.u16(if s.0 == 0xFFFF { 1 } else { s.2.wrapping_sub(s.0 as u16) }));
    segs.iter().for_each(|_| four.u16(0));
    let far = char_runs(map);
    let mut o = Out::default();
    o.all(&[0, 3]);
    let after = 4 + 3 * 8;
    for (platform, encoding, at) in
        [(0u16, 3u16, after), (3, 1, after), (3, 10, after + four.0.len() as u32)]
    {
        o.all(&[platform, encoding]);
        o.u32(at);
    }
    o.0.extend(&four.0);
    o.all(&[12, 0]);
    o.u32(16 + 12 * far.len() as u32);
    o.u32(0);
    o.u32(far.len() as u32);
    for (a, b, g) in far {
        o.u32(a);
        o.u32(b);
        o.u32(u32::from(g));
    }
    o.0
}

fn names(family: &str) -> Vec<u8> {
    // PostScript names take plain letters alone.
    let mut plain: String = family.chars().filter(char::is_ascii_alphanumeric).take(50).collect();
    if plain.is_empty() {
        plain = "Font".into();
    }
    let list = [
        (1u16, family.to_string()),
        (2, "Regular".into()),
        (3, format!("CD Draw: {plain}")),
        (4, family.to_string()),
        (5, "Version 1.000".into()),
        (6, format!("{plain}-Regular")),
    ];
    let mut o = Out::default();
    o.all(&[0, list.len() as u16, 6 + 12 * list.len() as u16]);
    let mut text = Vec::new();
    for (id, s) in &list {
        let b: Vec<u8> = s.encode_utf16().flat_map(u16::to_be_bytes).collect();
        o.all(&[3, 1, 0x409, *id, b.len() as u16, text.len() as u16]);
        text.extend(b);
    }
    o.0.extend(text);
    o.0
}

/// The font as a TrueType file. `None` without any character.
pub fn to_ttf(spec: &FontSpec) -> Option<Vec<u8>> {
    let mut chars: Vec<&Glyph> = spec.glyphs.iter().filter(|g| g.ch != ' ').collect();
    chars.sort_by_key(|g| g.ch);
    chars.dedup_by_key(|g| g.ch);
    chars.truncate(60_000);
    if chars.is_empty() {
        return None;
    }
    let (cap, unit) = (whole(spec.cap_height), whole(f64::from(spec.units)));
    // The box shown for a character the font lacks.
    let (l, r, t) = (unit / 20, unit / 2, cap.max(unit / 10));
    let e = unit / 25;
    let missing: Contours = vec![
        vec![(l, 0, true), (l, t, true), (r, t, true), (r, 0, true)],
        vec![(l + e, e, true), (r - e, e, true), (r - e, t - e, true), (l + e, t - e, true)],
    ];
    let mut all: Vec<(Contours, u16)> = vec![
        (missing, whole(f64::from(r + l)).max(0) as u16),
        (Vec::new(), whole(spec.space).max(0) as u16),
    ];
    let mut map: Vec<(u32, u16)> = vec![(32, 1)];
    for g in &chars {
        map.push((g.ch as u32, all.len() as u16));
        all.push((contours(&g.path), whole(g.advance).max(0) as u16));
    }
    // A no-break space where the drawing has none.
    if !map.iter().any(|m| m.0 == 0xA0) {
        map.push((0xA0, 1));
    }
    map.sort_unstable();
    let count = all.len() as u16;
    let mut glyphs = Vec::new();
    let mut loca = Out::default();
    let mut hmtx = Out::default();
    let mut font_box = [i16::MAX, i16::MAX, i16::MIN, i16::MIN];
    let (mut min_right, mut most_points, mut most_contours) = (i16::MAX, 0usize, 0usize);
    for (c, advance) in &all {
        loca.u32(glyphs.len() as u32);
        glyphs.extend(glyf(c));
        let b = bounds(c);
        hmtx.u16(*advance);
        hmtx.i16(b[0]);
        if !c.is_empty() {
            font_box = [
                font_box[0].min(b[0]),
                font_box[1].min(b[1]),
                font_box[2].max(b[2]),
                font_box[3].max(b[3]),
            ];
            min_right = min_right.min((*advance as i16).saturating_sub(b[2]));
            most_points = most_points.max(c.iter().map(Vec::len).sum());
            most_contours = most_contours.max(c.len());
        }
    }
    loca.u32(glyphs.len() as u32);
    let widest = all.iter().map(|a| a.1).max().unwrap_or(0);
    let average = (all.iter().map(|a| u32::from(a.1)).sum::<u32>() / u32::from(count)) as i16;
    // Lines keep clear of every character.
    let ascent = whole(spec.ascent).max(font_box[3]);
    let descent = whole(-spec.descent.abs()).min(font_box[1]).min(0);

    let mut head = Out::default();
    head.u32(0x0001_0000);
    head.u32(0x0001_0000);
    head.u32(0);
    head.u32(0x5F0F_3CF5);
    head.all(&[0b11, spec.units]);
    // Dates: the format's own start, so equal drawings give equal files.
    head.0.extend([0u8; 16]);
    font_box.iter().for_each(|v| head.i16(*v));
    head.all(&[0, 8, 2, 1, 0]);

    let mut hhea = Out::default();
    hhea.u32(0x0001_0000);
    hhea.i16(ascent);
    hhea.i16(descent);
    hhea.i16(0);
    hhea.u16(widest);
    hhea.i16(font_box[0]);
    hhea.i16(min_right);
    hhea.i16(font_box[2]);
    hhea.all(&[1, 0, 0, 0, 0, 0, 0, 0, count]);

    let mut maxp = Out::default();
    maxp.u32(0x0001_0000);
    maxp.all(&[count, most_points as u16, most_contours as u16, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]);

    let mut os2 = Out::default();
    os2.u16(4);
    os2.i16(average);
    os2.all(&[400, 5, 0]);
    let part = |v: f64| whole(f64::from(spec.units) * v);
    for v in [0.65, 0.6, 0.0, 0.075, 0.65, 0.6, 0.0, 0.35, 0.05, 0.3] {
        os2.i16(part(v));
    }
    os2.i16(0);
    os2.0.extend([0u8; 10]);
    // Basic Latin and Latin-1.
    os2.u32(3);
    (0..3).for_each(|_| os2.u32(0));
    os2.0.extend(b"NONE");
    let last = map.last().map_or(32, |m| m.0.min(0xFFFF)) as u16;
    os2.all(&[0x40, 32, last]);
    os2.i16(ascent);
    os2.i16(descent);
    os2.i16(0);
    os2.u16(ascent.max(0) as u16);
    os2.u16(descent.unsigned_abs());
    os2.u32(1);
    os2.u32(0);
    let small = chars.iter().find(|g| g.ch == 'x').map_or(cap / 3 * 2, |g| bounds(&contours(&g.path))[3]);
    os2.i16(small);
    os2.i16(cap);
    os2.all(&[0, 32, 1]);

    let mut post = Out::default();
    post.u32(0x0003_0000);
    post.u32(0);
    post.i16(part(-0.1));
    post.i16(part(0.05));
    (0..5).for_each(|_| post.u32(0));

    let mut tables: Vec<(&[u8; 4], Vec<u8>)> = vec![
        (b"OS/2", os2.0),
        (b"cmap", cmap(&map)),
        (b"glyf", glyphs),
        (b"head", head.0),
        (b"hhea", hhea.0),
        (b"hmtx", hmtx.0),
        (b"loca", loca.0),
        (b"maxp", maxp.0),
        (b"name", names(&spec.family)),
        (b"post", post.0),
    ];
    let n = tables.len() as u16;
    let mut o = Out::default();
    o.u32(0x0001_0000);
    o.all(&[n, 128, 3, n * 16 - 128]);
    let mut at = 12 + 16 * tables.len();
    let mut head_at = 0;
    for (tag, data) in &tables {
        if *tag == b"head" {
            head_at = at;
        }
        o.0.extend(*tag);
        o.u32(sum(data));
        o.u32(at as u32);
        o.u32(data.len() as u32);
        at += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &mut tables {
        o.0.append(data);
        o.pad();
    }
    let adjust = 0xB1B0_AFBAu32.wrapping_sub(sum(&o.0));
    o.0[head_at + 8..head_at + 12].copy_from_slice(&adjust.to_be_bytes());
    Some(o.0)
}

fn escaped(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if c.is_control() => {}
            c if (c as u32) < 127 => out.push(c),
            c => {
                let _ = write!(out, "&#x{:X};", c as u32);
            }
        }
    }
    out
}

/// The font as an SVG 1.1 font.
pub fn to_svg_font(spec: &FontSpec) -> String {
    let mut glyphs: Vec<&Glyph> = spec.glyphs.iter().filter(|g| g.ch != ' ').collect();
    glyphs.sort_by_key(|g| g.ch);
    glyphs.dedup_by_key(|g| g.ch);
    let name = escaped(&spec.family);
    let id: String = spec.family.chars().filter(char::is_ascii_alphanumeric).collect();
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(o, "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\">\n<defs>");
    let _ = writeln!(o, "<font id=\"f{id}\" horiz-adv-x=\"{}\">", whole(spec.space));
    let _ = writeln!(
        o,
        "<font-face font-family=\"{name}\" units-per-em=\"{}\" ascent=\"{}\" descent=\"{}\" cap-height=\"{}\"/>",
        spec.units,
        whole(spec.ascent),
        whole(-spec.descent.abs()),
        whole(spec.cap_height)
    );
    let _ = writeln!(o, "<missing-glyph horiz-adv-x=\"{}\"/>", whole(spec.space));
    let _ = writeln!(o, "<glyph unicode=\" \" horiz-adv-x=\"{}\"/>", whole(spec.space));
    for g in glyphs {
        let _ = writeln!(
            o,
            "<glyph unicode=\"{}\" horiz-adv-x=\"{}\" d=\"{}\"/>",
            escaped(&g.ch.to_string()),
            whole(g.advance),
            crate::flat::data(&g.path)
        );
    }
    o.push_str("</font>\n</defs>\n</svg>\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::{Circle, Rect};

    fn spec() -> FontSpec {
        let mut ring = Circle::new((300.0, 350.0), 350.0).to_path(0.1);
        ring.extend(Circle::new((300.0, 350.0), 200.0).to_path(0.1));
        let glyph = |ch, advance, path| Glyph { ch, advance, path: wind(&path) };
        let bar = Rect::new(50.0, 0.0, 150.0, 700.0).to_path(0.1);
        FontSpec {
            family: "Minha Fonte & Cia".into(),
            units: 1000,
            ascent: 800.0,
            descent: 200.0,
            cap_height: 700.0,
            space: 300.0,
            glyphs: vec![
                glyph('O', 700.0, ring),
                glyph('I', 200.0, bar.clone()),
                glyph('\u{e9}', 210.0, bar.clone()),
                glyph('\u{1F600}', 220.0, bar),
            ],
        }
    }

    #[test]
    fn a_font_reader_reads_the_font_back() {
        let bytes = to_ttf(&spec()).unwrap();
        if let Ok(dir) = std::env::var("FLAT_OUT") {
            std::fs::write(format!("{dir}/t.ttf"), &bytes).unwrap();
            std::fs::write(format!("{dir}/tfont.svg"), to_svg_font(&spec())).unwrap();
        }
        // Whole file and every table add up.
        assert_eq!(sum(&bytes), 0xB1B0_AFBA);
        let f = ttf_parser::Face::parse(&bytes, 0).unwrap();
        assert_eq!(f.units_per_em(), 1000);
        assert_eq!(f.number_of_glyphs(), 6);
        assert_eq!((f.ascender(), f.capital_height()), (800, Some(700)));
        for (c, w) in [('O', 700), ('I', 200), ('\u{e9}', 210), ('\u{1F600}', 220), (' ', 300)] {
            let g = f.glyph_index(c).unwrap_or_else(|| panic!("{c}"));
            assert_eq!(f.glyph_hor_advance(g), Some(w), "{c}");
        }
        assert!(f.glyph_index('Z').is_none());
        let b = f.glyph_bounding_box(f.glyph_index('O').unwrap()).unwrap();
        assert_eq!((b.x_min, b.y_min, b.x_max, b.y_max), (-50, 0, 650, 700));
        assert!(to_ttf(&FontSpec { glyphs: vec![], ..spec() }).is_none());
    }

    #[test]
    fn holes_go_the_other_way() {
        let g = &spec().glyphs[0];
        let ring = std::f64::consts::PI * (350.0f64.powi(2) - 200.0f64.powi(2));
        assert!((g.path.area() + ring).abs() < 50.0, "{}", g.path.area());
        // Whichever way they were drawn.
        let again = wind(&g.path.reverse_subpaths());
        assert!((again.area() + ring).abs() < 50.0);
    }

    #[test]
    fn the_svg_font_names_and_escapes() {
        let s = to_svg_font(&spec());
        assert!(s.contains("font-family=\"Minha Fonte &amp; Cia\""));
        assert!(s.contains("unicode=\"&#xE9;\" horiz-adv-x=\"210\""));
        assert!(roxmltree::Document::parse(&s).is_ok());
    }
}
