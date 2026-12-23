//! The page written as an OpenDocument drawing (`.odg`), a POV-Ray scene
//! (`.pov`, every object a thin solid) and PSTricks for LaTeX (`.tex`),
//! from the steps of [`crate::flat`]. None of the three cuts a drawing to
//! a clip as this program does: the curves are cut here. Pictures go into
//! the OpenDocument file only.

use std::fmt::Write as _;
use std::io::Write as _;

use kurbo::Shape as _;
use tracedraw_core::geometry::{Affine, BezPath, PathEl, Point, Rect, Vec2};
use tracedraw_core::shaping::{nonzero_as_even_odd, onto_sources, overlay, Op};
use tracedraw_core::Document;

use crate::flat::{data, page_steps, Line, Paint, Spread, Step, Stop};

/// One thing to draw, whole: areas are filled even-odd.
enum Piece {
    Curve { path: BezPath, fill: Option<Paint>, line: Option<Line> },
    Picture { at: Affine, w: f64, h: f64, mime: &'static str, bytes: std::sync::Arc<Vec<u8>> },
}

fn faded(p: &Paint, k: f64) -> Paint {
    let mut p = p.clone();
    match &mut p {
        Paint::Solid(_, a) => *a *= k,
        Paint::Linear(_, _, _, s, _) | Paint::Radial(_, _, _, _, s, _) => {
            s.iter_mut().for_each(|s| s.alpha *= k);
        }
    }
    p
}

/// What a line covers.
fn inked(path: &BezPath, l: &Line) -> BezPath {
    let cap = match l.cap {
        usvg::LineCap::Butt => kurbo::Cap::Butt,
        usvg::LineCap::Round => kurbo::Cap::Round,
        usvg::LineCap::Square => kurbo::Cap::Square,
    };
    let join = match l.join {
        usvg::LineJoin::Round => kurbo::Join::Round,
        usvg::LineJoin::Bevel => kurbo::Join::Bevel,
        _ => kurbo::Join::Miter,
    };
    let mut s = kurbo::Stroke::new(l.width).with_caps(cap).with_join(join).with_miter_limit(l.miter.max(1.0));
    if l.dash.iter().sum::<f64>() > 1e-6 {
        s = s.with_dashes(l.offset, l.dash.iter().copied());
    }
    nonzero_as_even_odd(&kurbo::stroke(path.iter(), &s, &kurbo::StrokeOpts::default(), 0.02))
}

/// The steps without groups: their opacity on each object, their clips
/// cut out of the curves; every line an area when `inked_lines`.
fn pieces(steps: &[Step], alpha: f64, clip: Option<&BezPath>, inked_lines: bool, out: &mut Vec<Piece>) {
    let cut = |p: &BezPath| match clip {
        Some(c) => onto_sources(&overlay(p, c, Op::Intersect), &[p, c]),
        None => p.clone(),
    };
    for s in steps {
        match s {
            Step::Group { alpha: a, clip: inner, steps, .. } => {
                let inner = inner.as_ref().map(|(p, even)| {
                    let p = if *even { p.clone() } else { nonzero_as_even_odd(p) };
                    cut(&p)
                });
                pieces(steps, alpha * a, inner.as_ref().or(clip), inked_lines, out);
            }
            Step::Curve { path, fill, line } => {
                let apart = clip.is_some() || inked_lines;
                let area = fill.as_ref().map(|(f, even)| {
                    // One curve that does not cross itself reads the same.
                    let same = *even || path.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count() < 2;
                    let p = if same { path.clone() } else { nonzero_as_even_odd(path) };
                    (cut(&p), faded(f, alpha))
                });
                let mut line = line.as_ref().filter(|l| l.width > 0.0).cloned();
                if let Some(l) = &mut line {
                    l.paint = faded(&l.paint, alpha);
                }
                if !apart {
                    let turns = area.as_ref().is_some_and(|a| a.0 != *path);
                    match (area, line) {
                        (Some((p, f)), l) if l.is_none() || turns => {
                            out.push(Piece::Curve { path: p, fill: Some(f), line: None });
                            if let Some(l) = l {
                                out.push(Piece::Curve { path: path.clone(), fill: None, line: Some(l) });
                            }
                        }
                        (a, l) => out.push(Piece::Curve { path: path.clone(), fill: a.map(|a| a.1), line: l }),
                    }
                    continue;
                }
                if let Some((p, f)) = area.filter(|a| !a.0.is_empty()) {
                    out.push(Piece::Curve { path: p, fill: Some(f), line: None });
                }
                if let Some(l) = line {
                    let p = cut(&inked(path, &l));
                    if !p.is_empty() {
                        out.push(Piece::Curve { path: p, fill: Some(l.paint), line: None });
                    }
                }
            }
            Step::Picture { at, w, h, mime, bytes } => {
                let cropped = clip.and_then(|c| cropped(bytes, *at, *w, *h, c, alpha));
                let (mime, bytes) = match cropped {
                    Some(b) => ("image/png", std::sync::Arc::new(b)),
                    None => (*mime, bytes.clone()),
                };
                out.push(Piece::Picture { at: *at, w: *w, h: *h, mime, bytes });
            }
        }
    }
}

/// A picture with what lies outside `clip` clear, as PNG.
fn cropped(b: &[u8], at: Affine, w: f64, h: f64, clip: &BezPath, alpha: f64) -> Option<Vec<u8>> {
    let mut img = image::load_from_memory(b).ok()?.to_rgba8();
    let (iw, ih) = img.dimensions();
    if at.determinant().abs() < 1e-12 || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let to = Affine::scale_non_uniform(f64::from(iw) / w, f64::from(ih) / h) * at.inverse();
    let mut lines: Vec<(Point, Point)> = Vec::new();
    let mut last = Point::ZERO;
    let mut first = Point::ZERO;
    kurbo::flatten(to * clip, 0.1, |e| match e {
        PathEl::MoveTo(p) => (first, last) = (p, p),
        PathEl::LineTo(p) => {
            lines.push((last, p));
            last = p;
        }
        PathEl::ClosePath => {
            lines.push((last, first));
            last = first;
        }
        _ => {}
    });
    for y in 0..ih {
        let v = f64::from(y) + 0.5;
        let mut x: Vec<f64> = lines
            .iter()
            .filter(|(a, b)| (a.y <= v) != (b.y <= v))
            .map(|(a, b)| a.x + (b.x - a.x) * (v - a.y) / (b.y - a.y))
            .collect();
        x.sort_by(f64::total_cmp);
        for i in 0..iw {
            let u = f64::from(i) + 0.5;
            let inside = x.partition_point(|x| *x < u) % 2 == 1;
            let a = &mut img.get_pixel_mut(i, y).0[3];
            *a = if inside { (f64::from(*a) * alpha).round() as u8 } else { 0 };
        }
    }
    Some(crate::svg::encode_png(iw, ih, img.as_raw())).filter(|p| !p.is_empty())
}

fn mixed(a: &Stop, b: &Stop, at: f64) -> Stop {
    let t = if b.at - a.at > 1e-9 { (at - a.at) / (b.at - a.at) } else { 1.0 };
    let t = t.clamp(0.0, 1.0);
    Stop {
        at,
        color: std::array::from_fn(|i| {
            (f64::from(a.color[i]) + (f64::from(b.color[i]) - f64::from(a.color[i])) * t).round() as u8
        }),
        alpha: a.alpha + (b.alpha - a.alpha) * t,
    }
}

/// The colour of a gradient at `t`.
fn color_at(stops: &[Stop], spread: Spread, t: f64) -> Stop {
    let t = match spread {
        Spread::Pad => t.clamp(0.0, 1.0),
        Spread::Repeat => t.rem_euclid(1.0),
        Spread::Reflect => 1.0 - (t.rem_euclid(2.0) - 1.0).abs(),
    };
    let i = stops.partition_point(|s| s.at <= t);
    match (i.checked_sub(1).and_then(|i| stops.get(i)), stops.get(i)) {
        (Some(a), Some(b)) => mixed(a, b, t),
        (Some(a), None) | (None, Some(a)) => Stop { at: t, ..*a },
        (None, None) => Stop { at: t, color: [0; 3], alpha: 0.0 },
    }
}

/// The stops between `from` and `to` of the gradient, those two moved to
/// 0 and 1.
fn between(stops: &[Stop], spread: Spread, from: f64, to: f64) -> Vec<Stop> {
    let mut at: Vec<f64> = vec![from, to];
    let turns = if spread == Spread::Pad { 0..=0 } else { (from.floor() as i32).max(-40)..=(to.ceil() as i32).min(40) };
    for k in turns {
        for s in stops {
            let back = spread == Spread::Reflect && k.rem_euclid(2) == 1;
            let v = f64::from(k) + if back { 1.0 - s.at } else { s.at };
            // Both colours of an edge.
            at.extend([v - 1e-6, v + 1e-6].into_iter().filter(|v| *v > from && *v < to));
        }
    }
    at.sort_by(f64::total_cmp);
    let wide = (to - from).max(1e-9);
    let mut out: Vec<Stop> = Vec::new();
    for v in at {
        let s = Stop { at: ((v - from) / wide).clamp(0.0, 1.0), ..color_at(stops, spread, v) };
        if out.last().is_none_or(|l| s.at - l.at > 1e-4 || l.color != s.color || (l.alpha - s.alpha).abs() > 1e-3) {
            out.push(s);
        }
    }
    out
}

/// A straight gradient over a box: the direction its colour runs, where
/// along it the box begins and ends, and the stops over that stretch.
fn run(a: Point, b: Point, t: Affine, stops: &[Stop], spread: Spread, over: Rect) -> Option<(Vec2, f64, f64, Vec<Stop>)> {
    if t.determinant().abs() < 1e-12 || (b - a).hypot2() < 1e-12 || !over.is_finite() {
        return None;
    }
    // How far along each page point lies: an even change over the page.
    let back = t.inverse();
    let d = (b - a) / (b - a).hypot2();
    let at = |p: Point| (back * p - a).dot(d);
    let zero = at(Point::ZERO);
    let g = Vec2::new(at(Point::new(1.0, 0.0)) - zero, at(Point::new(0.0, 1.0)) - zero);
    let steep = g.hypot();
    if steep < 1e-12 {
        return None;
    }
    let dir = g / steep;
    let ends = corners(over).map(|p| p.to_vec2().dot(dir));
    let lo = ends.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = ends.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if hi - lo < 1e-9 {
        return None;
    }
    Some((dir, lo, hi, between(stops, spread, zero + lo * steep, zero + hi * steep)))
}

fn corners(r: Rect) -> [Point; 4] {
    [
        Point::new(r.x0, r.y0),
        Point::new(r.x1, r.y0),
        Point::new(r.x1, r.y1),
        Point::new(r.x0, r.y1),
    ]
}

fn n(v: f64) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() { "0".into() } else { s.into() }
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Closed curves only, each run of four points.
fn cubics(path: &BezPath) -> Vec<Vec<[Point; 4]>> {
    let mut out: Vec<Vec<[Point; 4]>> = Vec::new();
    let mut cur: Vec<[Point; 4]> = Vec::new();
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    let straight = |a: Point, b: Point| [a, a.lerp(b, 1.0 / 3.0), a.lerp(b, 2.0 / 3.0), b];
    let mut end = |cur: &mut Vec<[Point; 4]>, start: Point, last: Point| {
        if (last - start).hypot() > 1e-9 && !cur.is_empty() {
            cur.push(straight(last, start));
        }
        if cur.len() > 1 {
            out.push(std::mem::take(cur));
        }
        cur.clear();
    };
    for e in path.elements() {
        match *e {
            PathEl::MoveTo(p) => {
                end(&mut cur, start, last);
                (start, last) = (p, p);
            }
            PathEl::LineTo(p) => {
                if (p - last).hypot() > 1e-9 {
                    cur.push(straight(last, p));
                }
                last = p;
            }
            PathEl::QuadTo(q, p) => {
                cur.push([last, last.lerp(q, 2.0 / 3.0), p.lerp(q, 2.0 / 3.0), p]);
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                cur.push([last, a, b, p]);
                last = p;
            }
            PathEl::ClosePath => {
                end(&mut cur, start, last);
                last = start;
            }
        }
    }
    end(&mut cur, start, last);
    out
}

// ----- OpenDocument ---------------------------------------------------------

/// Page pixels to cm.
const CM: f64 = 2.54 / 96.0;

#[derive(Default)]
struct Odg {
    body: String,
    styles: String,
    shared: String,
    count: usize,
    pictures: Vec<(String, &'static str, std::sync::Arc<Vec<u8>>)>,
}

impl Odg {
    /// Gradient stops as LibreOffice takes more than two of them.
    fn stops(&mut self, list: &[Stop], tag: &str) {
        for s in list {
            let color = if tag == "loext:gradient-stop" {
                format!("loext:color-type=\"rgb\" loext:color-value=\"{}\"", hex(s.color))
            } else {
                let v = (255.0 * (1.0 - s.alpha)).round() as u8;
                format!("loext:color-type=\"rgb\" loext:color-value=\"{}\"", hex([v; 3]))
            };
            let _ = write!(self.shared, "<loext:gradient-stop svg:offset=\"{}\" {color}/>", n(s.at));
        }
    }

    /// The fill's part of a style.
    fn fill(&mut self, p: Option<&Paint>, over: Rect) -> String {
        let (look, list) = match p {
            None => return "draw:fill=\"none\"".into(),
            Some(Paint::Solid(c, a)) => {
                return format!("draw:fill=\"solid\" draw:fill-color=\"{}\" draw:opacity=\"{}%\"", hex(*c), n(a * 100.0));
            }
            Some(Paint::Linear(a, b, t, stops, spread)) => {
                let Some((dir, _, _, list)) = run(*a, *b, *t, stops, *spread, over) else {
                    return self.fill(Some(&flat_color(stops)), over);
                };
                // Turned from top to bottom, against the clock.
                let turn = dir.x.atan2(dir.y).to_degrees().rem_euclid(360.0);
                (format!("draw:style=\"linear\" draw:angle=\"{}deg\"", n(turn)), list)
            }
            Some(Paint::Radial(c, _, r, t, stops, spread)) => {
                let o = *t * *c;
                let r = r * t.determinant().abs().sqrt();
                if r < 1e-9 || over.width() < 1e-9 || over.height() < 1e-9 {
                    return self.fill(Some(&flat_color(stops)), over);
                }
                // The circle round the box is where such a gradient ends;
                // it is written from the outside to the centre.
                let reach = over.width().hypot(over.height()) / 2.0;
                let mut list = between(stops, *spread, 0.0, reach / r);
                list.reverse();
                list.iter_mut().for_each(|s| s.at = 1.0 - s.at);
                let part = |v: f64| n((v * 100.0).clamp(0.0, 100.0));
                (
                    format!(
                        "draw:style=\"radial\" draw:cx=\"{}%\" draw:cy=\"{}%\"",
                        part((o.x - over.x0) / over.width()),
                        part((o.y - over.y0) / over.height())
                    ),
                    list,
                )
            }
        };
        self.count += 1;
        let id = self.count;
        let (first, last) = (list[0], list[list.len() - 1]);
        let _ = write!(
            self.shared,
            "<draw:gradient draw:name=\"g{id}\" {look} draw:start-color=\"{}\" draw:end-color=\"{}\" draw:start-intensity=\"100%\" draw:end-intensity=\"100%\" draw:border=\"0%\">",
            hex(first.color),
            hex(last.color)
        );
        self.stops(&list, "loext:gradient-stop");
        self.shared.push_str("</draw:gradient>\n");
        let mut out = format!("draw:fill=\"gradient\" draw:fill-gradient-name=\"g{id}\" draw:gradient-step-count=\"0\"");
        if list.iter().any(|s| s.alpha < 0.999) {
            let _ = write!(
                self.shared,
                "<draw:opacity draw:name=\"o{id}\" {look} draw:start=\"{}%\" draw:end=\"{}%\" draw:border=\"0%\">",
                n(first.alpha * 100.0),
                n(last.alpha * 100.0)
            );
            for s in &list {
                let _ = write!(
                    self.shared,
                    "<loext:opacity-stop svg:offset=\"{}\" svg:stop-opacity=\"{}\"/>",
                    n(s.at),
                    n(s.alpha)
                );
            }
            self.shared.push_str("</draw:opacity>\n");
            let _ = write!(out, " draw:opacity-name=\"o{id}\"");
        }
        out
    }

    fn line(&mut self, l: Option<&Line>) -> String {
        let Some(l) = l else { return "draw:stroke=\"none\"".into() };
        let (c, a) = match flat_of(&l.paint) {
            Paint::Solid(c, a) => (c, a),
            _ => ([0; 3], 1.0),
        };
        let cap = match l.cap {
            usvg::LineCap::Butt => "butt",
            usvg::LineCap::Round => "round",
            usvg::LineCap::Square => "square",
        };
        let join = match l.join {
            usvg::LineJoin::Round => "round",
            usvg::LineJoin::Bevel => "bevel",
            _ => "miter",
        };
        let mut out = format!(
            "svg:stroke-color=\"{}\" svg:stroke-opacity=\"{}%\" svg:stroke-width=\"{}cm\" svg:stroke-linecap=\"{cap}\" draw:stroke-linejoin=\"{join}\"",
            hex(c),
            n(a * 100.0),
            n(l.width * CM)
        );
        if l.dash.len() >= 2 && l.dash.iter().sum::<f64>() > 1e-6 {
            self.count += 1;
            let id = self.count;
            // Two kinds of dash and one gap is what the format has.
            let d = &l.dash;
            let two = if d.len() >= 4 && (d[0] - d[2]).abs() > 1e-6 {
                format!(" draw:dots2=\"1\" draw:dots2-length=\"{}cm\"", n(d[2] * CM))
            } else {
                String::new()
            };
            let _ = writeln!(
                self.shared,
                "<draw:stroke-dash draw:name=\"d{id}\" draw:style=\"rect\" draw:dots1=\"1\" draw:dots1-length=\"{}cm\"{two} draw:distance=\"{}cm\"/>",
                n(d[0] * CM),
                n(d[1] * CM)
            );
            let _ = write!(out, " draw:stroke=\"dash\" draw:stroke-dash=\"d{id}\"");
        } else {
            out.push_str(" draw:stroke=\"solid\"");
        }
        out
    }

    fn draw(&mut self, list: &[Piece]) {
        for p in list {
            self.count += 1;
            let id = self.count;
            match p {
                Piece::Curve { path, fill, line } => {
                    let b = path.bounding_box();
                    if !b.is_finite() {
                        continue;
                    }
                    let look = format!("{} {}", self.fill(fill.as_ref(), b), self.line(line.as_ref()));
                    let _ = writeln!(
                        self.styles,
                        "<style:style style:name=\"s{id}\" style:family=\"graphic\"><style:graphic-properties {look} svg:fill-rule=\"evenodd\"/></style:style>"
                    );
                    // The curve in thousandths of a cm from its box's corner.
                    let k = CM * 1000.0;
                    let local = Affine::scale(k) * Affine::translate(-b.origin().to_vec2()) * path;
                    let (w, h) = ((b.width() * k).round().max(1.0), (b.height() * k).round().max(1.0));
                    let _ = writeln!(
                        self.body,
                        "<draw:path draw:style-name=\"s{id}\" svg:x=\"{}cm\" svg:y=\"{}cm\" svg:width=\"{}cm\" svg:height=\"{}cm\" svg:viewBox=\"0 0 {w} {h}\" svg:d=\"{}\"/>",
                        n(b.x0 * CM),
                        n(b.y0 * CM),
                        n(w / 1000.0),
                        n(h / 1000.0),
                        data(&local)
                    );
                }
                Piece::Picture { at, w, h, mime, bytes } => {
                    let ext = match *mime {
                        "image/png" => "png",
                        "image/jpeg" => "jpg",
                        "image/gif" => "gif",
                        "image/webp" => "webp",
                        _ => "svg",
                    };
                    let name = format!("Pictures/p{id}.{ext}");
                    let _ = writeln!(
                        self.styles,
                        "<style:style style:name=\"s{id}\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"none\" draw:stroke=\"none\"/></style:style>"
                    );
                    // Size first, then the lean and turn, then the place.
                    let c = at.as_coeffs();
                    let (sx, turn) = (c[0].hypot(c[1]), c[1].atan2(c[0]));
                    let lean = if sx > 1e-12 { (c[0] * c[2] + c[1] * c[3]) / (sx * sx) } else { 0.0 };
                    let sy = if sx > 1e-12 { at.determinant() / sx } else { 0.0 };
                    let mut place = String::new();
                    if sy < 0.0 {
                        let _ = write!(place, "scale (1 -1) ");
                    }
                    if lean.abs() > 1e-6 {
                        let _ = write!(place, "skewX ({}) ", n(-(lean * sx / sy.abs()).atan()));
                    }
                    if turn.abs() > 1e-9 {
                        let _ = write!(place, "rotate ({:.6}) ", -turn);
                    }
                    let _ = writeln!(
                        self.body,
                        "<draw:frame draw:style-name=\"s{id}\" svg:width=\"{}cm\" svg:height=\"{}cm\" draw:transform=\"{place}translate ({}cm {}cm)\"><draw:image xlink:href=\"{name}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>",
                        n(w * sx * CM),
                        n(h * sy.abs() * CM),
                        n(c[4] * CM),
                        n(c[5] * CM)
                    );
                    self.pictures.push((name, mime, bytes.clone()));
                }
            }
        }
    }
}

fn flat_color(stops: &[Stop]) -> Paint {
    let s = color_at(stops, Spread::Pad, 0.5);
    Paint::Solid(s.color, s.alpha)
}

fn flat_of(p: &Paint) -> Paint {
    match p {
        Paint::Linear(_, _, _, s, _) | Paint::Radial(_, _, _, _, s, _) => flat_color(s),
        p => p.clone(),
    }
}

const NAMES: &str = "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" xmlns:loext=\"urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0\" office:version=\"1.3\"";

/// One page as an OpenDocument drawing, for LibreOffice Draw and others.
pub fn page_to_odg(doc: &Document, page_index: usize) -> Result<Vec<u8>, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let mut list = Vec::new();
    pieces(&steps, 1.0, None, false, &mut list);
    let mut o = Odg::default();
    o.draw(&list);
    const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    let content = format!(
        "{XML}<office:document-content {NAMES}><office:automatic-styles>\n{}</office:automatic-styles><office:body><office:drawing><draw:page draw:name=\"page1\" draw:master-page-name=\"Default\">\n{}</draw:page></office:drawing></office:body></office:document-content>\n",
        o.styles, o.body
    );
    let styles = format!(
        "{XML}<office:document-styles {NAMES}><office:styles>\n{}</office:styles><office:automatic-styles><style:page-layout style:name=\"PM0\"><style:page-layout-properties fo:page-width=\"{}cm\" fo:page-height=\"{}cm\" style:print-orientation=\"{}\" fo:margin-top=\"0cm\" fo:margin-bottom=\"0cm\" fo:margin-left=\"0cm\" fo:margin-right=\"0cm\"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Default\" style:page-layout-name=\"PM0\"/></office:master-styles></office:document-styles>\n",
        o.shared,
        n(w * CM),
        n(h * CM),
        if w > h { "landscape" } else { "portrait" }
    );
    const KIND: &str = "application/vnd.oasis.opendocument.graphics";
    let mut listed = format!(
        "{XML}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\">\n<manifest:file-entry manifest:full-path=\"/\" manifest:version=\"1.3\" manifest:media-type=\"{KIND}\"/>\n"
    );
    for (name, kind) in [("content.xml", "text/xml"), ("styles.xml", "text/xml")]
        .into_iter()
        .chain(o.pictures.iter().map(|p| (p.0.as_str(), p.1)))
    {
        let _ = writeln!(
            listed,
            "<manifest:file-entry manifest:full-path=\"{name}\" manifest:media-type=\"{kind}\"/>"
        );
    }
    listed.push_str("</manifest:manifest>\n");
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let packed = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut put = |name: &str, b: &[u8], how| -> Result<(), String> {
        z.start_file(name, how).map_err(|e| e.to_string())?;
        z.write_all(b).map_err(|e| e.to_string())
    };
    // The kind of the file comes first, not packed.
    put("mimetype", KIND.as_bytes(), plain)?;
    put("content.xml", content.as_bytes(), packed)?;
    put("styles.xml", styles.as_bytes(), packed)?;
    for (name, _, b) in &o.pictures {
        put(name, b, plain)?;
    }
    put("META-INF/manifest.xml", listed.as_bytes(), packed)?;
    Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
}

// ----- POV-Ray --------------------------------------------------------------

fn pov_color(s: &Stop) -> String {
    let [r, g, b] = s.color.map(|c| n(f64::from(c) / 255.0));
    format!("srgbt <{r},{g},{b},{}>", n(1.0 - s.alpha))
}

fn pov_pigment(p: &Paint, over: Rect) -> String {
    let map = |list: &[Stop]| {
        // The program mixes light, the drawing mixes screen colours:
        // steps between keep them close.
        let mut fine: Vec<Stop> = Vec::new();
        for s in list {
            if let Some(a) = fine.last().copied() {
                let k = ((s.at - a.at) * 24.0).ceil().max(1.0) as usize;
                fine.extend((1..k).map(|i| mixed(&a, s, a.at + (s.at - a.at) * i as f64 / k as f64)));
            }
            fine.push(*s);
        }
        let list: Vec<String> = fine.iter().map(|s| format!("[{} {}]", n(s.at), pov_color(s))).collect();
        format!("color_map {{ {} }}", list.join(" "))
    };
    match p {
        Paint::Solid(c, a) => pov_color(&Stop { at: 0.0, color: *c, alpha: *a }),
        Paint::Linear(a, b, t, stops, spread) => {
            // A hair wider than the object, so the pattern does not turn
            // over at its edge.
            let wide = over.inflate(0.01 + over.width() * 1e-3, 0.01 + over.height() * 1e-3);
            match run(*a, *b, *t, stops, *spread, wide) {
                Some((dir, lo, hi, list)) => {
                    let turn = (-dir.y).atan2(dir.x).to_degrees();
                    format!(
                        "gradient x {} translate x*{} scale {} rotate y*{}",
                        map(&list),
                        n(lo / (hi - lo)),
                        n(hi - lo),
                        n(-turn)
                    )
                }
                None => pov_pigment(&flat_color(stops), over),
            }
        }
        Paint::Radial(c, _, r, t, stops, spread) => {
            // 1 on the axis, 0 at a radius of 1 and past it.
            let mut list = between(stops, *spread, 0.0, 1.0);
            list.reverse();
            list.iter_mut().for_each(|s| s.at = 1.0 - s.at);
            let k = t.as_coeffs();
            let o = *t * *c;
            // The page's down is the scene's -z.
            format!(
                "cylindrical {} matrix <{},0,{}, 0,1,0, {},0,{}, {},0,{}>",
                map(&list),
                n(k[0] * r),
                n(-k[1] * r),
                n(-k[2] * r),
                n(k[3] * r),
                n(o.x),
                n(-o.y)
            )
        }
    }
}

/// One page as a POV-Ray scene: every object a solid as thick as `Depth`,
/// each a little above the last, seen from above, with a light.
pub fn page_to_pov(doc: &Document, page_index: usize) -> Result<String, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let mut list = Vec::new();
    pieces(&steps, 1.0, None, true, &mut list);
    let far = w.max(h);
    let mut out = format!(
        "// Each object is a prism on the x-z plane, one page pixel (1/96 inch)\n// to a unit. Change Depth and Step for thicker or more separate solids.\n#version 3.7;\nglobal_settings {{ assumed_gamma 1.0 }}\n#declare Depth = {};\n#declare Step = {};\n#declare Finish = finish {{ ambient 0.25 diffuse 0.75 }};\nbackground {{ color srgb <1,1,1> }}\ncamera {{ orthographic location <{cx},{up},{cz}> up z*{h} right x*{w} direction -y look_at <{cx},0,{cz}> sky z }}\nlight_source {{ <{lx},{up},{lz}> color rgb 1.2 parallel point_at <{cx},0,{cz}> }}\n",
        n(far / 100.0),
        n(far / 10_000.0),
        cx = n(w / 2.0),
        cz = n(-h / 2.0),
        up = n(far * 4.0),
        w = n(w),
        h = n(h),
        lx = n(w / 2.0 - far),
        lz = n(-h / 2.0 + far),
    );
    let mut k = 0;
    for p in &list {
        let Piece::Curve { path, fill: Some(paint), .. } = p else { continue };
        let runs = cubics(path);
        let count: usize = runs.iter().map(|r| r.len() * 4).sum();
        if count == 0 {
            continue;
        }
        let _ = write!(out, "prism {{ bezier_spline linear_sweep {k}*Step, {k}*Step+Depth, {count}\n");
        let mut first = true;
        for q in runs.iter().flatten() {
            for v in q {
                let _ = write!(out, "{}<{},{}>", if first { "  " } else { ", " }, n(v.x), n(-v.y));
                first = false;
            }
            out.push('\n');
        }
        let _ = writeln!(
            out,
            "  texture {{ pigment {{ {} }} finish {{ Finish }} }} }}",
            pov_pigment(paint, path.bounding_box())
        );
        k += 1;
    }
    Ok(out)
}

// ----- PSTricks -------------------------------------------------------------

/// Page pixels to PostScript points.
const PT: f64 = 0.75;

struct Tex {
    out: String,
    h: f64,
    colors: Vec<[u8; 3]>,
}

impl Tex {
    fn at(&self, p: Point) -> String {
        format!("({},{})", n(p.x * PT), n((self.h - p.y) * PT))
    }
    fn color(&mut self, c: [u8; 3]) -> String {
        let i = match self.colors.iter().position(|k| *k == c) {
            Some(i) => i,
            None => {
                self.colors.push(c);
                let [r, g, b] = c.map(|v| n(f64::from(v) / 255.0));
                let i = self.colors.len() - 1;
                let _ = writeln!(self.out, "\\newrgbcolor{{{}}}{{{r} {g} {b}}}%", name(i));
                i
            }
        };
        name(i)
    }
    fn curve(&mut self, path: &BezPath) {
        let mut last = Point::ZERO;
        for e in path.elements() {
            let from = last;
            last = e.end_point().unwrap_or(last);
            let line = match *e {
                PathEl::MoveTo(p) => format!("\\moveto{}", self.at(p)),
                PathEl::LineTo(p) => format!("\\lineto{}", self.at(p)),
                PathEl::QuadTo(q, p) => {
let (a, b) = (from.lerp(q, 2.0 / 3.0), p.lerp(q, 2.0 / 3.0));
                    format!("\\curveto{}{}{}", self.at(a), self.at(b), self.at(p))
                }
                PathEl::CurveTo(a, b, p) => format!("\\curveto{}{}{}", self.at(a), self.at(b), self.at(p)),
                PathEl::ClosePath => "\\closepath".into(),
            };
            self.out.push_str(&line);
            self.out.push_str("%\n");
        }
    }
    fn area(&mut self, path: &BezPath, paint: &Paint) {
        let b = path.bounding_box();
        let (stops, spread) = match paint {
            Paint::Solid(c, a) => {
                let c = self.color(*c);
                let _ = writeln!(self.out, "\\pscustom[linestyle=none,fillstyle=eofill,fillcolor={c},opacity={}]{{%", n(*a));
                self.curve(path);
                self.out.push_str("}%\n");
                return;
            }
            Paint::Linear(_, _, _, s, p) | Paint::Radial(_, _, _, _, s, p) => (s, *p),
        };
        // Bands of one colour each, cut to the curve.
        const BANDS: usize = 64;
        // The gradient is as clear as it is on average; see-through bands
        // stand side by side, others run on under the next so that no gap
        // shows.
        let clear = stops.iter().map(|s| s.alpha).sum::<f64>() / stops.len().max(1) as f64;
        let over = usize::from(clear > 0.999);
        let mut bands: Vec<(BezPath, Stop)> = Vec::new();
        match paint {
            Paint::Linear(a, z, t, _, _) => {
                let Some((dir, lo, hi, list)) = run(*a, *z, *t, stops, spread, b) else {
                    return self.area(path, &flat_color(stops));
                };
                let side = Vec2::new(-dir.y, dir.x);
                let ends = corners(b).map(|p| p.to_vec2().dot(side));
                let (s0, s1) = (
                    ends.iter().copied().fold(f64::INFINITY, f64::min),
                    ends.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                );
                for i in 0..BANDS {
                    let part = |i: usize| lo + (hi - lo) * i as f64 / BANDS as f64;
                    let (u, v) = (part(i), part(BANDS.min(i + 1 + over)));
                    let mut p = BezPath::new();
                    p.move_to((dir * u + side * s0).to_point());
                    p.line_to((dir * v + side * s0).to_point());
                    p.line_to((dir * v + side * s1).to_point());
                    p.line_to((dir * u + side * s1).to_point());
                    p.close_path();
                    bands.push((p, color_at(&list, Spread::Pad, (i as f64 + 0.5) / BANDS as f64)));
                }
            }
            Paint::Radial(c, _, r, t, _, _) => {
                if t.determinant().abs() < 1e-12 || *r <= 0.0 {
                    return self.area(path, &flat_color(stops));
                }
                let disc = |i: usize| kurbo::Circle::new(*c, r * i as f64 / BANDS as f64).to_path(1e-3 * r);
                let mut rest = b.inflate(1.0, 1.0).to_path(0.1);
                if over == 0 {
                    rest.extend(*t * disc(BANDS));
                }
                bands.push((rest, color_at(stops, spread, 1.0)));
                for i in (0..BANDS).rev() {
                    let mut ring = disc(i + 1);
                    if over == 0 && i > 0 {
                        ring.extend(disc(i));
                    }
                    bands.push((*t * ring, color_at(stops, spread, (i as f64 + 0.5) / BANDS as f64)));
                }
            }
            Paint::Solid(..) => {}
        }
        let bands: Vec<(BezPath, String)> = bands.into_iter().map(|(p, s)| (p, self.color(s.color))).collect();
        self.out.push_str("\\psclip{\\pscustom[linestyle=none]{%\n");
        self.curve(path);
        self.out.push_str("}}%\n");
        for (p, c) in &bands {
            let _ = writeln!(self.out, "\\pscustom[linestyle=none,fillstyle=eofill,fillcolor={c},opacity={}]{{%", n(clear));
            self.curve(p);
            self.out.push_str("}%\n");
        }
        self.out.push_str("\\endpsclip%\n");
    }
}

/// A colour's name: letters only, as TeX takes them.
fn name(mut i: usize) -> String {
    let mut s = String::from("cdcolor");
    loop {
        s.push(char::from(b'a' + (i % 26) as u8));
        i /= 26;
        if i == 0 {
            return s;
        }
    }
}

/// One page as PSTricks, to `\input` in a LaTeX document.
pub fn page_to_pstricks(doc: &Document, page_index: usize) -> Result<String, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let mut list = Vec::new();
    pieces(&steps, 1.0, None, false, &mut list);
    let mut t = Tex {
        out: format!(
            "% In the document: \\usepackage{{pstricks}}, then \\input this file.\n\\begingroup%\n\\psset{{xunit=1bp,yunit=1bp,runit=1bp}}%\n\\begin{{pspicture}}(0,0)({},{})%\n",
            n(w * PT),
            n(h * PT)
        ),
        h,
        colors: Vec::new(),
    };
    for p in &list {
        let Piece::Curve { path, fill, line } = p else { continue };
        if let Some(f) = fill {
            t.area(path, f);
        }
        let Some(l) = line else { continue };
        let (c, a) = match flat_of(&l.paint) {
            Paint::Solid(c, a) => (c, a),
            _ => ([0; 3], 1.0),
        };
        let c = t.color(c);
        let cap = match l.cap {
            usvg::LineCap::Butt => 0,
            usvg::LineCap::Round => 1,
            usvg::LineCap::Square => 2,
        };
        let join = match l.join {
            usvg::LineJoin::Round => 1,
            usvg::LineJoin::Bevel => 2,
            _ => 0,
        };
        let dash = if l.dash.len() >= 2 && l.dash.iter().sum::<f64>() > 1e-6 {
            let d: Vec<String> = l.dash.iter().take(4).map(|v| format!("{}bp", n(v * PT))).collect();
            format!(",linestyle=dashed,dash={}", d.join(" "))
        } else {
            String::new()
        };
        let _ = writeln!(
            t.out,
            "\\pscustom[linewidth={}bp,linecolor={c},strokeopacity={},linecap={cap},linejoin={join}{dash}]{{%",
            n(l.width * PT),
            n(a)
        );
        t.curve(path);
        t.out.push_str("}%\n");
    }
    t.out.push_str("\\end{pspicture}%\n\\endgroup\n");
    Ok(t.out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Document {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="120"><defs>
<linearGradient id="a"><stop offset="0" stop-color="red"/><stop offset=".5" stop-color="#ff0"/><stop offset="1" stop-color="blue"/></linearGradient>
<linearGradient id="v" x1="0" y1="0" x2="1" y2="1"><stop offset=".3" stop-color="#fff"/><stop offset=".7" stop-color="#060"/></linearGradient>
<radialGradient id="b"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#00f"/></radialGradient>
<clipPath id="k"><circle cx="160" cy="50" r="30"/></clipPath></defs>
<rect x="10" y="10" width="60" height="40" fill="url(#a)" stroke="#123456" stroke-width="3" stroke-dasharray="6 3"/>
<path d="M80 10h40v40h-40z M90 20v20h20v-20z" fill="#0a0"/>
<g opacity=".5"><circle cx="40" cy="80" r="20" fill="url(#b)"/></g>
<rect x="75" y="60" width="40" height="50" fill="url(#v)"/>
<g clip-path="url(#k)"><rect x="120" y="0" width="80" height="60" fill="#f80" stroke="#000" stroke-width="4"/></g>
<path d="M125 95c20-30 40 30 60 0" fill="none" stroke="#a0a" stroke-width="5" stroke-linecap="round"/></svg>"##;
        let imp = crate::svg_import::parse(svg, &mut Default::default()).expect("svg");
        let mut doc = Document::new("a", imp.size);
        doc.pages[0].layers[0].shapes = imp.shapes;
        doc
    }

    #[test]
    fn the_open_document_holds_its_parts() {
        let b = page_to_odg(&doc(), 0).expect("odg");
        assert_eq!(&b[30..38], b"mimetype");
        assert_eq!(&b[38..81], b"application/vnd.oasis.opendocument.graphics");
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&b)).expect("zip");
        for name in ["content.xml", "styles.xml", "META-INF/manifest.xml"] {
            let mut t = String::new();
            std::io::Read::read_to_string(&mut z.by_name(name).expect(name), &mut t).expect("text");
            let x = roxmltree::Document::parse(&t).unwrap_or_else(|e| panic!("{name}: {e}"));
            if name == "content.xml" {
                assert!(x.descendants().filter(|n| n.has_tag_name(("urn:oasis:names:tc:opendocument:xmlns:drawing:1.0", "path"))).count() >= 6);
            }
        }
        if let Some(dir) = std::env::var_os("FLAT_OUT") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join("t.odg"), &b).expect("written");
            std::fs::write(dir.join("t.pov"), page_to_pov(&doc(), 0).expect("pov")).expect("written");
            std::fs::write(dir.join("t.tex"), page_to_pstricks(&doc(), 0).expect("tex")).expect("written");
            std::fs::write(dir.join("t.svg"), crate::svg::page_to_svg(&doc(), 0)).expect("written");
        }
    }

    #[test]
    fn solids_have_whole_segments_and_tex_closes_what_it_opens() {
        let pov = page_to_pov(&doc(), 0).expect("pov");
        assert!(pov.matches("prism").count() >= 6);
        assert_eq!(pov.matches('{').count(), pov.matches('}').count());
        for p in pov.split("prism {").skip(1) {
            let count: usize = p.split(", ").nth(2).and_then(|c| c.split_whitespace().next()).and_then(|c| c.parse().ok()).expect("count");
            let body = p.split("texture").next().expect("points");
            assert_eq!(count % 4, 0);
            assert_eq!(body.matches('<').count(), count);
        }
        let tex = page_to_pstricks(&doc(), 0).expect("tex");
        assert_eq!(tex.matches('{').count(), tex.matches('}').count());
        assert_eq!(tex.matches("\\psclip").count(), tex.matches("\\endpsclip").count());
    }

    #[test]
    fn a_gradient_is_cut_to_the_box_it_covers() {
        let stops = [
            Stop { at: 0.0, color: [0, 0, 0], alpha: 1.0 },
            Stop { at: 1.0, color: [200, 200, 200], alpha: 1.0 },
        ];
        let over = Rect::new(25.0, 0.0, 75.0, 10.0);
        let (dir, lo, hi, list) =
            run(Point::ZERO, Point::new(100.0, 0.0), Affine::IDENTITY, &stops, Spread::Pad, over).expect("runs");
        assert!((dir.x - 1.0).abs() < 1e-9 && (lo - 25.0).abs() < 1e-9 && (hi - 75.0).abs() < 1e-9);
        assert_eq!((list[0].color, list[list.len() - 1].color), ([50; 3], [150; 3]));
        assert_eq!(color_at(&stops, Spread::Reflect, 1.25).color, [150; 3]);
        assert_eq!(color_at(&stops, Spread::Repeat, 1.25).color, [50; 3]);
    }
}
