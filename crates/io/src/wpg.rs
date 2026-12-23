//! WordPerfect Graphics import (`.wpg`, versions 1 and 2): lines,
//! curves, polygons, boxes, ellipses, texts, bitmaps and the pictures
//! kept inside in other formats, with their colours, dashes and blends.

pub use crate::plt::Imported;

use tracedraw_core::document::{ParagraphStyle, Shape, ShapeKind, TextAlign, TextSpan};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Size};
use tracedraw_core::id::IdSource;
use tracedraw_core::style::{Fountain, FountainKind, LineCap, Stroke};
use tracedraw_core::{Color, Fill};

/// Objects at most.
const MOST: usize = 500_000;
/// Pixels of one bitmap at most.
const LARGEST: usize = 64 << 20;

/// The colours a file starts with, by its version.
const PALETTE_1: &str = "\
    00000000007f007f00007f7f7f00007f007f7f3f007f7f7fc0c0c00000ff00ff0000ffffff0000ff00ffffff00ffffff\
    0000001414142020202c2c2c383838454545515151616161717171828282929292a2a2a2b6b6b6cbcbcbe3e3e3ffffff\
    0000ff4100ff7d00ffbe00ffff00ffff00beff007dff0041ff0000ff4100ff7d00ffbe00ffff00beff007dff0041ff00\
    00ff0000ff4100ff7d00ffbe00ffff00beff007dff0041ff7d7dff9e7dffbe7dffdf7dffff7dffff7ddfff7dbeff7d9e\
    ff7d7dff9e7dffbe7dffdf7dffff7ddfff7dbeff7d9eff7d7dff7d7dff9e7dffbe7dffdf7dffff7ddfff7dbeff7d9eff\
    b6b6ffc7b6ffdbb6ffebb6ffffb6ffffb6ebffb6dbffb6c7ffb6b6ffc7b6ffdbb6ffebb6ffffb6ebffb6dbffb6c7ffb6\
    b6dfb6b6ffc7b6ffdbb6ffebb6ffffb6ebffb6dbffb6c7ff0000711c007138007155007171007171005571003871001c\
    710000711c007138007155007171005571003871001c710000710000711c007138007155007171005571003871001c71\
    383871453871553871613871713871713861713855713845713838714538715538716138717138617138557138457138\
    387138387145387155387161387171386171385571384571515171595171615171695171715171715169715161715159\
    715151715951716151716951717151697151617151597151517151517159517161517169517171516971516171515971\
    000041100041200041300041410041410030410020410010410000411000412000413000414100304100204100104100\
    004100004110004120004130004141003041002041001041202041282041302041382041412041412038412030412028\
    412020412820413020413820414120384120304120284120204120204128204130204138204141203841203041202841\
    3c3c41303c41343c413c3c41413c41413c3c413c34413c30413c3c41303c41343c413c3c41413c3c413c34413c30413c\
    2c412c2c41302c41342c413c2c41412c3c412c34412c3041000000000000000000000000000000000000000000000000\
";
const PALETTE_2: &str = "\
    000000ffffff7f7f7fbfbfbf00007f007f00007f7f7f00007f007f7f7f000000ff00ff0000ffffff0000ff00ffffff00\
    000000111111222222333333444444555555666666777777888888999999aaaaaabbbbbbccccccddddddeeeeeeffffff\
    7b0000910000a70000bd0000d30000e90000ff0000ff1616ff2c2cff4242ff5858ff6e6eff8484ff9a9affb0b0ffc6c6\
    7b3d00914800a75300bd5e00d36900e97400ff7f00ff8a16ff952cffa042ffab58ffb66effc184ffcc9affd7b0ffe2c6\
    7b7b00919100a7a700bdbd00d3d300e9e900ffff00ffff16ffff2cffff42ffff58ffff6effff84ffff9affffb0ffffc6\
    3d7b0048910053a7005ebd0069d30074e9007fff008aff1695ff2ca0ff42abff58b6ff6ec1ff84ccff9ad7ffb0e2ffc6\
    007b0000910000a70000bd0000d30000e90000ff0016ff162cff2c42ff4258ff586eff6e84ff849aff9ab0ffb0c6ffc6\
    007b3d00914800a75300bd5e00d36900e97400ff7f16ff8a2cff9542ffa058ffab6effb684ffc19affccb0ffd7c6ffe2\
    007b7b00919100a7a700bdbd00d3d300e9e900ffff16ffff2cffff42ffff58ffff6effff84ffff9affffb0ffffc6ffff\
    00567b0064910072a70080b0008ed3009ce400aaff16b1ff2cb8ff42bfff58c6ff6ecdff84d4ff9adbffb0e2ffc6e9ff\
    002b7b0032910039a70040bd0047d3004ee40055ff1663ff2c71ff427fff588dff6e9bff84a9ff9ab7ffb0c5ffc6d3ff\
    00007b0000910000a70000bd0000d30000e40000ff1616ff2c2cff4242ff5858ff6e6eff8484ff9a9affb0b0ffc6c6ff\
    3d007b4800915300a75e00bd6900d37400e47f00ff8a16ff952cffa042ffab58ffb66effc184ffcc9affd7b0ffe2c6ff\
    7b007b910091a700a7bd00bdd300d3e400e4ff00ffff16ffff2cffff42ffff58ffff6effff84ffff9affffb0ffffc6ff\
    7b003d910048a70053bd005ed30069e40074ff007fff168aff2c95ff42a0ff58abff6eb6ff84c1ff9accffb0d7ffc6e2\
    33291147381761451c734f24875c299c632bb0692bc7d430cc8747d48f57db9c69e3a878e8b38cf0c49cf7cfb0ffe0c7\
";

/// Dashes of version 1's line styles, in 850ths of an inch.
const DASHES_1: [&[u16]; 16] = [
    &[], &[], &[20, 5], &[4, 4], &[12, 5, 4, 5], &[12, 12], &[9, 4, 2, 4, 2, 4], &[7, 7],
    &[12, 4, 5, 4], &[22, 4], &[2, 2], &[2, 4], &[6, 6], &[13, 4, 5, 4], &[16, 4, 2, 4],
    &[13, 3, 3, 3],
];

/// Dashes of version 2's first pen styles, in 218ths of 3.6 widths.
const DASHES_2: [&[u16]; 16] = [
    &[], &[218, 73], &[145, 73], &[73, 73], &[36, 36], &[18, 18], &[18, 55],
    &[18, 55, 18, 55, 18, 127], &[164, 55, 18, 55], &[145, 36, 18, 36, 18, 36],
    &[91, 55, 91, 55, 18, 55], &[91, 36, 91, 36, 18, 36, 18, 36], &[182, 73, 73, 73],
    &[182, 36, 55, 36, 55, 36], &[255, 73, 266, 73, 73, 73],
    &[273, 36, 273, 36, 55, 36, 55, 36],
];

type Rgba = [u8; 4];

fn palette(hex: &str) -> Vec<Rgba> {
    hex.as_bytes()
        .chunks_exact(6)
        .map(|c| {
            let v = std::str::from_utf8(c).ok().and_then(|c| u32::from_str_radix(c, 16).ok()).unwrap_or(0);
            [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
        })
        .collect()
}

/// True when the bytes begin as a WordPerfect picture does.
pub fn is_wpg(b: &[u8]) -> bool {
    b.len() >= 26 && b.starts_with(&[0xff, b'W', b'P', b'C']) && b[9] == 0x16
}

/// Little-endian numbers from a slice; past its end they are 0.
#[derive(Clone, Copy)]
struct In<'a> {
    b: &'a [u8],
    at: usize,
    /// Version 2 with 32-bit places.
    long: bool,
}

impl<'a> In<'a> {
    fn new(b: &'a [u8]) -> Self {
        In { b, at: 0, long: false }
    }
    fn end(&self) -> bool {
        self.at >= self.b.len()
    }
    fn skip(&mut self, n: usize) {
        self.at = self.at.saturating_add(n);
    }
    fn u8(&mut self) -> u8 {
        let v = self.b.get(self.at).copied().unwrap_or(0);
        self.skip(1);
        v
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }
    fn i16(&mut self) -> f64 {
        f64::from(self.u16() as i16)
    }
    fn u32(&mut self) -> u32 {
        u32::from(self.u16()) | u32::from(self.u16()) << 16
    }
    fn i32(&mut self) -> f64 {
        f64::from(self.u32() as i32)
    }
    /// A place, as wide as the file keeps them.
    fn v(&mut self) -> f64 {
        if self.long { self.i32() } else { self.i16() }
    }
    fn size(&mut self) -> usize {
        let v = self.u8();
        if v < 0xff {
            return usize::from(v);
        }
        let v = self.u16();
        if v >> 15 == 0 {
            return usize::from(v);
        }
        usize::from(v & 0x7fff) << 16 | usize::from(self.u16())
    }
    fn rest(&self) -> &'a [u8] {
        self.b.get(self.at..).unwrap_or(&[])
    }
    /// The bytes of a record of `n`, the reader past them.
    fn part(&mut self, n: usize) -> In<'a> {
        let from = self.at.min(self.b.len());
        let to = from.saturating_add(n).min(self.b.len());
        self.at = to;
        In { b: &self.b[from..to], at: 0, long: self.long }
    }
    /// Red, green, blue and how clear, of one or two bytes each.
    fn color(&mut self, wide: bool) -> Rgba {
        let mut c: Rgba = std::array::from_fn(|_| {
            if wide { (self.u16() >> 8) as u8 } else { self.u8() }
        });
        c[3] = 255 - c[3];
        c
    }
}

struct Draw<'a> {
    ids: &'a mut IdSource,
    out: Vec<Shape>,
    colors: Vec<Rgba>,
    pen: Rgba,
    /// mm; `None` for no line.
    width: Option<f64>,
    dash: Vec<f64>,
    brush: Option<Rgba>,
    blend: Option<Fountain>,
    lost: usize,
}

fn rgb(c: Rgba) -> Color {
    Color::rgb8(c[0], c[1], c[2])
}

impl Draw<'_> {
    fn stroke(&self) -> Option<Stroke> {
        Some(Stroke {
            width: match self.width? {
                w if w > 0.0 => w,
                _ => Stroke::HAIRLINE,
            },
            color: rgb(self.pen),
            dash: self.dash.clone(),
            cap: LineCap::Butt,
            ..Default::default()
        })
    }

    fn push(&mut self, kind: ShapeKind, filled: bool, framed: bool) {
        if self.out.len() >= MOST {
            return;
        }
        // An outline less clear than the fill is an object of its own.
        let both = filled && framed && self.blend.is_none() && self.width.is_some();
        if both && self.brush.is_some_and(|c| c[3] != self.pen[3]) {
            self.push(kind.clone(), true, false);
            return self.push(kind, false, true);
        }
        let mut s = Shape::new(self.ids.shape(), kind);
        s.stroke = if framed { self.stroke() } else { None };
        s.fill = match (&self.blend, self.brush) {
            _ if !filled => Fill::None,
            (Some(f), _) => Fill::Fountain(f.clone()),
            (_, Some(c)) => Fill::Solid(rgb(c)),
            _ => Fill::None,
        };
        let c = if s.fill != Fill::None && self.blend.is_none() { self.brush } else { None };
        s.opacity = f64::from(c.unwrap_or(if s.stroke.is_some() { self.pen } else { [255; 4] })[3]) / 255.0;
        if s.fill == Fill::None && s.stroke.is_none() || !s.bounds().is_finite() {
            return;
        }
        self.out.push(s);
    }

    fn curve(&mut self, path: BezPath, filled: bool, closed: bool, framed: bool) {
        if path.elements().len() > 1 && path.is_finite() {
            self.push(ShapeKind::Path { path, closed }, filled, framed);
        }
    }

    fn picture(&mut self, w: usize, h: usize, rgba: &[u8], r: Rect) {
        let png = crate::svg::encode_png(w as u32, h as u32, rgba);
        if png.is_empty() || !(r.width() > 0.0 && r.height() > 0.0) || !r.is_finite() {
            return;
        }
        let mut s = Shape::new(
            self.ids.shape(),
            ShapeKind::Bitmap { rect: r, width_px: w as u32, height_px: h as u32, png: png.into(), fx: None },
        );
        (s.fill, s.stroke) = (Fill::None, None);
        self.out.push(s);
    }

    /// A picture kept in a format of its own.
    fn inside(&mut self, b: &[u8], r: Rect) {
        let start = |m: &[u8]| b.starts_with(m);
        let drawn = if crate::emf::is_emf(b) || crate::emf::is_wmf(b) {
            crate::emf::parse(b, self.ids).ok().map(|i| (i.shapes, i.size))
        } else if start(b"%!PS") || start(&[0xc5, 0xd0, 0xd3, 0xc6]) {
            crate::eps_import::parse(b, self.ids).ok().map(|i| (i.shapes, i.size))
        } else {
            None
        };
        if let Some((children, size)) = drawn.filter(|i| !i.0.is_empty()) {
            let k = Affine::translate(r.origin().to_vec2())
                * Affine::scale_non_uniform(r.width() / size.width, r.height() / size.height);
            let mut g = Shape::new(self.ids.shape(), ShapeKind::Group { children });
            g.transform_by(k);
            self.out.push(g);
            return;
        }
        match image::load_from_memory(b) {
            Ok(i) if i.width() as usize * (i.height() as usize) < LARGEST => {
                let i = i.to_rgba8();
                self.picture(i.width() as usize, i.height() as usize, i.as_raw(), r);
            }
            _ => self.lost += 1,
        }
    }

    fn text(&mut self, text: String, size_pt: f64, color: Rgba, align: TextAlign, at: Point, turn: f64, frame: Option<Size>) {
        if text.trim().is_empty() || self.out.len() >= MOST {
            return;
        }
        let span = TextSpan::new(text, "Arial", size_pt.clamp(0.5, 5000.0));
        let mut s = Shape::new(
            self.ids.shape(),
            ShapeKind::Text {
                spans: vec![span],
                origin: Point::ZERO,
                frame,
                align,
                para: ParagraphStyle::default(),
                on_path: None,
            },
        );
        s.fill = Fill::Solid(rgb(color));
        s.stroke = None;
        s.transform = Affine::translate(at.to_vec2()) * Affine::rotate(turn);
        self.out.push(s);
    }
}

/// Indexed pixels of 1, 2, 4 or 8 bits as colours.
fn indexed(b: &[u8], w: usize, h: usize, depth: usize, colors: &[Rgba]) -> Vec<u8> {
    let line = (w * depth).div_ceil(8);
    let mask = (1usize << depth) - 1;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let bit = x * depth;
            let v = usize::from(b.get(y * line + bit / 8).copied().unwrap_or(0));
            let i = v >> (8 - depth - bit % 8) & mask;
            out.extend(colors.get(i).copied().unwrap_or([0, 0, 0, 255]));
        }
    }
    out
}

/// Version 1's packing: runs, plain stretches, rows again.
fn unpack_1(r: &mut In, line: usize, h: usize) -> Vec<u8> {
    let most = line * h;
    let mut out: Vec<u8> = Vec::new();
    while !r.end() && out.len() < most {
        let op = r.u8();
        let n = usize::from(op & 0x7f);
        match (op & 0x80 != 0, n) {
            (true, 0) => {
                let n = usize::from(r.u8());
                out.resize(out.len() + n, 255);
            }
            (true, n) => {
                let v = r.u8();
                out.resize(out.len() + n, v);
            }
            (false, 0) => {
                let n = usize::from(r.u8());
                if out.len() < line || line == 0 {
                    break;
                }
                for _ in 0..n {
                    let from = out.len() - line;
                    out.extend_from_within(from..);
                }
            }
            (false, n) => out.extend((0..n).map(|_| r.u8())),
        }
    }
    out.resize(most, 0);
    out
}

/// Version 2's packing, of pixels `r` sets the size of itself.
fn unpack_2(r: &mut In, w: usize, mut line: usize, h: usize, mut most: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut last = vec![0u8; 1];
    let mut xor: Option<usize> = None;
    while !r.end() && out.len() < most {
        let op = r.u8();
        match op {
            0x7d => {
                let n = usize::from(r.u8()).max(1);
                if n != last.len() {
                    last = vec![0; n];
                    line = n * w;
                    most = most.max(line * h).min(LARGEST * 4);
                }
            }
            0x7e => xor = Some(out.len() + line),
            0x7f | 0xff => {
                let n = (1 + usize::from(r.u8())) * last.len();
                out.resize(out.len() + n, if op == 0xff { 255 } else { 0 });
            }
            0xfd => {
                for _ in 0..=r.u8() {
                    out.extend(&last);
                }
            }
            0xfe => {
                let n = r.u8();
                if out.len() < line || line == 0 {
                    break;
                }
                for _ in 0..=n {
                    let from = out.len() - line;
                    out.extend_from_within(from..);
                }
            }
            0x80.. => {
                last.iter_mut().for_each(|v| *v = r.u8());
                for _ in 0..=(op & 0x7f) {
                    out.extend(&last);
                }
            }
            _ => out.extend((0..(usize::from(op) + 1) * last.len()).map(|_| r.u8())),
        }
        if let Some(end) = xor.filter(|e| out.len() >= *e) {
            xor = None;
            if end >= 2 * line {
                for i in end - line..end {
                    out[i] ^= out[i - line];
                }
            }
        }
    }
    out.resize(most.min(LARGEST * 4), 0);
    out
}

fn read_1(mut r: In, d: &mut Draw) -> Option<Size> {
    const K: f64 = 25.4 / 1200.0;
    let mut size = None;
    let (mut letters, mut align, mut ink) = (0.0, TextAlign::Left, [0, 0, 0, 255]);
    while !r.end() {
        let kind = r.u8();
        if kind == 0 {
            break;
        }
        let n = r.size();
        let mut p = r.part(n);
        let pt = |p: &mut In| {
            let (x, y) = (p.i16(), p.i16());
            Point::new(x * K, y * K)
        };
        let list = |p: &mut In, n: usize| -> Vec<Point> {
            (0..n.min(p.rest().len() / 4)).map(|_| pt(p)).collect()
        };
        match kind {
            0x01 => {
                let (style, c) = (p.u8(), p.u8());
                let c = d.colors[usize::from(c)];
                d.brush = (style != 0).then_some(c);
            }
            0x02 => {
                let (style, c, w) = (p.u8(), p.u8(), p.u16());
                d.pen = d.colors[usize::from(c)];
                let w = f64::from(w) * K;
                d.width = (style != 0).then_some(w);
                let dash = DASHES_1.get(usize::from(style)).copied().unwrap_or(&[]);
                let k = 0.1 / 85.0 * 25.4 / w.max(0.01);
                d.dash = dash.iter().map(|v| f64::from(*v) * k).collect();
            }
            0x05 | 0x06 | 0x08 => {
                let count = if kind == 0x05 { 2 } else { usize::from(p.u16()) };
                let pts = list(&mut p, count);
                let mut path = BezPath::new();
                for (i, q) in pts.iter().enumerate() {
                    if i == 0 { path.move_to(*q) } else { path.line_to(*q) }
                }
                let closed = kind == 0x08;
                if closed && !path.is_empty() {
                    path.close_path();
                }
                d.curve(path, closed, closed, true);
            }
            0x07 => {
                let (a, b) = (pt(&mut p), pt(&mut p));
                let rect = Rect::from_origin_size(a, (b.x, b.y)).abs();
                d.push(ShapeKind::Rect { rect, radius: 0.0, corners: None }, true, true);
            }
            0x09 => {
                let (c, r) = (pt(&mut p), pt(&mut p));
                let (turn, from, to) = (p.i16(), p.i16(), p.i16());
                let flags = p.u16();
                let whole = (to - from).rem_euclid(360.0) < 1e-9;
                let e = Affine::translate(c.to_vec2()) * Affine::rotate(turn.to_radians());
                let mut path = BezPath::new();
                if whole {
                    path.extend(kurbo::Shape::to_path(&kurbo::Ellipse::new(Point::ZERO, (r.x, r.y), 0.0), 0.01));
                } else {
                    let arc = kurbo::Arc::new(
                        Point::ZERO,
                        (r.x, r.y),
                        from.to_radians(),
                        (to - from).rem_euclid(360.0).to_radians(),
                        0.0,
                    );
                    path.extend(kurbo::Shape::to_path(&arc, 0.01));
                    // 1: joined to the centre, 2: its ends joined.
                    if flags & 1 != 0 {
                        path.line_to(Point::ZERO);
                    }
                    if flags & 3 != 0 {
                        path.close_path();
                    }
                }
                let closed = whole || flags & 3 != 0;
                d.curve(e * path, closed, closed, true);
            }
            0x0b | 0x14 => {
                let (a, b) = if kind == 0x14 {
                    p.skip(2);
                    (pt(&mut p), pt(&mut p))
                } else {
                    (Point::ZERO, Point::ZERO)
                };
                let (w, h, depth) = (usize::from(p.u16()), usize::from(p.u16()), usize::from(p.u16()));
                let (hres, vres) = (p.u16().max(1), p.u16().max(1));
                if !matches!(depth, 1 | 2 | 4 | 8) || w * h == 0 || w * h > LARGEST {
                    continue;
                }
                let rect = if kind == 0x14 {
                    Rect::from_points(a, b)
                } else {
                    Rect::new(0.0, 0.0, w as f64 * 25.4 / f64::from(hres), h as f64 * 25.4 / f64::from(vres))
                };
                let pixels = unpack_1(&mut p, (w * depth).div_ceil(8), h);
                // One bit: ink on paper; two and four bits: their own first colours.
                let colors = d.colors.clone();
                let two = [[0, 0, 0, 255], [255, 255, 255, 255]];
                let colors = if depth == 1 { &two[..] } else { &colors[..] };
                d.picture(w, h, &indexed(&pixels, w, h, depth, colors), rect);
                if size.is_none() {
                    size = Some(Size::new(rect.x1, rect.y1));
                }
            }
            0x0c => {
                let n = usize::from(p.u16());
                let at = pt(&mut p);
                let b = p.rest();
                let t = encoding_rs::WINDOWS_1252.decode_without_bom_handling(&b[..n.min(b.len())]).0.into_owned();
                let size = if letters > 0.0 { letters * 72.0 / 1200.0 } else { 12.0 };
                d.text(t, size, ink, align, at, 0.0, None);
            }
            0x0d => {
                p.skip(2);
                letters = f64::from(p.u16());
                p.skip(13);
                align = match p.u8() {
                    1 => TextAlign::Center,
                    2 => TextAlign::Right,
                    _ => TextAlign::Left,
                };
                p.skip(1);
                ink = d.colors[usize::from(p.u8())];
            }
            0x0e => {
                let (from, n) = (usize::from(p.u16()), usize::from(p.u16()));
                for i in from..(from + n).min(256) {
                    if p.end() {
                        break;
                    }
                    d.colors[i] = [p.u8(), p.u8(), p.u8(), 255];
                }
            }
            0x0f if size.is_none() => {
                p.skip(2);
                let (w, h) = (f64::from(p.u16()), f64::from(p.u16()));
                size = Some(Size::new(w * K, h * K));
            }
            0x0f => break,
            0x10 => break,
            0x13 => {
                p.skip(4);
                let n = usize::from(p.u16());
                let pts = list(&mut p, n);
                let mut path = BezPath::new();
                if let Some(a) = pts.first() {
                    path.move_to(*a);
                    for c in pts[1..].chunks_exact(3) {
                        path.curve_to(c[0], c[1], c[2]);
                    }
                    let closed = pts.last().is_some_and(|z| (*z - *a).hypot() < 3.0 * K);
                    if closed {
                        path.close_path();
                    }
                    d.curve(path, closed, closed, true);
                }
            }
            0x18 => {
                p.skip(4);
                let turn = p.i16();
                let n = usize::from(p.u16());
                let (a, b) = (pt(&mut p), pt(&mut p));
                p.skip(5);
                let b_ = p.rest();
                let t = letters_of(&b_[..n.min(b_.len())], 5);
                let r = Rect::from_points(a, b);
                let lines = t.split('\n').count().max(1) as f64;
                let pt = (r.height() / lines / 1.2 * 72.0 / 25.4).clamp(4.0, 144.0);
                d.text(t, pt, ink, TextAlign::Left, r.origin(), turn.to_radians(), Some(Size::new(r.width() * 1.05, r.height() * 1.2)));
            }
            0x11 | 0x1b => {
                let r = if kind == 0x11 {
                    let v: [f64; 4] = std::array::from_fn(|_| p.i16() * 25.4 / 72.0);
                    Rect::new(v[0], v[1], v[2], v[3]).abs()
                } else {
                    p.skip(6);
                    let r = Rect::from_points(pt(&mut p), pt(&mut p));
                    p.skip(48);
                    r
                };
                let b = p.rest();
                let from = b.windows(4).take(4096).position(|w| w == b"%!PS").unwrap_or(0);
                d.inside(&b[from..], r);
            }
            _ => {}
        }
    }
    size
}

/// The plain letters of a WordPerfect text of version 5 or 6.
fn letters_of(b: &[u8], version: u8) -> String {
    let mut out = String::new();
    let mut r = In::new(b);
    const FIXED: [usize; 16] = [4, 5, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6, 8, 8, 1];
    while !r.end() {
        let c = r.u8();
        match c {
            b'\n' | b'\r' | 0x0c if version < 6 => out.push('\n'),
            0x20..=0x7e => out.push(char::from(c)),
            0x80 if version >= 6 => out.push(' '),
            0xa0 if version < 6 => out.push(' '),
            0xcc if version >= 6 => out.push('\n'),
            0xa9 | 0xaa => out.push('-'),
            0xc0..=0xcf if version < 6 => {
                // Fixed groups end with the byte they began with.
                let from = r.at;
                match b[from..].iter().take(12).position(|v| *v == c) {
                    Some(n) => {
                        if c == 0xc0 && n >= 2 {
                            out.extend(letter(b[from], b[from + 1]));
                        }
                        r.at = from + n + 1;
                    }
                    None => break,
                }
            }
            0xd0..=0xef => {
                let sub = r.u8();
                let n = usize::from(r.u16());
                if version < 6 {
                    r.skip(n);
                } else {
                    // The size counts the whole group.
                    if c == 0xd0 && matches!(sub, 0x01 | 0x02 | 0x04..=0x13) {
                        out.push(if sub <= 0x03 { ' ' } else { '\n' });
                    }
                    r.skip(n.saturating_sub(4).max(1));
                }
            }
            0xf0..=0xff if version >= 6 => {
                let n = FIXED[usize::from(c - 0xf0)];
                if c == 0xf0 {
                    let (code, set) = (r.u8(), r.u8());
                    out.extend(letter(code, set));
                    r.skip(1);
                } else {
                    r.skip(n - 1);
                }
            }
            _ => {}
        }
    }
    out.trim_end_matches('\n').to_string()
}

/// A letter of WordPerfect's own sets: plain and the accented ones.
fn letter(code: u8, set: u8) -> Option<char> {
    const LATIN: &str = "ÁáÂâÄäÀàÅåÆæÇçÉéÊêËëÈèÍíÎîÏïÌìÑñÓóÔôÖöÒòÚúÛûÜüÙùŸÿÃãĐđØøÕõÝýÐðÞþ";
    match set {
        0 => Some(char::from(code)).filter(|c| !c.is_control()),
        // The accented letters start at 26.
        1 => LATIN.chars().nth(usize::from(code).checked_sub(26)?),
        4 => match code {
            0 => Some('•'),
            28 => Some('’'),
            29 => Some('‘'),
            31 => Some('”'),
            32 => Some('“'),
            33 => Some('–'),
            34 => Some('—'),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Clone, Copy, Default)]
struct Look {
    t: Affine,
    filled: bool,
    closed: bool,
    framed: bool,
    turn: f64,
}

/// What comes before the places of every object of version 2.
fn look(p: &mut In) -> Look {
    let f = p.u16();
    let on = |b: u16| f >> b & 1 == 1;
    if on(7) {
        p.skip(4);
    }
    if on(5) && p.u16() >> 15 != 0 {
        p.skip(2);
    }
    let fixed = |p: &mut In| p.i32() / 65536.0;
    let turn = if on(4) { fixed(p) } else { 0.0 };
    let mut m = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    if on(4) || on(3) {
        m[0] = fixed(p);
        m[3] = fixed(p);
    }
    if on(4) || on(2) {
        m[2] = fixed(p);
        m[1] = fixed(p);
    }
    if on(1) {
        let part = f64::from(p.u16()) / 65536.0;
        m[4] = p.i32() + part;
        let part = f64::from(p.u16()) / 65536.0;
        m[5] = p.i32() + part;
    }
    if on(0) {
        p.skip(8);
    }
    Look { t: Affine::new(m), filled: on(13), closed: on(14), framed: on(15), turn }
}

struct Group {
    kind: u8,
    left: usize,
    look: Look,
    path: BezPath,
}

fn read_2(mut r: In, d: &mut Draw) -> Option<Size> {
    let mut size: Option<Size> = None;
    // Units to mm.
    let mut page = Affine::scale(25.4 / 1200.0);
    let mut k = (25.4 / 1200.0, 25.4 / 1200.0);
    let mut groups: Vec<Group> = Vec::new();
    let mut held = Look::default();
    let mut pens: std::collections::HashMap<u16, Vec<f64>> = DASHES_2
        .iter()
        .enumerate()
        .map(|(i, v)| (i as u16, v.iter().map(|v| f64::from(*v) * 3.6 / 218.0 * 3.0).collect()))
        .collect();
    let mut place = Rect::ZERO;
    let mut flips = (false, false);
    let mut kinds = 0usize;
    let mut words: Option<(Point, Size, TextAlign, f64, bool)> = None;
    let mut blend = (0.0, 0xffffu16, 0xffffu16);
    d.width = Some(0.0);
    d.brush = Some([0, 0, 0, 255]);
    d.pen = [0, 0, 0, 255];
    while r.b.len() > r.at + 3 {
        r.skip(1);
        let kind = r.u8();
        if kind == 0 || kind > 0x3f {
            break;
        }
        let inner = r.size();
        let n = r.size();
        let mut p = r.part(n);
        if size.is_none() && kind != 0x01 {
            continue;
        }
        if let Some(g) = groups.last_mut() {
            g.left = g.left.saturating_sub(1);
        }
        let top = groups.last().map(|g| g.kind);
        // The page's own settings and a compound's are not the pen's.
        let sets = !matches!(top, Some(0x01 | 0x1a));
        let rect = |p: &mut In, t: Affine| {
            let a = Point::new(p.v(), p.v());
            let b = Point::new(p.v(), p.v());
            t.transform_rect_bbox(Rect::from_points(a, b))
        };
        match kind {
            0x01 if size.is_some() => break,
            0x01 => {
                let (xr, yr) = (p.u16(), p.u16());
                let (xr, yr) = if xr == 0 || yr == 0 { (1200, 1200) } else { (xr, yr) };
                let wide = p.u8();
                if wide > 1 {
                    return None;
                }
                p.long = wide == 1;
                r.long = p.long;
                for _ in 0..4 {
                    p.v();
                }
                let b = Rect::from_points((p.v(), p.v()), (p.v(), p.v()));
                k = (25.4 / f64::from(xr), 25.4 / f64::from(yr));
                page = Affine::scale_non_uniform(k.0, k.1) * Affine::translate((-b.x0, -b.y0));
                size = Some(Size::new(b.width() * k.0, b.height() * k.1));
            }
            0x02 => break,
            0x08 => {
                let (id, n) = (p.u16(), usize::from(p.u16()));
                let n = (n * 2).min(p.rest().len() / 2);
                pens.insert(id, (0..n).map(|_| p.v().abs() * 3.6 / 218.0 * 3.0).collect());
            }
            0x0c | 0x0d => {
                let (from, n) = (usize::from(p.u16()), usize::from(p.u16()));
                for i in from..from + n {
                    if p.end() || i >= 65536 {
                        break;
                    }
                    if d.colors.len() <= i {
                        d.colors.resize(i + 1, [0, 0, 0, 255]);
                    }
                    d.colors[i] = p.color(kind == 0x0d);
                }
            }
            0x0e => bitmap_2(&mut p, d, place, flips),
            0x0f => {
                if let Some((at, frame, align, turn, line)) = words.take() {
                    let t = letters_of(p.rest(), 6);
                    let ink = d.brush.unwrap_or(d.pen);
                    if line {
                        d.text(t, 12.0, ink, align, at, turn, None);
                    } else {
                        d.text(t, 12.0, ink, align, at, turn, Some(frame));
                    }
                }
            }
            0x12 => {
                let skip = usize::from(p.u16());
                p.skip(skip);
                if kinds > 0 {
                    kinds -= 1;
                    let lost = d.lost;
                    d.inside(p.rest(), place);
                    // The first of the descriptions that can be read.
                    if d.lost == lost {
                        kinds = 0;
                    } else if kinds > 0 {
                        d.lost = lost;
                    }
                }
            }
            0x15..=0x17 => {
                let l = look(&mut p);
                let up = groups.last().filter(|g| g.kind == 0x1a).map(|g| g.look.t);
                let t = page * up.unwrap_or(Affine::IDENTITY) * l.t;
                let n = usize::from(p.u16());
                let each = if kind == 0x17 { 3 } else { 1 };
                let n = n.min(p.rest().len() / if p.long { 8 } else { 4 } / each);
                let mut pt = || t * Point::new(p.v(), p.v());
                let mut path = BezPath::new();
                let mut way = Point::ZERO;
                for i in 0..n {
                    let (before, at) = if kind == 0x17 { (pt(), pt()) } else { (Point::ZERO, pt()) };
                    match (i, kind) {
                        (0, _) => path.move_to(at),
                        (_, 0x17) => path.curve_to(way, before, at),
                        _ => path.line_to(at),
                    }
                    if kind == 0x17 {
                        way = pt();
                    }
                }
                if path.is_empty() {
                    continue;
                }
                if let Some(g) = groups.last_mut().filter(|g| g.kind == 0x1a) {
                    if g.look.closed || l.closed {
                        path.close_path();
                    }
                    g.path.extend(path.elements().iter().copied());
                } else {
                    let closed = l.closed || l.filled;
                    if closed {
                        path.close_path();
                    }
                    d.curve(path, l.filled, closed, l.framed);
                }
            }
            0x18 => {
                let l = look(&mut p);
                let b = Rect::from_points((p.v(), p.v()), (p.v(), p.v()));
                let (rx, ry) = (p.v().abs(), p.v().abs());
                let path = kurbo::Shape::to_path(&b, 0.01);
                let path = if rx > 0.0 && ry > 0.0 {
                    // Round corners of two radii: round ones, stretched.
                    let s = Affine::scale_non_uniform(1.0, ry / rx);
                    s * kurbo::Shape::to_path(
                        &s.inverse().transform_rect_bbox(b).to_rounded_rect(rx),
                        1e-3 * rx,
                    )
                } else {
                    path
                };
                d.curve(page * l.t * path, l.filled, true, l.framed);
            }
            0x19 => {
                let l = look(&mut p);
                let c = Point::new(p.v(), p.v());
                let (rx, ry) = (p.v().abs().max(1e-9), p.v().abs().max(1e-9));
                let a = Point::new(p.v() / rx, p.v() / ry);
                let b = Point::new(p.v() / rx, p.v() / ry);
                let whole = (a - b).hypot() < 1e-9;
                let e = Affine::translate(c.to_vec2()) * Affine::scale_non_uniform(rx, ry);
                let from = a.to_vec2().atan2();
                let sweep = if whole {
                    std::f64::consts::TAU
                } else {
                    (b.to_vec2().atan2() - from).rem_euclid(std::f64::consts::TAU)
                };
                let mut path =
                    kurbo::Shape::to_path(&kurbo::Arc::new(Point::ZERO, (1.0, 1.0), from, sweep, 0.0), 1e-4);
                if whole || l.closed {
                    path.close_path();
                }
                d.curve(page * l.t * e * path, l.filled, whole || l.closed, l.framed);
            }
            0x1a => held = look(&mut p),
            0x1b => {
                let l = look(&mut p);
                let c = l.t.as_coeffs();
                flips = (c[0] < 0.0, c[3] < 0.0);
                place = rect(&mut p, page * l.t);
            }
            0x1c => {
                let l = look(&mut p);
                p.skip(2);
                let at = page * l.t * Point::new(p.v(), p.v());
                let (h, _) = (p.u8(), p.u8());
                let turn = p.i32() / 65536.0;
                let align = match h {
                    1 => TextAlign::Center,
                    2 => TextAlign::Right,
                    _ => TextAlign::Left,
                };
                words = Some((at, Size::ZERO, align, (turn + l.turn).to_radians(), true));
            }
            0x1d => {
                let l = look(&mut p);
                let b = rect(&mut p, page * l.t);
                words = Some((b.origin(), b.size(), TextAlign::Left, 0.0, false));
            }
            0x21 => {
                let l = look(&mut p);
                place = rect(&mut p, page * l.t);
                kinds = usize::from(p.u16());
            }
            0x25 | 0x26 if sets => d.pen = p.color(kind == 0x26 && p.long),
            0x29 if sets => d.dash = pens.get(&p.u16()).cloned().unwrap_or_default(),
            0x2b if sets => d.width = Some(f64::from(p.u16()) * k.0),
            0x2c if sets => d.width = Some(f64::from(p.u32()) * k.0 / 256.0),
            0x2f | 0x30 if sets => {
                let (part, whole) = (p.u16(), p.u16());
                blend = (f64::from(whole) + f64::from(part) / 65536.0, p.u16(), p.u16());
            }
            0x31 | 0x32 if sets => {
                let wide = kind == 0x32 && p.long;
                let what = p.u8();
                if what == 0 {
                    d.brush = Some(p.color(wide));
                    d.blend = None;
                } else {
                    let n = usize::from(p.u16());
                    let list: Vec<Rgba> = (0..n.min(p.rest().len() / 4)).map(|_| p.color(wide)).collect();
                    if list.len() >= 2 {
                        // From the last colour to the first.
                        let (a, b) = (list[list.len() - 1], list[0]);
                        let kind = match what {
                            1 | 2 => FountainKind::Linear,
                            3..=6 => FountainKind::Radial,
                            _ => FountainKind::Square,
                        };
                        let mut f = Fountain::two(kind, rgb(a), rgb(b), blend.0 - 90.0);
                        f.bilinear = kind == FountainKind::Linear && (blend.1, blend.2) != (0xffff, 0xffff);
                        d.blend = Some(f);
                    }
                }
            }
            _ => {}
        }
        while groups.last().is_some_and(|g| g.left == 0) {
            let g = groups.pop().expect("one is left");
            if g.kind == 0x1a {
                d.curve(g.path, g.look.filled, g.look.closed || g.look.filled, g.look.framed);
            }
        }
        if inner > 0 && groups.len() < 256 {
            groups.push(Group { kind, left: inner, look: held, path: BezPath::new() });
        }
    }
    size
}

fn bitmap_2(p: &mut In, d: &mut Draw, place: Rect, flips: (bool, bool)) {
    let (w, h) = (usize::from(p.u16()), usize::from(p.u16()));
    let (format, packed) = (p.u8(), p.u8());
    let bits: usize = match format {
        1 => 1,
        2 => 2,
        3 => 4,
        4 | 12 => 8,
        5..=7 => 16,
        8 => 24,
        9 => 32,
        _ => {
            d.lost += 1;
            return;
        }
    };
    if w * h == 0 || w * h > LARGEST {
        return;
    }
    let line = (w * bits).div_ceil(8);
    let b = if packed == 1 {
        unpack_2(p, w, line, h, line * h)
    } else {
        let mut b = p.rest().to_vec();
        b.resize(line * h, 0);
        b
    };
    let mut rgba = if bits <= 8 && format != 12 {
        indexed(&b, w, h, bits, &d.colors)
    } else {
        let n = bits / 8;
        b.chunks_exact(n)
            .take(w * h)
            .flat_map(|c| match format {
                12 => [c[0], c[0], c[0], 255],
                5 => [c[1], c[1], c[1], 255],
                6 => {
                    let v = u16::from_le_bytes([c[0], c[1]]);
                    let up = |s: u16| ((v >> s & 31) * 255 / 31) as u8;
                    [up(10), up(5), up(0), 255]
                }
                7 => {
                    let v = u16::from_le_bytes([c[0], c[1]]);
                    let up = |s: u16| ((v >> s & 15) * 17) as u8;
                    [up(0), up(4), up(8), 255]
                }
                8 => [c[0], c[1], c[2], 255],
                _ => [c[0], c[1], c[2], 255 - c[3]],
            })
            .collect()
    };
    rgba.resize(w * h * 4, 255);
    if flips.0 {
        for line in rgba.chunks_exact_mut(w * 4) {
            for x in 0..w / 2 {
                for c in 0..4 {
                    line.swap(x * 4 + c, (w - 1 - x) * 4 + c);
                }
            }
        }
    }
    if flips.1 {
        let lines: Vec<Vec<u8>> = rgba.chunks_exact(w * 4).rev().map(<[u8]>::to_vec).collect();
        rgba = lines.concat();
    }
    d.picture(w, h, &rgba, place);
}

/// Read a WordPerfect picture.
pub fn parse(b: &[u8], ids: &mut IdSource) -> Result<Imported, String> {
    if !is_wpg(b) {
        return Err("not a WordPerfect picture".into());
    }
    let mut head = In { b, at: 4, long: false };
    let start = head.u32() as usize;
    if b[12] != 0 || b[13] != 0 {
        return Err("the file is protected by a password".into());
    }
    let mut r = In { b, at: start, long: false };
    let mut d = Draw {
        ids,
        out: Vec::new(),
        colors: palette(if b[10] == 1 { PALETTE_1 } else { PALETTE_2 }),
        pen: [0, 0, 0, 255],
        width: Some(0.0),
        dash: Vec::new(),
        brush: Some([0, 0, 0, 255]),
        blend: None,
        lost: 0,
    };
    r.at = r.at.max(16);
    let size = match b[10] {
        1 => read_1(r, &mut d),
        2 => read_2(r, &mut d),
        v => return Err(format!("WordPerfect picture version {v}; 1 and 2 are read")),
    };
    if d.out.is_empty() {
        return Err("nothing drawn in the file".into());
    }
    let size = size.unwrap_or(Size::new(100.0, 100.0));
    let warnings = if d.lost > 0 {
        vec![format!("{} picture(s) of a kind not read were left out", d.lost)]
    } else {
        Vec::new()
    };
    Ok(Imported {
        shapes: d.out,
        size: Size::new(size.width.clamp(1.0, 50_000.0), size.height.clamp(1.0, 50_000.0)),
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(version: u8, records: &[(u8, usize, Vec<u8>)]) -> Vec<u8> {
        let mut b = vec![0xff, b'W', b'P', b'C', 26, 0, 0, 0, 1, 0x16, version, 0];
        b.resize(26, 0);
        for (kind, inner, data) in records {
            if version == 2 {
                b.push(1);
            }
            b.push(*kind);
            if version == 2 {
                b.push(*inner as u8);
            }
            b.push(255);
            b.extend((data.len() as u16).to_le_bytes());
            b.extend(data);
        }
        b
    }

    fn words(v: &[i32]) -> Vec<u8> {
        v.iter().flat_map(|v| (*v as u16).to_le_bytes()).collect()
    }

    fn near(b: Rect, x0: f64, y0: f64, x1: f64, y1: f64) {
        let k = 25.4 / 1200.0;
        let want = Rect::new(x0 * k, y0 * k, x1 * k, y1 * k);
        let far = (b.x0 - want.x0).abs() + (b.y0 - want.y0).abs() + (b.x1 - want.x1).abs() + (b.y1 - want.y1).abs();
        assert!(far < 0.05, "{b:?} {want:?}");
    }

    #[test]
    fn version_1_draws_boxes_curves_texts_and_bitmaps() {
        let b = file(1, &[
            (0x0f, 0, [vec![1, 0], words(&[6000, 4800])].concat()),
            (0x01, 0, vec![1, 12]),
            (0x02, 0, vec![0, 0, 0, 0]),
            (0x07, 0, words(&[300, 300, 1500, 900])),
            (0x02, 0, vec![2, 9, 30, 0]),
            (0x06, 0, words(&[2, 0, 0, 1200, 1200])),
            (0x0d, 0, [words(&[100, 240]), vec![0; 13], vec![1, 0, 9, 0, 0]].concat()),
            (0x0c, 0, [words(&[2, 300, 3500]), b"Oi".to_vec()].concat()),
            // Eight pixels of a byte: a run, then a row again.
            (0x14, 0, [words(&[0, 0, 0, 1200, 1200, 8, 2, 8, 1200, 1200]), vec![0x88, 12, 0, 1]].concat()),
            (0x10, 0, vec![]),
        ]);
        assert!(is_wpg(&b));
        let i = parse(&b, &mut IdSource::default()).expect("read");
        assert!((i.size.width - 127.0).abs() < 1e-6 && (i.size.height - 101.6).abs() < 1e-6);
        assert_eq!(i.shapes.len(), 4);
        near(i.shapes[0].bounds(), 300.0, 300.0, 1800.0, 1200.0);
        assert_eq!(i.shapes[0].fill, Fill::Solid(Color::rgb8(255, 0, 0)));
        assert!(i.shapes[0].stroke.is_none());
        assert_eq!(i.shapes[1].stroke.as_ref().map(|s| s.dash.len()), Some(2));
        assert_eq!(i.shapes[1].fill, Fill::None);
        assert!(matches!(&i.shapes[2].kind, ShapeKind::Text { spans, align: TextAlign::Center, .. }
            if spans[0].text == "Oi" && (spans[0].size_pt - 14.4).abs() < 1e-9));
        let ShapeKind::Bitmap { png, width_px: 8, height_px: 2, .. } = &i.shapes[3].kind else {
            panic!("{:?}", i.shapes[3].kind);
        };
        let p = image::load_from_memory(png).expect("png").to_rgba8();
        assert!(p.pixels().all(|p| p.0 == [255, 0, 0, 255]));
    }

    #[test]
    fn version_2_draws_turned_boxes_holes_and_blends() {
        const FILLED: i32 = 1 << 13;
        const CLOSED: i32 = 1 << 14;
        let turned = {
            let mut v = words(&[FILLED | 0x10]);
            for f in [90.0f64, 0.0, 0.0, -1.0, 1.0] {
                v.extend(((f * 65536.0) as i32).to_le_bytes());
            }
            v.extend(words(&[0, 0, 1000, 400, 0, 0]));
            v
        };
        let b = file(2, &[
            (0x01, 0, [words(&[1200, 1200]), vec![0], words(&[0, 0, 6000, 4800, 100, 0, 6100, 4800])].concat()),
            (0x31, 0, vec![0, 255, 0, 0, 0]),
            (0x18, 0, turned),
            (0x31, 0, [vec![1, 2, 0], vec![255, 255, 0, 0], vec![0, 0, 255, 0], vec![0, 0]].concat()),
            (0x18, 0, words(&[FILLED, 100, 0, 700, 600, 0, 0])),
            (0x31, 0, vec![0, 0, 0, 0, 0]),
            (0x1a, 2, words(&[FILLED | CLOSED])),
            (0x15, 0, words(&[CLOSED, 4, 0, 0, 900, 0, 900, 900, 0, 900])),
            (0x15, 0, words(&[CLOSED, 4, 300, 300, 600, 300, 600, 600, 300, 600])),
            (0x02, 0, vec![]),
        ]);
        let i = parse(&b, &mut IdSource::default()).expect("read");
        assert_eq!(i.shapes.len(), 3);
        // Turned a quarter round the corner: 1000 up, 400 to the left.
        near(i.shapes[0].bounds(), -500.0, 0.0, -100.0, 1000.0);
        let Fill::Fountain(f) = &i.shapes[1].fill else { panic!("a blend") };
        assert_eq!(f.stops.len(), 2);
        near(i.shapes[1].bounds(), 0.0, 0.0, 600.0, 600.0);
        let ShapeKind::Path { path, closed: true } = &i.shapes[2].kind else { panic!("a curve") };
        let k = 25.4 / 1200.0;
        assert_eq!(kurbo::Shape::winding(path, Point::new(350.0 * k, 450.0 * k)) % 2, 0);
        assert_ne!(kurbo::Shape::winding(path, Point::new(50.0 * k, 450.0 * k)) % 2, 0);
    }

    #[test]
    fn cut_and_damaged_files_do_not_stop_the_program() {
        let whole = file(2, &[
            (0x01, 0, [words(&[0, 0]), vec![0], words(&[0, 0, 6000, 4800, 0, 0, 6000, 4800])].concat()),
            (0x1b, 0, words(&[0, 0, 0, 100, 100, 1, 1])),
            (0x0e, 0, [words(&[4, 4]), vec![4, 1, 0x7e, 0xfe, 9, 0x7d, 3, 0xfd, 200, 0x83]].concat()),
        ]);
        for n in 0..whole.len() {
            let _ = parse(&whole[..n], &mut IdSource::default());
        }
        for i in 26..whole.len() {
            for v in [0, 0x7f, 0xff] {
                let mut b = whole.clone();
                b[i] = v;
                let _ = parse(&b, &mut IdSource::default());
            }
        }
        assert!(!is_wpg(b"\xffWPC"));
    }
}
