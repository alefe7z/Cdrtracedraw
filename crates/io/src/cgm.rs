//! CGM import: the binary encoding of the Computer Graphics Metafile
//! (ISO 8632-3), as technical drawings use it: the first picture's lines,
//! polygons, circles, ellipses and their arcs, Bézier curves, figures and
//! texts with their colours. Cell arrays (bitmaps) are skipped with a
//! warning.

pub use crate::plt::Imported;

use tracedraw_core::document::{ParagraphStyle, Shape, ShapeKind, TextAlign, TextSpan};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Size, Vec2};
use tracedraw_core::id::IdSource;
use tracedraw_core::style::Stroke;
use tracedraw_core::{Color, Fill};

const MOST_SHAPES: usize = 1_000_000;
/// The longest side of a picture that gives no scale, mm.
const LONG_SIDE: f64 = 200.0;

/// True when the bytes begin as a binary metafile does (Begin Metafile).
pub fn is_cgm(b: &[u8]) -> bool {
    b.len() > 4 && b[0] == 0 && b[1] & 0xE0 == 0x20
}

#[derive(Clone, Copy)]
enum Real {
    F32,
    F64,
    X32,
    X64,
}

/// How a width is given.
#[derive(Clone, Copy, PartialEq)]
enum Wide {
    Vdc,
    Scaled,
    Fraction,
    Mm,
}

impl Wide {
    fn new(v: i64) -> Wide {
        match v {
            0 => Wide::Vdc,
            2 => Wide::Fraction,
            3 => Wide::Mm,
            _ => Wide::Scaled,
        }
    }
}

#[derive(Clone)]
struct State {
    int: u32,
    index: u32,
    color: u32,
    color_index: u32,
    real: Real,
    vdc_real: bool,
    vdc_int: u32,
    vdc_form: Real,
    direct: bool,
    low: [f64; 3],
    high: [f64; 3],
    table: Vec<[u8; 3]>,
    extent: Option<Rect>,
    /// The corners as given: a drawing may run downwards.
    corners: (Point, Point),
    /// mm for a unit, when the picture gives it.
    metric: Option<f64>,
    line_mode: Wide,
    edge_mode: Wide,
    line_type: i64,
    line_width: f64,
    line_color: [u8; 3],
    edge_on: bool,
    edge_type: i64,
    edge_width: f64,
    edge_color: [u8; 3],
    interior: i64,
    fill_color: [u8; 3],
    text_color: [u8; 3],
    char_height: Option<f64>,
    up: Vec2,
    base: Vec2,
    align: i64,
    vertical: i64,
    font: usize,
    fonts: Vec<String>,
}

impl State {
    fn new() -> State {
        let mut table = vec![
            [255, 255, 255],
            [0, 0, 0],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 255, 0],
            [255, 0, 255],
            [0, 255, 255],
        ];
        table.resize(256, [0, 0, 0]);
        State {
            int: 2,
            index: 2,
            color: 1,
            color_index: 1,
            real: Real::X32,
            vdc_real: false,
            vdc_int: 2,
            vdc_form: Real::X32,
            direct: false,
            low: [0.0; 3],
            high: [255.0; 3],
            table,
            extent: None,
            corners: (Point::ZERO, Point::new(32767.0, 32767.0)),
            metric: None,
            line_mode: Wide::Scaled,
            edge_mode: Wide::Scaled,
            line_type: 1,
            line_width: 1.0,
            line_color: [0; 3],
            edge_on: false,
            edge_type: 1,
            edge_width: 1.0,
            edge_color: [0; 3],
            interior: 0,
            fill_color: [0; 3],
            text_color: [0; 3],
            char_height: None,
            up: Vec2::new(0.0, 1.0),
            base: Vec2::new(1.0, 0.0),
            align: 0,
            vertical: 0,
            font: 1,
            fonts: Vec::new(),
        }
    }
}

/// The parameters of one element.
struct Args<'a> {
    b: &'a [u8],
    at: usize,
}

impl Args<'_> {
    fn uint(&mut self, bytes: u32) -> Option<u64> {
        let n = bytes as usize;
        let s = self.b.get(self.at..self.at + n)?;
        self.at += n;
        Some(s.iter().fold(0, |a, b| a << 8 | u64::from(*b)))
    }
    fn int(&mut self, bytes: u32) -> Option<i64> {
        let v = self.uint(bytes)?;
        let gone = 64 - 8 * bytes.clamp(1, 8);
        Some(((v << gone) as i64) >> gone)
    }
    fn real(&mut self, r: Real) -> Option<f64> {
        let v = match r {
            Real::F32 => f64::from(f32::from_bits(self.uint(4)? as u32)),
            Real::F64 => f64::from_bits(self.uint(8)?),
            Real::X32 => {
                let whole = self.int(2)? as f64;
                whole + self.uint(2)? as f64 / 65536.0
            }
            Real::X64 => {
                let whole = self.int(4)? as f64;
                whole + self.uint(4)? as f64 / 4_294_967_296.0
            }
        };
        v.is_finite().then_some(v)
    }
    fn word(&mut self) -> Option<i64> {
        self.int(2)
    }
    fn vdc(&mut self, s: &State) -> Option<f64> {
        if s.vdc_real {
            self.real(s.vdc_form)
        } else {
            self.int(s.vdc_int).map(|v| v as f64)
        }
    }
    fn point(&mut self, s: &State) -> Option<Point> {
        Some(Point::new(self.vdc(s)?, self.vdc(s)?))
    }
    fn points(&mut self, s: &State) -> Vec<Point> {
        std::iter::from_fn(|| self.point(s)).collect()
    }
    fn direct(&mut self, s: &State) -> Option<[u8; 3]> {
        let mut c = [0; 3];
        for (i, c) in c.iter_mut().enumerate() {
            let v = self.uint(s.color)? as f64;
            let span = (s.high[i] - s.low[i]).max(1.0);
            *c = ((v - s.low[i]) / span * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        Some(c)
    }
    fn color(&mut self, s: &State) -> Option<[u8; 3]> {
        if s.direct {
            return self.direct(s);
        }
        let i = self.uint(s.color_index)? as usize;
        Some(s.table.get(i).copied().unwrap_or([0; 3]))
    }
    fn width(&mut self, s: &State, mode: Wide) -> Option<f64> {
        match mode {
            Wide::Vdc => self.vdc(s),
            _ => self.real(s.real),
        }
    }
    fn string(&mut self) -> Option<String> {
        let mut n = self.uint(1)? as usize;
        let mut bytes = Vec::new();
        if n == 255 {
            loop {
                let w = self.uint(2)? as usize;
                n = w & 0x7FFF;
                let end = (self.at + n).min(self.b.len());
                bytes.extend_from_slice(&self.b[self.at..end]);
                self.at = end;
                if w & 0x8000 == 0 {
                    break;
                }
            }
        } else {
            let end = (self.at + n).min(self.b.len());
            bytes.extend_from_slice(&self.b[self.at..end]);
            self.at = end;
        }
        let text = match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(e) => e.into_bytes().iter().map(|b| char::from(*b)).collect(),
        };
        Some(text.chars().filter(|c| !c.is_control() || *c == '\n').collect())
    }
}

fn real_form(a: &mut Args, s: &State) -> Option<Real> {
    let form = a.word()?;
    let (x, _) = (a.int(s.int)?, a.int(s.int)?);
    Some(match (form, x) {
        (0, x) if x > 9 => Real::F64,
        (0, _) => Real::F32,
        (_, x) if x > 16 => Real::X64,
        _ => Real::X32,
    })
}

/// The ellipse of half axes `p` and `q` about `c`, from `t0` on for
/// `sweep` radians.
fn arc(c: Point, p: Vec2, q: Vec2, t0: f64, sweep: f64, path: &mut BezPath) {
    let n = (sweep.abs() / std::f64::consts::FRAC_PI_2 - 1e-9).ceil().max(1.0);
    let d = sweep / n;
    let k = 4.0 / 3.0 * (d / 4.0).tan();
    let at = |t: f64| c + p * t.cos() + q * t.sin();
    let way = |t: f64| q * t.cos() - p * t.sin();
    if path.elements().is_empty() {
        path.move_to(at(t0));
    } else {
        path.line_to(at(t0));
    }
    for i in 0..n as usize {
        let (a, b) = (t0 + d * i as f64, t0 + d * (i + 1) as f64);
        path.curve_to(at(a) + way(a) * k, at(b) - way(b) * k, at(b));
    }
}

fn angle(p: Vec2, q: Vec2, d: Vec2) -> f64 {
    let det = p.cross(q);
    if det.abs() < 1e-12 {
        return 0.0;
    }
    (p.cross(d) / det).atan2(d.cross(q) / det)
}

fn sweep(t0: f64, t1: f64) -> f64 {
    let d = (t1 - t0).rem_euclid(std::f64::consts::TAU);
    if d < 1e-9 {
        std::f64::consts::TAU
    } else {
        d
    }
}

struct Reader<'a> {
    s: State,
    ids: &'a mut IdSource,
    shapes: Vec<Shape>,
    warnings: Vec<String>,
    /// The curve of the figure being put together.
    figure: Option<BezPath>,
    text_open: bool,
}

impl Reader<'_> {
    /// Units to page mm, and mm for a unit.
    fn page(&self) -> (Affine, f64) {
        let (a, b) = self.s.corners;
        let (w, h) = ((b.x - a.x).abs().max(1e-9), (b.y - a.y).abs().max(1e-9));
        let k = self.s.metric.unwrap_or(LONG_SIDE / w.max(h));
        let sx = if b.x < a.x { -k } else { k };
        let sy = if b.y < a.y { -k } else { k };
        (Affine::new([sx, 0.0, 0.0, sy, -a.x * sx, -a.y * sy]), k)
    }

    fn stroke(&self, edge: bool) -> Stroke {
        let s = &self.s;
        let (mode, width, color, kind) = if edge {
            (s.edge_mode, s.edge_width, s.edge_color, s.edge_type)
        } else {
            (s.line_mode, s.line_width, s.line_color, s.line_type)
        };
        let k = self.page().1;
        let long = s.corners.1 - s.corners.0;
        let long = long.x.abs().max(long.y.abs()) * k;
        let width = match mode {
            Wide::Vdc => width * k,
            // The nominal width: a thousandth of the longest side.
            Wide::Scaled | Wide::Fraction => width * long / 1000.0,
            Wide::Mm => width,
        };
        Stroke {
            width: width.clamp(0.0, 1000.0),
            color: Color::rgb8(color[0], color[1], color[2]),
            dash: match kind {
                2 => vec![6.0, 3.0],
                3 => vec![1.0, 2.0],
                4 => vec![6.0, 2.0, 1.0, 2.0],
                5 => vec![6.0, 2.0, 1.0, 2.0, 1.0, 2.0],
                _ => Vec::new(),
            },
            ..Default::default()
        }
    }

    fn push(&mut self, path: BezPath, closed: bool, fill: Fill, stroke: Option<Stroke>) {
        if self.shapes.len() >= MOST_SHAPES || path.elements().len() < 2 {
            return;
        }
        let path = self.page().0 * path;
        if !path.is_finite() {
            return;
        }
        let mut s = Shape::new(self.ids.shape(), ShapeKind::Path { path, closed });
        s.fill = fill;
        s.stroke = stroke;
        self.shapes.push(s);
    }

    fn line(&mut self, path: BezPath) {
        if let Some(f) = &mut self.figure {
            f.extend(path.elements().iter().copied());
            return;
        }
        let stroke = self.stroke(false);
        self.push(path, false, Fill::None, Some(stroke));
    }

    fn area(&mut self, path: BezPath) {
        if let Some(f) = &mut self.figure {
            f.extend(path.elements().iter().copied());
            return;
        }
        let c = self.s.fill_color;
        let c = Color::rgb8(c[0], c[1], c[2]);
        let edge = self.s.edge_on.then(|| self.stroke(true));
        let (fill, stroke) = match self.s.interior {
            // Hollow: its bounds drawn in the fill colour.
            0 => (
                Fill::None,
                edge.or_else(|| {
                    Some(Stroke {
                        color: c,
                        ..self.stroke(true)
                    })
                }),
            ),
            4 => (Fill::None, edge),
            _ => (Fill::Solid(c), edge),
        };
        if fill != Fill::None || stroke.is_some() {
            self.push(path, true, fill, stroke);
        }
    }

    fn text(&mut self, at: Point, text: String, last: bool) {
        self.text_open = !last;
        let (t, k) = self.page();
        let h = self.s.corners.1 - self.s.corners.0;
        let height = self.s.char_height.unwrap_or(h.x.abs().max(h.y.abs()) / 100.0) * k;
        if text.trim().is_empty() || !(height > 1e-6) || self.shapes.len() >= MOST_SHAPES {
            return;
        }
        // A capital is about 0.72 of the type size.
        let size = (height / 0.72 / 25.4 * 72.0).clamp(0.1, 10_000.0);
        let family = self
            .s
            .fonts
            .get(self.s.font.saturating_sub(1))
            .map_or("Arial", |f| f.split(['_', ':']).next().unwrap_or("Arial"));
        let family = match family.to_ascii_lowercase().as_str() {
            "" | "helvetica" => "Arial",
            "times" | "times-roman" | "times roman" => "Times New Roman",
            "courier" => "Courier New",
            _ => family,
        };
        let c = self.s.text_color;
        let mut s = Shape::new(
            self.ids.shape(),
            ShapeKind::Text {
                spans: vec![TextSpan::new(text, family.to_string(), size)],
                origin: Point::ZERO,
                frame: None,
                align: match self.s.align {
                    2 => TextAlign::Center,
                    3 => TextAlign::Right,
                    _ => TextAlign::Left,
                },
                para: ParagraphStyle::default(),
                on_path: None,
            },
        );
        s.fill = Fill::Solid(Color::rgb8(c[0], c[1], c[2]));
        s.stroke = None;
        let base = Vec2::new(
            self.s.base.x * t.as_coeffs()[0],
            self.s.base.y * t.as_coeffs()[3],
        );
        let down = match self.s.vertical {
            1 | 2 => height,
            3 => height / 2.0,
            _ => 0.0,
        };
        s.transform = Affine::translate((t * at).to_vec2())
            * Affine::rotate(base.y.atan2(base.x))
            * Affine::translate((0.0, -down));
        self.shapes.push(s);
    }

    /// One element; `None` when it is cut short.
    fn element(&mut self, class: u8, id: u8, b: &[u8]) -> Option<()> {
        let mut a = Args { b, at: 0 };
        let a = &mut a;
        match (class, id) {
            (0, 8) => self.figure = Some(BezPath::new()),
            (0, 9) => {
                if let Some(mut p) = self.figure.take() {
                    p.close_path();
                    self.area(joined(&p));
                }
            }
            (1, 3) => {
                self.s.vdc_real = a.word()? == 1;
                if self.s.extent.is_none() {
                    let far = if self.s.vdc_real { 1.0 } else { 32767.0 };
                    self.s.corners = (Point::ZERO, Point::new(far, far));
                }
            }
            (1, 4) => self.s.int = bytes(a.int(self.s.int)?)?,
            (1, 5) => self.s.real = real_form(a, &self.s)?,
            (1, 6) => self.s.index = bytes(a.int(self.s.int)?)?,
            (1, 7) => self.s.color = bytes(a.int(self.s.int)?)?,
            (1, 8) => self.s.color_index = bytes(a.int(self.s.int)?)?,
            (1, 10) => {
                let mut v = [0.0; 6];
                for v in &mut v {
                    *v = a.uint(self.s.color)? as f64;
                }
                self.s.low = [v[0], v[1], v[2]];
                self.s.high = [v[3], v[4], v[5]];
            }
            // Defaults: elements inside this one.
            (1, 12) => self.elements(b, false),
            (1, 13) => {
                self.s.fonts.clear();
                while let Some(f) = a.string() {
                    self.s.fonts.push(f);
                }
            }
            (2, 1) => {
                let mode = a.word()?;
                // Always a floating number, whatever the precision set.
                let k = match b.len() - a.at {
                    0..=3 => return None,
                    4..=7 => a.real(Real::F32)?,
                    _ => a.real(Real::F64)?,
                };
                self.s.metric = (mode == 1 && k > 0.0).then_some(k);
            }
            (2, 2) => self.s.direct = a.word()? == 1,
            (2, 3) => self.s.line_mode = Wide::new(a.word()?),
            (2, 5) => self.s.edge_mode = Wide::new(a.word()?),
            (2, 6) => {
                let (p, q) = (a.point(&self.s)?, a.point(&self.s)?);
                if (q.x - p.x).abs() > 1e-9 && (q.y - p.y).abs() > 1e-9 {
                    self.s.corners = (p, q);
                    self.s.extent = Some(Rect::from_points(p, q));
                }
            }
            (3, 1) => self.s.vdc_int = bytes(a.int(self.s.int)?)?,
            (3, 2) => self.s.vdc_form = real_form(a, &self.s)?,
            (4, 1) => {
                let pts = a.points(&self.s);
                self.line(through(&pts, false));
            }
            (4, 2) => {
                let mut p = BezPath::new();
                for w in a.points(&self.s).chunks_exact(2) {
                    p.move_to(w[0]);
                    p.line_to(w[1]);
                }
                self.line(p);
            }
            (4, 4) | (4, 5) => {
                if id == 5 {
                    let _ = (a.vdc(&self.s)?, a.vdc(&self.s)?);
                }
                let at = a.point(&self.s)?;
                let last = a.word()? == 1;
                let text = a.string()?;
                self.text(at, text, last);
            }
            (4, 6) => {
                let last = a.word()? == 1;
                let more = a.string()?;
                if self.text_open {
                    if let Some(ShapeKind::Text { spans, .. }) =
                        self.shapes.last_mut().map(|s| &mut s.kind)
                    {
                        if let Some(s) = spans.last_mut() {
                            s.text.push_str(&more);
                        }
                    }
                }
                self.text_open = !last;
            }
            (4, 7) => {
                let pts = a.points(&self.s);
                self.area(through(&pts, true));
            }
            (4, 8) => {
                let mut p = BezPath::new();
                let mut open = false;
                while let Some(q) = a.point(&self.s) {
                    let flag = a.word()?;
                    if open {
                        p.line_to(q);
                    } else {
                        p.move_to(q);
                    }
                    open = flag < 2;
                    if !open {
                        p.close_path();
                    }
                }
                if open {
                    p.close_path();
                }
                self.area(p);
            }
            (4, 9) => self.warnings.push("a bitmap was left out".into()),
            (4, 11) => {
                let r = Rect::from_points(a.point(&self.s)?, a.point(&self.s)?);
                self.area(kurbo::Shape::to_path(&r, 0.1));
            }
            (4, 12) => {
                let c = a.point(&self.s)?;
                let r = a.vdc(&self.s)?.abs();
                let mut p = BezPath::new();
                arc(c, Vec2::new(r, 0.0), Vec2::new(0.0, r), 0.0, std::f64::consts::TAU, &mut p);
                p.close_path();
                self.area(p);
            }
            (4, 13) | (4, 14) => {
                let (p0, p1, p2) = (a.point(&self.s)?, a.point(&self.s)?, a.point(&self.s)?);
                let mut p = BezPath::new();
                let mut centre = None;
                if let Some(c) = centre_of(p0, p1, p2) {
                    centre = Some(c);
                    let r = (p0 - c).hypot();
                    let (x, y) = (Vec2::new(r, 0.0), Vec2::new(0.0, r));
                    let t = [p0, p1, p2].map(|q| (q - c).atan2());
                    let mut s = sweep(t[0], t[2]);
                    if sweep(t[0], t[1]) > s {
                        s -= std::f64::consts::TAU;
                    }
                    arc(c, x, y, t[0], s, &mut p);
                } else {
                    p = through(&[p0, p1, p2], false);
                }
                if id == 13 {
                    self.line(p);
                } else {
                    if let (0, Some(c)) = (a.word()?, centre) {
                        p.line_to(c);
                    }
                    p.close_path();
                    self.area(p);
                }
            }
            (4, 15..=19) => {
                let c = a.point(&self.s)?;
                let circle = id <= 16;
                let (mut p, mut q) = (Vec2::ZERO, Vec2::ZERO);
                if !circle {
                    p = a.point(&self.s)? - c;
                    q = a.point(&self.s)? - c;
                }
                let mut path = BezPath::new();
                if id == 17 {
                    arc(c, p, q, 0.0, std::f64::consts::TAU, &mut path);
                    path.close_path();
                    self.area(path);
                    return Some(());
                }
                let from = a.point(&self.s)?.to_vec2();
                let to = a.point(&self.s)?.to_vec2();
                if circle {
                    let r = a.vdc(&self.s)?.abs();
                    (p, q) = (Vec2::new(r, 0.0), Vec2::new(0.0, r));
                }
                let t0 = angle(p, q, from);
                arc(c, p, q, t0, sweep(t0, angle(p, q, to)), &mut path);
                if matches!(id, 15 | 18) {
                    self.line(path);
                } else {
                    if a.word()? == 0 {
                        path.line_to(c);
                    }
                    path.close_path();
                    self.area(path);
                }
            }
            (4, 26) => {
                let joined = a.int(self.s.index)? == 2;
                let pts = a.points(&self.s);
                let mut p = BezPath::new();
                if joined {
                    p.move_to(*pts.first()?);
                    for w in pts[1..].chunks_exact(3) {
                        p.curve_to(w[0], w[1], w[2]);
                    }
                } else {
                    for w in pts.chunks_exact(4) {
                        p.move_to(w[0]);
                        p.curve_to(w[1], w[2], w[3]);
                    }
                }
                self.line(p);
            }
            (5, 2) => self.s.line_type = a.int(self.s.index)?,
            (5, 3) => self.s.line_width = a.width(&self.s, self.s.line_mode)?,
            (5, 4) => self.s.line_color = a.color(&self.s)?,
            (5, 10) => self.s.font = a.int(self.s.index)?.max(1) as usize,
            (5, 14) => self.s.text_color = a.color(&self.s)?,
            (5, 15) => self.s.char_height = Some(a.vdc(&self.s)?.abs()),
            (5, 16) => {
                self.s.up = a.point(&self.s)?.to_vec2();
                self.s.base = a.point(&self.s)?.to_vec2();
            }
            (5, 18) => {
                self.s.align = a.word()?;
                self.s.vertical = a.word()?;
            }
            (5, 22) => self.s.interior = a.word()?,
            (5, 23) => self.s.fill_color = a.color(&self.s)?,
            (5, 27) => self.s.edge_type = a.int(self.s.index)?,
            (5, 28) => self.s.edge_width = a.width(&self.s, self.s.edge_mode)?,
            (5, 29) => self.s.edge_color = a.color(&self.s)?,
            (5, 30) => self.s.edge_on = a.word()? == 1,
            (5, 34) => {
                let mut i = a.uint(self.s.color_index)? as usize;
                while let Some(c) = a.direct(&self.s) {
                    if i < 65536 {
                        if self.s.table.len() <= i {
                            self.s.table.resize(i + 1, [0; 3]);
                        }
                        self.s.table[i] = c;
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        Some(())
    }

    fn elements(&mut self, b: &[u8], outer: bool) {
        let mut at = 0;
        let mut start = None;
        while let Some(h) = b.get(at..at + 2) {
            let h = u16::from_be_bytes([h[0], h[1]]);
            at += 2;
            let (class, id) = ((h >> 12) as u8, (h >> 5 & 0x7F) as u8);
            let mut whole = Vec::new();
            let mut n = (h & 31) as usize;
            let data: &[u8] = if n == 31 {
                loop {
                    let Some(w) = b.get(at..at + 2) else { return };
                    let w = u16::from_be_bytes([w[0], w[1]]);
                    at += 2;
                    n = (w & 0x7FFF) as usize;
                    let end = (at + n).min(b.len());
                    whole.extend_from_slice(&b[at..end]);
                    at = end + (n & 1);
                    if w & 0x8000 == 0 {
                        break;
                    }
                }
                &whole
            } else {
                let end = (at + n).min(b.len());
                let d = &b[at..end];
                at = end + (n & 1);
                d
            };
            if outer {
                match (class, id) {
                    // Begin Picture: from the metafile's defaults.
                    (0, 3) => start = Some(()),
                    (0, 5) if start.is_some() => return,
                    (0, 2) => return,
                    _ => {}
                }
            } else if class == 1 && id == 12 {
                continue;
            }
            let _ = self.element(class, id, data);
        }
    }
}

/// The pieces of a figure in a row: a piece that begins where the last
/// one ended goes on from it.
fn joined(p: &BezPath) -> BezPath {
    use tracedraw_core::geometry::PathEl;
    let mut out = BezPath::new();
    let mut last: Option<Point> = None;
    for e in p.elements() {
        match (e, last) {
            (PathEl::MoveTo(q), Some(l)) if (*q - l).hypot() < 1e-6 => continue,
            (PathEl::MoveTo(_), Some(_)) => out.close_path(),
            _ => {}
        }
        out.push(*e);
        last = e.end_point();
    }
    out
}

fn bytes(bits: i64) -> Option<u32> {
    matches!(bits, 8 | 16 | 24 | 32).then_some((bits / 8) as u32)
}

fn through(pts: &[Point], close: bool) -> BezPath {
    let mut p = BezPath::new();
    let Some((first, rest)) = pts.split_first() else {
        return p;
    };
    p.move_to(*first);
    rest.iter().for_each(|q| p.line_to(*q));
    if close {
        p.close_path();
    }
    p
}

fn centre_of(a: Point, b: Point, c: Point) -> Option<Point> {
    let (u, v) = (b - a, c - a);
    let d = 2.0 * u.cross(v);
    if d.abs() < 1e-9 * (u.hypot2() + v.hypot2()).max(1e-12) {
        return None;
    }
    let (uu, vv) = (u.hypot2(), v.hypot2());
    Some(a + Vec2::new(v.y * uu - u.y * vv, u.x * vv - v.x * uu) / d)
}

/// Read a binary CGM file's first picture.
pub fn parse(b: &[u8], ids: &mut IdSource) -> Result<Imported, String> {
    if !is_cgm(b) {
        let head = String::from_utf8_lossy(&b[..b.len().min(64)]).to_ascii_uppercase();
        return Err(if head.trim_start().starts_with("BEGMF") {
            "a clear text CGM file; only the binary kind is read".into()
        } else {
            "not a CGM file".into()
        });
    }
    let mut r = Reader {
        s: State::new(),
        ids,
        shapes: Vec::new(),
        warnings: Vec::new(),
        figure: None,
        text_open: false,
    };
    r.elements(b, true);
    if r.shapes.is_empty() {
        return Err("nothing drawn in the file".into());
    }
    let k = r.page().1;
    let d = r.s.corners.1 - r.s.corners.0;
    r.warnings.dedup();
    Ok(Imported {
        size: Size::new((d.x.abs() * k).clamp(1.0, 50_000.0), (d.y.abs() * k).clamp(1.0, 50_000.0)),
        shapes: r.shapes,
        warnings: r.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(out: &mut Vec<u8>, class: u16, id: u16, words: &[i16]) {
        let n = words.len() * 2;
        if n < 31 {
            out.extend((class << 12 | id << 5 | n as u16).to_be_bytes());
        } else {
            out.extend((class << 12 | id << 5 | 31).to_be_bytes());
            out.extend((n as u16).to_be_bytes());
        }
        words.iter().for_each(|w| out.extend(w.to_be_bytes()));
    }

    fn file(body: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut f = Vec::new();
        el(&mut f, 0, 1, &[0x0141]);
        el(&mut f, 0, 3, &[0x0141]);
        el(&mut f, 2, 2, &[0]);
        el(&mut f, 2, 6, &[0, 0, 1000, 500]);
        el(&mut f, 0, 4, &[]);
        body(&mut f);
        el(&mut f, 0, 5, &[]);
        el(&mut f, 0, 2, &[]);
        f
    }

    #[test]
    fn lines_areas_and_arcs() {
        let f = file(|f| {
            el(f, 5, 4, &[0x0200]); // line colour 2, padded
            el(f, 4, 1, &[0, 0, 1000, 500]);
            el(f, 5, 22, &[1]);
            el(f, 5, 23, &[0x0400]);
            el(f, 4, 12, &[500, 250, 100]);
            el(f, 4, 15, &[500, 250, 1, 0, 0, 1, 100]);
            el(f, 4, 16, &[500, 250, 1, 0, 0, 1, 100, 0]);
            el(f, 4, 17, &[500, 250, 700, 250, 500, 300]);
            el(f, 4, 26, &[2, 0, 0, 100, 0, 200, 100, 200, 200, 200, 300, 300, 300, 300, 400]);
        });
        let i = parse(&f, &mut IdSource::default()).unwrap();
        assert_eq!(i.shapes.len(), 6);
        assert!((i.size.width - 200.0).abs() < 1e-9 && (i.size.height - 100.0).abs() < 1e-9);
        assert_eq!(i.shapes[0].stroke.as_ref().unwrap().color, Color::rgb8(255, 0, 0));
        assert_eq!(i.shapes[1].fill, Fill::Solid(Color::rgb8(0, 0, 255)));
        let b = i.shapes[1].bounds();
        assert!((b.width() - 40.0).abs() < 0.1 && (b.center().x - 100.0).abs() < 0.1);
        // A quarter, from the right to the top.
        let q = i.shapes[2].bounds();
        assert!((q.x0 - 100.0).abs() < 0.3 && (q.y0 - 50.0).abs() < 0.3, "{q:?}");
        assert!((i.shapes[4].bounds().width() - 80.0).abs() < 0.1);
    }

    #[test]
    fn a_figure_is_one_closed_curve() {
        let f = file(|f| {
            el(f, 5, 22, &[1]);
            el(f, 0, 8, &[]);
            el(f, 4, 1, &[0, 0, 100, 0]);
            el(f, 4, 1, &[100, 0, 100, 100]);
            el(f, 0, 9, &[]);
        });
        let i = parse(&f, &mut IdSource::default()).unwrap();
        assert_eq!(i.shapes.len(), 1);
        assert!(matches!(&i.shapes[0].kind, ShapeKind::Path { closed: true, path } if path.elements().len() == 4));
    }

    #[test]
    fn a_drawing_that_runs_down_is_turned_up() {
        let mut f = Vec::new();
        el(&mut f, 0, 1, &[0x0141]);
        el(&mut f, 0, 3, &[0x0141]);
        el(&mut f, 2, 6, &[0, 500, 1000, 0]);
        el(&mut f, 4, 1, &[0, 0, 1000, 100]);
        let i = parse(&f, &mut IdSource::default()).unwrap();
        assert!((i.shapes[0].bounds().y1 - 100.0).abs() < 0.5);
    }

    #[test]
    fn broken_files_never_stop_the_program() {
        let good = file(|f| {
            el(f, 4, 1, &[0, 0, 1000, 500]);
            el(f, 4, 4, &[5, 5, 1, 0x0341, 0x4243]);
        });
        for cut in 0..good.len() {
            let _ = parse(&good[..cut], &mut IdSource::default());
        }
        let mut seed = 1u32;
        for _ in 0..3000 {
            let mut f = good.clone();
            for _ in 0..4 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = 4 + seed as usize / 7 % (f.len() - 4);
                f[at] = (seed >> 24) as u8;
            }
            let _ = parse(&f, &mut IdSource::default());
        }
        assert!(parse(b"BEGMF 'a';", &mut IdSource::default()).unwrap_err().contains("clear"));
    }
}
