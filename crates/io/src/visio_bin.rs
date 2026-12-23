//! Binary Visio drawings (`.vsd`, Visio 2000 to 2010): the streams the
//! file's trailer points at, unpacked, and their blocks, read into the
//! sheets `visio.rs` draws.

use std::collections::HashSet;

use crate::visio::{stencil_pages, Book, Cells, Geom, Page, Row, Run, Sheet};

/// Streams inside streams at most.
const DEEPEST: usize = 24;
/// Bytes unpacked at most, all streams together.
const LARGEST: usize = 512 << 20;

const NONE: u32 = u32::MAX;

/// The drawing's own bytes, out of its compound file.
pub(crate) fn stream(b: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read as _;
    const MARK: &[u8] = b"Visio (TM) Drawing\r\n";
    if b.starts_with(MARK) {
        return Some(b.to_vec());
    }
    if !b.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) {
        return None;
    }
    let mut f = cfb::CompoundFile::open(std::io::Cursor::new(b)).ok()?;
    let mut out = Vec::new();
    f.open_stream("/VisioDocument").ok()?.take(LARGEST as u64).read_to_end(&mut out).ok()?;
    out.starts_with(MARK).then_some(out)
}

/// Little-endian numbers from a slice; past its end they are 0.
#[derive(Clone, Copy)]
struct In<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> In<'a> {
    fn new(b: &'a [u8]) -> Self {
        In { b, at: 0 }
    }
    fn end(&self) -> bool {
        self.at >= self.b.len()
    }
    fn skip(&mut self, n: usize) {
        self.at = self.at.saturating_add(n);
    }
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let v = self
            .at
            .checked_add(N)
            .and_then(|e| self.b.get(self.at..e))
            .map_or([0; N], |s| s.try_into().expect("as long"));
        self.skip(N);
        v
    }
    fn u8(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn f64(&mut self) -> f64 {
        let v = f64::from_le_bytes(self.take());
        if v.is_finite() { v } else { 0.0 }
    }
    /// A number after the byte that tells its unit.
    fn cell(&mut self) -> f64 {
        self.skip(1);
        self.f64()
    }
    fn rest(&self) -> &'a [u8] {
        self.b.get(self.at..).unwrap_or(&[])
    }
    fn color(&mut self) -> [u8; 4] {
        self.take()
    }
}

/// The packing of Visio's streams: a flag byte for eight items, each a
/// byte or a stretch from the last 4096 bytes.
fn unpack(b: &[u8], most: usize) -> Vec<u8> {
    let mut ring = [0u8; 4096];
    let mut out = Vec::with_capacity(b.len() * 3);
    let mut pos = 0usize;
    let mut i = 0;
    while i < b.len() && out.len() < most {
        let flags = b[i];
        i += 1;
        for bit in 0..8 {
            if i >= b.len() {
                break;
            }
            if flags >> bit & 1 == 1 {
                ring[pos & 4095] = b[i];
                out.push(b[i]);
                pos += 1;
                i += 1;
                continue;
            }
            let Some(p) = b.get(i..i + 2) else {
                i = b.len();
                break;
            };
            i += 2;
            let length = usize::from(p[1] & 15) + 3;
            let from = usize::from(p[1] & 0xf0) << 4 | usize::from(p[0]);
            let from = (from + 18) & 4095;
            for j in 0..length {
                let v = ring[(from + j) & 4095];
                ring[(pos + j) & 4095] = v;
                out.push(v);
            }
            pos += length;
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
struct Pointer {
    kind: u32,
    offset: usize,
    length: usize,
    format: u16,
}

fn pointer(r: &mut In) -> Pointer {
    let kind = r.u32();
    r.skip(4);
    Pointer { kind, offset: r.u32() as usize, length: r.u32() as usize, format: r.u16() }
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Nowhere,
    Styles,
    Pages,
    Masters,
}

/// The order a list of shapes is kept in.
#[derive(Default, Clone)]
struct Order {
    order: Vec<u32>,
    ids: Vec<(u32, u32)>,
}

impl Order {
    fn at(&self, id: u32) -> usize {
        let chunk = self.ids.iter().find(|i| i.1 == id).map(|i| i.0);
        chunk
            .and_then(|c| {
                self.order
                    .iter()
                    .position(|o| *o == c)
                    .or_else(|| self.ids.iter().position(|i| i.0 == c))
            })
            .unwrap_or(usize::MAX)
    }
}

#[derive(Default)]
struct Open {
    /// Its first block was read.
    begun: bool,
    sheet: Sheet,
    parent: u32,
    order: Order,
    /// Letters and paragraphs: how many characters each row takes.
    char_counts: Vec<(u32, usize)>,
    para_counts: Vec<(u32, usize)>,
    text: String,
    names: Vec<(u32, String)>,
    fields: Vec<(u32, Result<u32, String>)>,
    geom: Option<u32>,
    row: u32,
    /// The curve rows' order in the section, when the list tells it.
    points: Vec<u32>,
    foreign: (u16, u32),
    data: Vec<u8>,
    long: Vec<(u32, String)>,
}

struct Reader<'a> {
    file: &'a [u8],
    /// 6 or 11.
    version: u8,
    book: Book,
    place: Place,
    page: Option<(Page, Order)>,
    list: Vec<Open>,
    open: Option<Open>,
    style: Option<Sheet>,
    unpacked: usize,
    visited: HashSet<usize>,
    colors: Vec<[u8; 4]>,
}

fn utf16(b: &[u8]) -> String {
    let v: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&v)
}

impl Reader<'_> {
    fn string(&self, b: &[u8]) -> String {
        let s = if self.version >= 11 {
            utf16(b)
        } else {
            encoding_rs::WINDOWS_1252.decode_without_bom_handling(b).0.into_owned()
        };
        s.trim_end_matches('\0').to_string()
    }

    fn put(&mut self, name: &str, v: f64) {
        self.set(name, format!("{v}"));
    }

    fn set(&mut self, name: &str, v: String) {
        if let Some(c) = self.cells() {
            c.insert(name.into(), v);
        }
    }

    fn cells(&mut self) -> Option<&mut Cells> {
        if self.place == Place::Styles {
            return self.style.as_mut().map(|s| &mut s.cells);
        }
        if let Some(o) = &mut self.open {
            return Some(&mut o.sheet.cells);
        }
        self.page.as_mut().map(|p| &mut p.0.sheet.cells)
    }

    fn sheet(&mut self) -> Option<&mut Sheet> {
        if self.place == Place::Styles {
            return self.style.as_mut();
        }
        self.open.as_mut().map(|o| &mut o.sheet)
    }

    fn streams(&mut self, b: &[u8], shift: usize, depth: usize) {
        let mut r = In::new(b);
        r.at = shift;
        let offset = r.u32() as usize;
        r.at = (offset + shift).saturating_sub(4);
        let mut listed = r.u32() as usize;
        let count = (r.u32() as usize).min(b.len() / 18 + 1);
        r.skip(4);
        let mut all: Vec<(usize, Pointer)> = Vec::new();
        for i in 0..count {
            let p = pointer(&mut r);
            if p.kind != 0 {
                all.push((i, p));
            }
        }
        if listed <= 1 {
            listed = 0;
        }
        let order: Vec<usize> = (0..listed.min(b.len() / 4)).map(|_| r.u32() as usize).collect();
        // Names and fonts are needed by the rest.
        let rank = |(i, p): &(usize, Pointer)| match p.kind {
            0x32 => (0, 0),
            0x34 | 0xc9 => (1, 0),
            0xd8 => (2, 0),
            _ => (3, order.iter().position(|o| o == i).unwrap_or(usize::MAX)),
        };
        all.sort_by_key(rank);
        for (i, p) in all {
            self.stream(p, i as u32, depth + 1);
        }
    }

    fn stream(&mut self, p: Pointer, idx: u32, depth: usize) {
        if depth > DEEPEST || self.unpacked > LARGEST {
            return;
        }
        let Some(raw) = self.file.get(p.offset..) else { return };
        let raw = &raw[..raw.len().min(p.length)];
        let packed = p.format & 2 != 0;
        let owned;
        let data: &[u8] = if packed {
            owned = unpack(raw, LARGEST - self.unpacked);
            &owned
        } else {
            raw
        };
        self.unpacked += data.len();
        let shift = if packed { 4 } else { 0 };
        let shape = matches!(p.kind, 0x47 | 0x48 | 0x4d | 0x4e);
        match p.kind {
            0x1a => self.place = Place::Styles,
            0x27 => self.place = Place::Pages,
            0x1d => self.place = Place::Masters,
            0x15 | 0x1e => {
                let page = Page { id: idx, background: p.format & 1 == 0, ..Default::default() };
                self.page = Some((page, Order::default()));
                self.list.clear();
            }
            _ if shape => {
                self.close();
                self.open = Some(Open {
                    sheet: Sheet { id: idx, guide: p.kind == 0x4d, own_geoms: true, ..Default::default() },
                    ..Default::default()
                });
            }
            _ => {}
        }
        match p.format >> 4 {
            0x4 | 0x5 | 0x0 => {
                let body = data.get(shift..).unwrap_or(&[]);
                self.block(p.kind, idx, false, body, body);
                if p.format >> 4 == 5 && p.kind != 0x16 && self.visited.insert(p.offset) {
                    self.streams(data, shift, depth);
                    self.visited.remove(&p.offset);
                }
            }
            0xd | 0xc | 0x8 => self.blocks(data, idx),
            _ => {}
        }
        match p.kind {
            _ if shape => self.close(),
            0x15 | 0x1e => self.end_page(p.kind == 0x1e),
            0x1a => {
                self.end_style();
                self.place = Place::Nowhere;
            }
            0x27 | 0x1d => self.place = Place::Nowhere,
            _ => {}
        }
    }

    fn blocks(&mut self, b: &[u8], idx: u32) {
        let mut r = In::new(b);
        while !r.end() {
            // Zeros between blocks.
            while !r.end() && b[r.at] == 0 {
                r.at += 1;
            }
            if r.end() {
                return;
            }
            let (kind, id, list, length) = (r.u32(), r.u32(), r.u32(), r.u32() as usize);
            let (level, unknown) = (r.u16(), r.u8());
            let trailer = if self.version >= 11 {
                let mut t = 0;
                if list != 0 || matches!(kind, 0x71 | 0x70 | 0x6b | 0x6a | 0x69 | 0x66 | 0x65 | 0x2c) {
                    t += 8;
                }
                if list != 0
                    || (level == 2 && unknown == 0x55)
                    || (level == 2 && unknown == 0x54 && kind == 0xaa)
                    || (level == 3 && unknown != 0x50 && unknown != 0x54)
                {
                    t += 4;
                }
                if matches!(
                    kind,
                    0x64 | 0x65 | 0x66 | 0x69 | 0x6a | 0x6b | 0x6f | 0x71 | 0x92 | 0xa9 | 0xb4 | 0xb6 | 0xb9 | 0xc7
                ) && t != 12
                    && t != 4
                {
                    t += 4;
                }
                if matches!(kind, 0x1f | 0xc9 | 0x2d | 0xd1) { 0 } else { t }
            } else if matches!(kind, 0x1f | 0xc9) {
                0
            } else if list != 0 || matches!(kind, 0x64..=0x73 | 0x76 | 0x2c | 0x0d) {
                8
            } else {
                0
            };
            let start = r.at.min(b.len());
            let end = start.saturating_add(length).min(b.len());
            let whole = end.saturating_add(trailer).min(b.len());
            self.block(kind, if id == NONE { idx } else { id }, trailer > 0, &b[start..end], &b[start..whole]);
            r.at = whole.max(start + 1);
        }
    }

    /// The order a list keeps its members in.
    fn listed(&self, trailer: bool, b: &[u8]) -> Vec<u32> {
        if !trailer {
            return Vec::new();
        }
        let mut r = In::new(b);
        let (head, children) = (r.u32() as usize, r.u32() as usize / 4);
        r.skip(head);
        let rest = r.rest();
        rest.chunks_exact(4).take(children).map(|c| In::new(c).u32()).collect()
    }

    fn hex(&self, c: [u8; 4]) -> String {
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    }

    fn geom_row(&mut self, id: u32, kind: &str, cells: &[(&str, f64)]) {
        let Some(o) = &mut self.open else { return };
        let Some(g) = o.geom.and_then(|g| o.sheet.geoms.get_mut(&g)) else {
            return;
        };
        let at = match o.points.iter().position(|p| *p == id) {
            Some(p) => p as u32,
            None => {
                o.row += 1;
                1_000_000 + o.row
            }
        };
        let cells = cells.iter().map(|(n, v)| (n.to_string(), format!("{v}"))).collect();
        g.rows.insert(at, Row { kind: kind.into(), gone: false, cells });
    }

    /// `b`: the block; `whole`: with its trailer.
    fn block(&mut self, kind: u32, id: u32, trailer: bool, b: &[u8], whole: &[u8]) {
        let mut r = In::new(b);
        match kind {
            0x47 | 0x48 | 0x4d | 0x4e => {
                // A page can hold its shapes as blocks of its own stream.
                if self.open.as_ref().is_none_or(|o| o.begun) {
                    self.close();
                    self.open = Some(Open {
                        sheet: Sheet { id, guide: kind == 0x4d, own_geoms: true, ..Default::default() },
                        ..Default::default()
                    });
                }
                let Some(o) = &mut self.open else { return };
                o.begun = true;
                if id != NONE {
                    o.sheet.id = id;
                }
                r.skip(10);
                o.parent = r.u32();
                let mut next = || {
                    r.skip(4);
                    let v = r.u32();
                    (v != NONE && r.at <= b.len()).then_some(v)
                };
                o.sheet.master = next();
                o.sheet.part = next();
                o.sheet.fill = next();
                o.sheet.line = next();
                o.sheet.letters = next();
            }
            0x9b => {
                for n in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"] {
                    let v = r.cell();
                    self.put(n, v);
                }
                for n in ["FlipX", "FlipY"] {
                    let v = r.u8();
                    self.put(n, f64::from(v.min(1)));
                }
            }
            0x9c => {
                for n in ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"] {
                    let v = r.cell();
                    self.put(n, v);
                }
            }
            0x65 => {
                let order = self.listed(trailer, whole);
                if let Some(o) = &mut self.open {
                    o.order.order = order;
                } else if let Some(p) = &mut self.page {
                    p.1.order = order;
                }
            }
            0x83 => {
                let v = r.u32();
                if let Some(o) = &mut self.open {
                    o.order.ids.push((id, v));
                } else if let Some(p) = &mut self.page {
                    p.1.ids.push((id, v));
                }
            }
            0x85 => {
                let width = r.cell();
                r.skip(1);
                let c = r.color();
                let pattern = r.u8();
                let round = r.cell();
                r.skip(1);
                let (a, z, cap) = (r.u8(), r.u8(), r.u8());
                self.put("LineWeight", width);
                self.set("LineColor", self.hex(c));
                self.put("LineColorTrans", f64::from(c[3]) / 255.0);
                self.put("LinePattern", f64::from(pattern));
                self.put("Rounding", round);
                self.put("BeginArrow", f64::from(a));
                self.put("EndArrow", f64::from(z));
                self.put("LineCap", f64::from(cap));
            }
            0x86 => {
                let (fi, mut fore) = (r.u8(), r.color());
                let (bi, mut back) = (r.u8(), r.color());
                if fore == [0; 4] && back == [0; 4] {
                    let pick = |i: u8| self.colors.get(usize::from(i)).copied().unwrap_or([0; 4]);
                    (fore, back) = (pick(fi), pick(bi));
                }
                let pattern = r.u8();
                self.set("FillForegnd", self.hex(fore));
                self.set("FillBkgnd", self.hex(back));
                self.put("FillForegndTrans", f64::from(fore[3]) / 255.0);
                self.put("FillBkgndTrans", f64::from(back[3]) / 255.0);
                self.put("FillPattern", f64::from(pattern));
            }
            0x87 => {
                for n in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                    let v = r.cell();
                    self.put(n, v);
                }
                let v = r.u8();
                self.put("VerticalAlign", f64::from(v));
            }
            0x6c => {
                let points = self.listed(trailer, whole);
                if let Some(o) = &mut self.open {
                    let n = o.sheet.geoms.len() as u32;
                    o.sheet.geoms.insert(n, Geom::default());
                    o.geom = Some(n);
                    o.points = points;
                }
            }
            0x89 => {
                let f = r.u8();
                if let Some(o) = &mut self.open {
                    if let Some(g) = o.geom.and_then(|g| o.sheet.geoms.get_mut(&g)) {
                        for (n, bit) in [("NoFill", 1), ("NoLine", 2), ("NoShow", 4)] {
                            g.cells.insert(n.into(), u8::from(f & bit != 0).to_string());
                        }
                    }
                }
            }
            0x8a => {
                let v = [("X", r.cell()), ("Y", r.cell())];
                self.geom_row(id, "MoveTo", &v);
            }
            0x8b => {
                let v = [("X", r.cell()), ("Y", r.cell())];
                self.geom_row(id, "LineTo", &v);
            }
            0x8c => {
                let v = [("X", r.cell()), ("Y", r.cell()), ("A", r.cell())];
                self.geom_row(id, "ArcTo", &v);
            }
            0x8d => {
                let v = [("X", r.cell()), ("Y", r.cell()), ("A", r.cell()), ("B", r.cell())];
                self.geom_row(id, "InfiniteLine", &v);
            }
            0x8f | 0x90 => {
                let v = ["X", "Y", "A", "B", "C", "D"].map(|n| (n, r.cell()));
                self.geom_row(id, if kind == 0x8f { "Ellipse" } else { "EllipticalArcTo" }, &v);
            }
            0xa5 => {
                let v = [
                    ("X", r.cell()),
                    ("Y", r.cell()),
                    ("A", r.f64()),
                    ("B", r.f64()),
                    ("C", r.f64()),
                    ("D", f64::from(r.u8())),
                ];
                self.geom_row(id, "SplineStart", &v);
            }
            0xa6 => {
                let v = [("X", r.cell()), ("Y", r.cell()), ("A", r.f64())];
                self.geom_row(id, "SplineKnot", &v);
            }
            0xc1 | 0xc3 => self.long_row(kind, id, b),
            0xd1 => {
                let kind = r.u8();
                r.skip(15);
                let mut v: Vec<f64> = Vec::new();
                let per = if kind == 0x82 {
                    v.push(r.f64());
                    v.push(f64::from(r.u16()));
                    4
                } else if kind == 0x80 {
                    2
                } else {
                    return;
                };
                v.push(f64::from(r.u8()));
                v.push(f64::from(r.u8()));
                let n = (r.u32() as usize).min(b.len() / (8 * per));
                v.extend((0..n * per).map(|_| r.f64()));
                if let Some(o) = &mut self.open {
                    o.long.push((id, written(&v)));
                }
            }
            0x98 => {
                for n in ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"] {
                    let v = r.cell();
                    self.put(n, v);
                }
                let (mut what, mode) = (r.u16(), r.u16());
                if mode == 8 {
                    what = 4;
                }
                r.skip(9);
                let format = r.u32();
                if let Some(o) = &mut self.open {
                    o.foreign = (what, format);
                }
            }
            0x0c => {
                if let Some(o) = &mut self.open {
                    o.data = b.to_vec();
                }
            }
            0x92 => {
                let v: [f64; 6] = std::array::from_fn(|_| r.cell());
                if let Some(p) = &mut self.page {
                    let c = &mut p.0.sheet.cells;
                    for (n, v) in [("PageWidth", v[0]), ("PageHeight", v[1]), ("PageScale", v[4]), ("DrawingScale", v[5])] {
                        c.insert(n.into(), format!("{v}"));
                    }
                }
            }
            0x15 => {
                r.skip(8);
                let v = r.u32();
                if let Some(p) = &mut self.page {
                    p.0.back = (v != NONE && v != p.0.id).then_some(v);
                }
            }
            0x4a => {
                self.end_style();
                r.skip(0x22);
                let mut next = |first: bool| {
                    if !first {
                        r.skip(4);
                    }
                    let v = r.u32();
                    (v != NONE).then_some(v)
                };
                let (line, fill, letters) = (next(true), next(false), next(false));
                if self.place == Place::Styles {
                    self.style = Some(Sheet { id, line, fill, letters, ..Default::default() });
                }
            }
            0x94 => {
                let count = r.u32() as usize;
                let font = r.u16();
                r.skip(1);
                let c = r.color();
                let (m1, m2, _) = (r.u8(), r.u8(), r.u8());
                r.skip(4);
                let size = r.f64();
                let c = self.hex(c);
                let cells: Cells = [
                    ("Font", font.to_string()),
                    ("Color", c),
                    ("Style", (m1 & 15).to_string()),
                    ("Case", (m2 & 1).to_string()),
                    ("Size", format!("{size}")),
                ]
                .map(|(n, v)| (n.to_string(), v))
                .into();
                let style = self.place == Place::Styles;
                let Some(s) = self.sheet() else { return };
                let at = if style { 0 } else { s.chars.len() as u32 };
                s.chars.insert(at, Row { cells, ..Default::default() });
                if let Some(o) = &mut self.open {
                    o.char_counts.push((at, count));
                }
            }
            0x95 => {
                let count = r.u32() as usize;
                let mut cells = Cells::new();
                for n in ["IndFirst", "IndLeft", "IndRight", "SpLine", "SpBefore", "SpAfter"] {
                    cells.insert(n.into(), format!("{}", r.cell()));
                }
                cells.insert("HorzAlign".into(), r.u8().to_string());
                let style = self.place == Place::Styles;
                let Some(s) = self.sheet() else { return };
                let at = if style { 0 } else { s.paras.len() as u32 };
                s.paras.insert(at, Row { cells, ..Default::default() });
                if let Some(o) = &mut self.open {
                    o.para_counts.push((at, count));
                }
            }
            0x0e => {
                let t = self.string(b.get(8..).unwrap_or(&[]));
                if let Some(o) = &mut self.open {
                    o.text = t;
                }
            }
            0x2d => {
                let t = self.string(b);
                if let Some(o) = &mut self.open {
                    o.names.push((id, t));
                }
            }
            0xa1 => {
                r.skip(7);
                let unit = r.u8();
                let field = if unit == 232 { Ok(r.u32()) } else { Err(shown(r.f64(), unit)) };
                if let Some(o) = &mut self.open {
                    o.fields.push((id, field));
                }
            }
            0xa4 => {
                if r.u8() & 0x20 != 0 {
                    self.put("HideText", 1.0);
                }
            }
            0xa7 => {
                r.skip(13);
                let n = usize::from(r.u8()) * if self.version >= 11 { 2 } else { 1 };
                let rest = r.rest();
                let t = self.string(&rest[..n.min(rest.len())]);
                self.set("LayerMember", t);
            }
            0xa8 => {
                r.skip(13);
                r.skip(1);
                let v = r.u8();
                if let Some(p) = self.page.as_mut().filter(|_| r.at <= b.len()) {
                    let cells = [("Visible".to_string(), v.min(1).to_string())].into();
                    p.0.sheet.layers.insert(id, Row { cells, ..Default::default() });
                }
            }
            0x16 => {
                r.skip(2);
                let n = r.u8();
                r.skip(1);
                self.colors = (0..n).map(|_| r.color()).collect();
            }
            0xd7 => {
                r.skip(4);
                let rest = r.rest();
                let t = utf16(&rest[..rest.len().min(64)]);
                self.book.fonts.insert(id, t.split('\0').next().unwrap_or("").into());
            }
            0x19 => {
                r.skip(6);
                let end = r.rest().iter().position(|b| *b == 0).unwrap_or(r.rest().len());
                let t = self.string(&r.rest()[..end]);
                self.book.fonts.insert(id, t);
            }
            _ => {}
        }
    }

    /// A NURBS or a polyline: its points in the row itself or in a block
    /// of their own.
    fn long_row(&mut self, kind: u32, id: u32, b: &[u8]) {
        let nurbs = kind == 0xc3;
        let mut r = In::new(b);
        let mut cells = vec![("X", r.cell()), ("Y", r.cell())];
        if nurbs {
            cells.extend([("A", r.f64()), ("B", r.f64()), ("C", r.f64()), ("D", r.f64())]);
        }
        r.skip(1);
        let formula = if r.u8() == if nurbs { 0x8a } else { 0x8b } {
            r.skip(3);
            Err(r.u32())
        } else {
            r.skip(9);
            // The block that tells of the cell the points are in.
            let want = if nurbs { 6 } else { 2 };
            let mut found = Vec::new();
            while r.at + 6 < b.len() {
                let start = r.at;
                let length = r.u32() as usize;
                r.skip(1);
                let cell = r.u8();
                if length < 6 {
                    break;
                }
                if cell == want {
                    let end = start.saturating_add(length).min(b.len());
                    found = typed(In { b: &b[..end], at: r.at }, nurbs);
                    break;
                }
                r.at = start + length;
            }
            Ok(written(&found))
        };
        let name = if nurbs { "NURBSTo" } else { "PolylineTo" };
        let last = |o: &Open| o.sheet.geoms.get(&o.geom.unwrap_or(0)).map(|g| g.rows.len());
        let before = self.open.as_ref().and_then(last);
        self.geom_row(id, name, &cells);
        let Some(o) = &mut self.open else { return };
        if last(o) == before {
            return;
        }
        let at = o.points.iter().position(|p| *p == id).map_or(1_000_000 + o.row, |p| p as u32);
        let cell = if nurbs { "E" } else { "A" };
        let v = match formula {
            Ok(v) => v,
            // Looked up when the shape is whole.
            Err(n) => format!("data {n}"),
        };
        if let Some(row) = o.geom.and_then(|g| o.sheet.geoms.get_mut(&g)).and_then(|g| g.rows.get_mut(&at)) {
            row.cells.insert(cell.into(), v);
        }
    }

    fn end_style(&mut self) {
        if let Some(s) = self.style.take() {
            self.book.styles.insert(s.id, s);
        }
    }

    fn close(&mut self) {
        let Some(mut o) = self.open.take() else { return };
        for g in o.sheet.geoms.values_mut() {
            for v in g.rows.values_mut().flat_map(|r| r.cells.values_mut()) {
                if let Some(n) = v.strip_prefix("data ").and_then(|n| n.parse::<u32>().ok()) {
                    *v = o.long.iter().find(|l| l.0 == n).map(|l| l.1.clone()).unwrap_or_default();
                }
            }
        }
        if o.sheet.geoms.is_empty() {
            o.sheet.own_geoms = false;
        }
        if !o.text.is_empty() {
            o.sheet.text = Some(split(&o));
        }
        if !o.data.is_empty() || o.foreign != (0, 0) {
            let (what, format) = o.foreign;
            let mut data = std::mem::take(&mut o.data);
            let kind = match (what, format) {
                (0 | 4, _) if crate::emf::is_emf(&data) => "emf",
                (0 | 4, _) => "wmf",
                (1, 0) => {
                    data = with_header(&data);
                    "bmp"
                }
                (1, _) => "bitmap",
                _ => "ole",
            };
            o.sheet.picture = Some((kind.into(), std::sync::Arc::new(data)));
        }
        self.list.push(o);
    }

    /// The shapes of a page, each inside the one it belongs to.
    fn end_page(&mut self, master: bool) {
        self.close();
        let Some((mut page, order)) = self.page.take() else { return };
        let list = std::mem::take(&mut self.list);
        let ids: HashSet<u32> = list.iter().map(|o| o.sheet.id).collect();
        let mut by: std::collections::BTreeMap<u32, Vec<Open>> = Default::default();
        for o in list {
            let own = o.parent == o.sheet.id || !ids.contains(&o.parent);
            by.entry(if own { 0 } else { o.parent }).or_default().push(o);
        }
        fn gather(
            parent: u32,
            order: &Order,
            by: &mut std::collections::BTreeMap<u32, Vec<Open>>,
            depth: usize,
        ) -> Vec<Sheet> {
            let mut list = by.remove(&parent).unwrap_or_default();
            list.sort_by_key(|o| order.at(o.sheet.id));
            list.into_iter()
                .map(|mut o| {
                    if depth < 40 && o.sheet.id != 0 {
                        o.sheet.children = gather(o.sheet.id, &o.order, by, depth + 1);
                    }
                    o.sheet
                })
                .collect()
        }
        page.shapes = gather(0, &order, &mut by, 0);
        if master {
            self.book.masters.insert(page.id, page.shapes);
        } else {
            self.book.pages.push(page);
        }
    }
}

fn written(v: &[f64]) -> String {
    let list: Vec<String> = v.iter().map(|v| format!("{v}")).collect();
    format!("({})", list.join(","))
}

/// The arguments of a NURBS or polyline as the file writes them: each
/// after a byte with its kind, or, for NURBS, as a plain table.
fn typed(mut r: In, nurbs: bool) -> Vec<f64> {
    let mut out = Vec::new();
    let first = r.u8();
    if nurbs && first == 0x8a {
        out.extend([r.f64(), f64::from(r.u16()), f64::from(r.u8()), f64::from(r.u8())]);
        let n = (r.u32() as usize).min(r.rest().len() / 32);
        out.extend((0..n * 4).map(|_| r.f64()));
        return out;
    }
    let mut kind = first;
    while kind != 0x81 && r.at < r.b.len() {
        out.push(if kind == 0x20 { r.f64() } else { f64::from(r.u16()) });
        kind = r.u8();
    }
    out
}

/// The number of a field, as its unit is shown.
fn shown(v: f64, unit: u8) -> String {
    let plain = |v: f64| {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    match unit {
        // Days since the end of 1899.
        40 => {
            let days = v.floor() as i64 + 2_415_019;
            let l = days + 68_569;
            let n = 4 * l / 146_097;
            let l = l - (146_097 * n + 3) / 4;
            let i = 4000 * (l + 1) / 1_461_001;
            let l = l - 1461 * i / 4 + 31;
            let j = 80 * l / 2447;
            let day = l - 2447 * j / 80;
            let l = j / 11;
            format!("{:04}-{:02}-{:02}", 100 * (n - 49) + i + l, j + 2 - 12 * l, day)
        }
        33 => format!("{}%", plain(v * 100.0)),
        // Spans of time are kept in days.
        43 => format!("{} ew.", plain(v / 7.0)),
        44 => format!("{} ed.", plain(v)),
        45 => format!("{} eh.", plain(v * 24.0)),
        46 => format!("{} em.", plain(v * 1440.0)),
        47 => format!("{} es.", plain(v * 86_400.0)),
        50 => format!("{} pt", plain(v * 72.0)),
        51 => format!("{} p", plain(v * 6.0)),
        // Didots of 0.375 mm, twelve to a cicero.
        53 => format!("{} d", plain(v * 25.4 / 0.375)),
        54 => format!("{} c", plain(v * 25.4 / 4.5)),
        65 => format!("{} in", plain(v)),
        66 => format!("{} ft", plain(v / 12.0)),
        68 => format!("{} mi", plain(v / 63_360.0)),
        69 => format!("{} cm", plain(v * 2.54)),
        70 => format!("{} mm", plain(v * 25.4)),
        71 => format!("{} m", plain(v * 0.0254)),
        72 => format!("{} km", plain(v * 0.000_025_4)),
        75 => format!("{} yd", plain(v / 36.0)),
        76 => format!("{} nm.", plain(v * 0.0254 / 1852.0)),
        81 => format!("{}°", plain(v.to_degrees())),
        _ => plain(v),
    }
}

/// The text cut where its letters' or paragraphs' look changes, its
/// fields written out.
fn split(o: &Open) -> Vec<Run> {
    let row = |counts: &[(u32, usize)], at: usize| {
        let mut end = 0;
        for (r, n) in counts {
            end += n;
            if at < end || *n == 0 {
                return *r;
            }
        }
        counts.last().map_or(0, |c| c.0)
    };
    let mut fields = o.fields.iter();
    let mut out: Vec<Run> = Vec::new();
    let mut at = 0;
    for c in o.text.chars() {
        let (chars, para) = (row(&o.char_counts, at), row(&o.para_counts, at));
        at += c.len_utf16();
        if c == '\0' {
            continue;
        }
        if out.last().is_none_or(|r| r.chars != chars || r.para != para) {
            out.push(Run { text: String::new(), chars, para });
        }
        let to = &mut out.last_mut().expect("just pushed").text;
        if c == '\u{fffc}' || c == '\u{1e}' {
            match fields.next() {
                Some((_, Ok(n))) => {
                    to.push_str(o.names.iter().find(|x| x.0 == *n).map_or("", |x| &x.1));
                }
                Some((_, Err(s))) => to.push_str(s),
                None => {}
            }
        } else {
            to.push(c);
        }
    }
    out
}

/// A bitmap without the first 14 bytes of its file gets them.
fn with_header(b: &[u8]) -> Vec<u8> {
    let mut r = In::new(b);
    let head = r.u32();
    r.skip(8);
    r.skip(2);
    let depth = r.u16();
    let packing = r.u32();
    r.skip(12);
    let used = r.u32();
    let colors = match (depth, used) {
        (_, n) if n > 0 => n.min(256),
        (1..=8, _) => 1 << depth,
        _ => 0,
    };
    let masks = if packing == 3 && head == 40 { 12 } else { 0 };
    let mut out = b"BM".to_vec();
    out.extend((b.len() as u32 + 14).to_le_bytes());
    out.extend([0; 4]);
    out.extend((14 + head.min(1024) + colors * 4 + masks).to_le_bytes());
    out.extend(b);
    out
}

pub(crate) fn read(b: &[u8]) -> Result<Book, String> {
    let version = b.get(0x1a).copied().unwrap_or(0);
    if !matches!(version, 6 | 11) {
        return Err(format!("Visio format {version}; 6 (Visio 2000 and 2002) and 11 (2003 to 2010) are read"));
    }
    let mut r = Reader {
        file: b,
        version,
        book: Book::default(),
        place: Place::Nowhere,
        page: None,
        list: Vec::new(),
        open: None,
        style: None,
        unpacked: 0,
        visited: HashSet::new(),
        colors: Vec::new(),
    };
    let mut at = In::new(b);
    at.at = 0x24;
    let p = pointer(&mut at);
    r.stream(p, 0, 0);
    if r.book.pages.is_empty() {
        stencil_pages(&mut r.book);
    }
    Ok(r.book)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_bytes_come_back() {
        // Eight plain bytes, then a stretch of four from the first of them.
        let mut b = vec![0xff];
        b.extend(b"abcdefgh");
        b.push(0);
        let from = 4096 - 18;
        b.extend([(from & 255) as u8, ((from >> 4) & 0xf0) as u8 | 1]);
        assert_eq!(unpack(&b, 1000), b"abcdefghabcd");
    }

    #[test]
    fn days_and_lengths_are_written_as_units() {
        assert_eq!(shown(1.0, 40), "1899-12-31");
        assert_eq!(shown(45_000.0, 40), "2023-03-15");
        assert_eq!(shown(1.0, 70), "25.4 mm");
        assert_eq!(shown(0.5, 33), "50%");
        assert_eq!(shown(39_370.078_740_157_48, 72), "1 km");
        assert_eq!(shown(63_360.0, 68), "1 mi");
        assert_eq!(shown(1.0 / 24.0, 45), "1 eh.");
    }

    #[test]
    fn damaged_files_end_in_an_error_or_a_drawing() {
        let mut b = b"Visio (TM) Drawing\r\n".to_vec();
        b.resize(0x36, 0);
        b[0x1a] = 11;
        // A trailer that points at itself, packed.
        for (at, v) in [(0x24, 0x14u32), (0x2c, 0x24), (0x30, 18)] {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        for format in [0x50u16, 0x52, 0xd0, 0xd2, 0x40] {
            b[0x34..0x36].copy_from_slice(&format.to_le_bytes());
            let book = read(&b).expect("read");
            assert!(book.pages.is_empty());
        }
        b[0x1a] = 5;
        assert!(read(&b).is_err_and(|e| e.contains('5')));
    }
}
