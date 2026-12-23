//! The page as plain drawing steps (curves in page pixels, their paints,
//! groups with an opacity and a clip), read from the SVG this crate
//! writes, and the formats written from them: XAML, FXG, Synfig and an
//! HTML5 canvas. Text goes as curves and tiled fills as their tiles.
//! None of these takes the effects a filter draws, and only the canvas
//! page can hold pictures: the others would need them as files of their
//! own, so there they are left out.

use std::fmt::Write as _;

use base64::Engine as _;
use tracedraw_core::geometry::{Affine, BezPath, PathEl, Point, Rect};
use tracedraw_core::Document;

/// Tiles of one pattern fill at most.
const MOST_TILES: f64 = 4000.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Paint {
    Solid([u8; 3], f64),
    /// From, to, the matrix they lie under, stops.
    Linear(Point, Point, Affine, Vec<Stop>, Spread),
    /// Centre, focus, radius, the matrix, stops.
    Radial(Point, Point, f64, Affine, Vec<Stop>, Spread),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub at: f64,
    pub color: [u8; 3],
    pub alpha: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spread {
    Pad,
    Reflect,
    Repeat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub paint: Paint,
    pub width: f64,
    pub cap: usvg::LineCap,
    pub join: usvg::LineJoin,
    pub miter: f64,
    pub dash: Vec<f64>,
    pub offset: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Group {
        alpha: f64,
        blend: usvg::BlendMode,
        /// The curves the group shows inside of; the flag is even-odd.
        clip: Option<(BezPath, bool)>,
        steps: Vec<Step>,
    },
    Curve {
        path: BezPath,
        fill: Option<(Paint, bool)>,
        line: Option<Line>,
    },
    Picture {
        at: Affine,
        w: f64,
        h: f64,
        mime: &'static str,
        bytes: std::sync::Arc<Vec<u8>>,
    },
}

fn affine(t: usvg::Transform) -> Affine {
    Affine::new([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty].map(f64::from))
}

fn curve(p: &usvg::tiny_skia_path::Path, t: Affine) -> BezPath {
    use usvg::tiny_skia_path::PathSegment as S;
    let at = |p: usvg::tiny_skia_path::Point| Point::new(f64::from(p.x), f64::from(p.y));
    let mut out = BezPath::new();
    for s in p.segments() {
        match s {
            S::MoveTo(p) => out.move_to(at(p)),
            S::LineTo(p) => out.line_to(at(p)),
            S::QuadTo(a, p) => out.quad_to(at(a), at(p)),
            S::CubicTo(a, b, p) => out.curve_to(at(a), at(b), at(p)),
            S::Close => out.close_path(),
        }
    }
    t * out
}

fn stops(g: &usvg::BaseGradient, alpha: f64) -> Vec<Stop> {
    g.stops()
        .iter()
        .map(|s| Stop {
            at: f64::from(s.offset().get()),
            color: [s.color().red, s.color().green, s.color().blue],
            alpha: f64::from(s.opacity().get()) * alpha,
        })
        .collect()
}

fn spread(s: usvg::SpreadMethod) -> Spread {
    match s {
        usvg::SpreadMethod::Pad => Spread::Pad,
        usvg::SpreadMethod::Reflect => Spread::Reflect,
        usvg::SpreadMethod::Repeat => Spread::Repeat,
    }
}

/// A pattern has no paint here: `None`.
fn paint(p: &usvg::Paint, alpha: f64, t: Affine) -> Option<Paint> {
    Some(match p {
        usvg::Paint::Color(c) => Paint::Solid([c.red, c.green, c.blue], alpha),
        usvg::Paint::LinearGradient(g) => Paint::Linear(
            Point::new(g.x1().into(), g.y1().into()),
            Point::new(g.x2().into(), g.y2().into()),
            t * affine(g.transform()),
            stops(g, alpha),
            spread(g.spread_method()),
        ),
        usvg::Paint::RadialGradient(g) => Paint::Radial(
            Point::new(g.cx().into(), g.cy().into()),
            Point::new(g.fx().into(), g.fy().into()),
            f64::from(g.r().get()),
            t * affine(g.transform()),
            stops(g, alpha),
            spread(g.spread_method()),
        ),
        usvg::Paint::Pattern(_) => return None,
    })
}

/// The first plain colour drawn in a pattern, for an outline.
fn pattern_color(g: &usvg::Group) -> Option<[u8; 3]> {
    g.children().iter().find_map(|n| match n {
        usvg::Node::Group(g) => pattern_color(g),
        usvg::Node::Path(p) => match p.fill()?.paint() {
            usvg::Paint::Color(c) => Some([c.red, c.green, c.blue]),
            _ => None,
        },
        _ => None,
    })
}

fn clip_curves(g: &usvg::Group, t: Affine, out: &mut BezPath, even: &mut bool) {
    for n in g.children() {
        match n {
            usvg::Node::Group(g) => clip_curves(g, t * affine(g.transform()), out, even),
            usvg::Node::Path(p) => {
                *even |= p.fill().is_some_and(|f| f.rule() == usvg::FillRule::EvenOdd);
                out.extend(curve(p.data(), t).elements().iter().copied());
            }
            _ => {}
        }
    }
}

fn walk(g: &usvg::Group, t: Affine, out: &mut Vec<Step>) {
    for n in g.children() {
        match n {
            usvg::Node::Group(g) => {
                let t = t * affine(g.transform());
                let mut steps = Vec::new();
                walk(g, t, &mut steps);
                let clip = g.clip_path().map(|c| {
                    let (mut p, mut even) = (BezPath::new(), false);
                    clip_curves(c.root(), t * affine(c.transform()), &mut p, &mut even);
                    (p, even)
                });
                let alpha = f64::from(g.opacity().get());
                let blend = g.blend_mode();
                if clip.is_none() && alpha >= 1.0 && blend == usvg::BlendMode::Normal {
                    out.append(&mut steps);
                } else if !steps.is_empty() {
                    out.push(Step::Group {
                        alpha,
                        blend,
                        clip,
                        steps,
                    });
                }
            }
            usvg::Node::Path(p) if p.is_visible() => {
                let path = curve(p.data(), t);
                let mut fill = None;
                if let Some(f) = p.fill() {
                    let even = f.rule() == usvg::FillRule::EvenOdd;
                    let alpha = f64::from(f.opacity().get());
                    match f.paint() {
                        usvg::Paint::Pattern(pat) => {
                            let steps = tiles(pat, &path, t);
                            if !steps.is_empty() {
                                out.push(Step::Group {
                                    alpha,
                                    blend: usvg::BlendMode::Normal,
                                    clip: Some((path.clone(), even)),
                                    steps,
                                });
                            }
                        }
                        other => fill = paint(other, alpha, t).map(|p| (p, even)),
                    }
                }
                let line = p.stroke().map(|s| {
                    let k = t.determinant().abs().sqrt();
                    let alpha = f64::from(s.opacity().get());
                    let paint = paint(s.paint(), alpha, t).unwrap_or_else(|| {
                        let c = match s.paint() {
                            usvg::Paint::Pattern(p) => pattern_color(p.root()),
                            _ => None,
                        };
                        Paint::Solid(c.unwrap_or([0, 0, 0]), alpha)
                    });
                    Line {
                        paint,
                        width: f64::from(s.width().get()) * k,
                        cap: s.linecap(),
                        join: s.linejoin(),
                        miter: f64::from(s.miterlimit().get()),
                        dash: s
                            .dasharray()
                            .unwrap_or_default()
                            .iter()
                            .map(|d| f64::from(*d) * k)
                            .collect(),
                        offset: f64::from(s.dashoffset()) * k,
                    }
                });
                if fill.is_some() || line.is_some() {
                    out.push(Step::Curve { path, fill, line });
                }
            }
            usvg::Node::Image(i) if i.is_visible() => {
                let (mime, bytes) = match i.kind() {
                    usvg::ImageKind::JPEG(b) => ("image/jpeg", b.clone()),
                    usvg::ImageKind::PNG(b) => ("image/png", b.clone()),
                    usvg::ImageKind::GIF(b) => ("image/gif", b.clone()),
                    usvg::ImageKind::WEBP(b) => ("image/webp", b.clone()),
                    usvg::ImageKind::SVG(tree) => {
                        walk(tree.root(), t, out);
                        continue;
                    }
                };
                out.push(Step::Picture {
                    at: t,
                    w: i.size().width().into(),
                    h: i.size().height().into(),
                    mime,
                    bytes,
                });
            }
            _ => {}
        }
    }
}

fn tiles(p: &usvg::Pattern, over: &BezPath, t: Affine) -> Vec<Step> {
    let t = t * affine(p.transform());
    let r = p.rect();
    let (w, h) = (f64::from(r.width()), f64::from(r.height()));
    if t.determinant().abs() < 1e-12 || w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }
    let b = t
        .inverse()
        .transform_rect_bbox(kurbo::Shape::bounding_box(over));
    let (x, y) = (f64::from(r.x()), f64::from(r.y()));
    let (i0, i1) = (((b.x0 - x) / w).floor(), ((b.x1 - x) / w).ceil());
    let (j0, j1) = (((b.y0 - y) / h).floor(), ((b.y1 - y) / h).ceil());
    let mut out = Vec::new();
    if !((i1 - i0) * (j1 - j0) <= MOST_TILES) {
        return out;
    }
    for j in j0 as i64..j1 as i64 {
        for i in i0 as i64..i1 as i64 {
            let m = t * Affine::translate((i as f64 * w, j as f64 * h));
            walk(p.root(), m, &mut out);
        }
    }
    out
}

/// The page's steps and its size, in pixels at 96 dpi, Y down.
pub fn page_steps(doc: &Document, page_index: usize) -> Result<(Vec<Step>, f64, f64), String> {
    let svg = crate::svg::page_to_svg(doc, page_index);
    let read = || {
        let tree = usvg::Tree::from_str(&svg, &usvg::Options::default())
            .map_err(|e| e.to_string())?;
        let mut steps = Vec::new();
        walk(tree.root(), Affine::IDENTITY, &mut steps);
        let s = tree.size();
        Ok((steps, f64::from(s.width()), f64::from(s.height())))
    };
    // Deep groups are read by recursion: room of their own.
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .name("flat-export".into())
            .stack_size(32 << 20)
            .spawn_scoped(s, read)
            .map_err(|e| e.to_string())?
            .join()
            .unwrap_or_else(|_| Err("the page could not be read".into()))
    })
}

fn n(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// A number of a matrix, where a thousandth is too coarse.
fn m(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let s = format!("{v:.7}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// `M x y L ... C ... Z`, as XAML, FXG and Path2D all read it.
pub(crate) fn data(p: &BezPath) -> String {
    let mut out = String::new();
    for e in p.elements() {
        if !out.is_empty() {
            out.push(' ');
        }
        let _ = match e {
            PathEl::MoveTo(p) => write!(out, "M {} {}", n(p.x), n(p.y)),
            PathEl::LineTo(p) => write!(out, "L {} {}", n(p.x), n(p.y)),
            PathEl::QuadTo(a, p) => {
                write!(out, "Q {} {} {} {}", n(a.x), n(a.y), n(p.x), n(p.y))
            }
            PathEl::CurveTo(a, b, p) => write!(
                out,
                "C {} {} {} {} {} {}",
                n(a.x),
                n(a.y),
                n(b.x),
                n(b.y),
                n(p.x),
                n(p.y)
            ),
            PathEl::ClosePath => write!(out, "Z"),
        };
    }
    out
}

fn argb(c: [u8; 3], a: f64) -> String {
    let a = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{a:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn matrix(t: Affine) -> String {
    let c = t.as_coeffs();
    format!(
        "{},{},{},{},{},{}",
        m(c[0]),
        m(c[1]),
        m(c[2]),
        m(c[3]),
        n(c[4]),
        n(c[5])
    )
}

fn has_picture(steps: &[Step]) -> bool {
    steps.iter().any(|s| match s {
        Step::Picture { .. } => true,
        Step::Group { steps, .. } => has_picture(steps),
        Step::Curve { .. } => false,
    })
}

// ----- XAML -----------------------------------------------------------------

fn xaml_brush(p: &Paint) -> String {
    let stops = |list: &[Stop]| {
        list.iter()
            .map(|s| {
                format!(
                    "<GradientStop Offset=\"{}\" Color=\"{}\"/>",
                    m(s.at),
                    argb(s.color, s.alpha)
                )
            })
            .collect::<String>()
    };
    let spread = |s: Spread| match s {
        Spread::Pad => "Pad",
        Spread::Reflect => "Reflect",
        Spread::Repeat => "Repeat",
    };
    match p {
        Paint::Solid(c, a) => format!("<SolidColorBrush Color=\"{}\"/>", argb(*c, *a)),
        Paint::Linear(a, b, t, s, sp) => format!(
            "<LinearGradientBrush MappingMode=\"Absolute\" SpreadMethod=\"{}\" StartPoint=\"{},{}\" EndPoint=\"{},{}\"><LinearGradientBrush.Transform><MatrixTransform Matrix=\"{}\"/></LinearGradientBrush.Transform>{}</LinearGradientBrush>",
            spread(*sp), m(a.x), m(a.y), m(b.x), m(b.y), matrix(*t), stops(s)
        ),
        Paint::Radial(c, f, r, t, s, sp) => format!(
            "<RadialGradientBrush MappingMode=\"Absolute\" SpreadMethod=\"{}\" Center=\"{},{}\" GradientOrigin=\"{},{}\" RadiusX=\"{r}\" RadiusY=\"{r}\"><RadialGradientBrush.Transform><MatrixTransform Matrix=\"{}\"/></RadialGradientBrush.Transform>{}</RadialGradientBrush>",
            spread(*sp), m(c.x), m(c.y), m(f.x), m(f.y), matrix(*t), stops(s), r = m(*r)
        ),
    }
}

fn xaml_steps(steps: &[Step], out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth.min(40));
    // XAML's own mini-language: F0 even-odd, F1 non-zero.
    let geometry = |p: &BezPath, even: bool| format!("F{} {}", u8::from(!even), data(p));
    for s in steps {
        match s {
            Step::Group {
                alpha, clip, steps, ..
            } => {
                let _ = write!(out, "{pad}<Canvas");
                if *alpha < 1.0 {
                    let _ = write!(out, " Opacity=\"{}\"", m(*alpha));
                }
                if let Some((p, even)) = clip {
                    let _ = write!(out, " Clip=\"{}\"", geometry(p, *even));
                }
                out.push_str(">\n");
                xaml_steps(steps, out, depth + 1);
                let _ = writeln!(out, "{pad}</Canvas>");
            }
            Step::Curve { path, fill, line } => {
                let even = fill.as_ref().is_some_and(|f| f.1);
                let _ = write!(out, "{pad}<Path Data=\"{}\"", geometry(path, even));
                if let Some(l) = line {
                    let cap = match l.cap {
                        usvg::LineCap::Butt => "Flat",
                        usvg::LineCap::Round => "Round",
                        usvg::LineCap::Square => "Square",
                    };
                    let join = match l.join {
                        usvg::LineJoin::Round => "Round",
                        usvg::LineJoin::Bevel => "Bevel",
                        _ => "Miter",
                    };
                    let _ = write!(
                        out,
                        " StrokeThickness=\"{}\" StrokeStartLineCap=\"{cap}\" StrokeEndLineCap=\"{cap}\" StrokeLineJoin=\"{join}\" StrokeMiterLimit=\"{}\"",
                        m(l.width),
                        n(l.miter.max(1.0))
                    );
                    if !l.dash.is_empty() && l.width > 0.0 {
                        // In widths of the line.
                        let d: Vec<String> = l.dash.iter().map(|d| n(d / l.width)).collect();
                        let _ = write!(
                            out,
                            " StrokeDashCap=\"{cap}\" StrokeDashArray=\"{}\" StrokeDashOffset=\"{}\"",
                            d.join(" "),
                            n(l.offset / l.width)
                        );
                    }
                }
                out.push('>');
                if let Some((p, _)) = fill {
                    let _ = write!(out, "<Path.Fill>{}</Path.Fill>", xaml_brush(p));
                }
                if let Some(l) = line {
                    let _ = write!(out, "<Path.Stroke>{}</Path.Stroke>", xaml_brush(&l.paint));
                }
                out.push_str("</Path>\n");
            }
            Step::Picture { .. } => {}
        }
    }
}

/// One page as XAML: a `Canvas` for WPF and programs that read it.
pub fn page_to_xaml(doc: &Document, page_index: usize) -> Result<String, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Canvas xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" Width=\"{}\" Height=\"{}\">\n",
        n(w),
        n(h)
    );
    if has_picture(&steps) {
        out.push_str("  <!-- Pictures are left out: XAML keeps them as separate files. -->\n");
    }
    xaml_steps(&steps, &mut out, 1);
    out.push_str("</Canvas>\n");
    Ok(out)
}

// ----- FXG ------------------------------------------------------------------

fn fxg_paint(p: &Paint) -> String {
    let entries = |list: &[Stop]| {
        // FXG gradients take at most 15 entries.
        let step = list.len().div_ceil(15).max(1);
        list.iter()
            .enumerate()
            .filter(|(i, _)| i % step == 0 || i + 1 == list.len())
            .map(|(_, s)| {
                format!(
                    "<GradientEntry ratio=\"{}\" color=\"{}\" alpha=\"{}\"/>",
                    m(s.at),
                    hex(s.color),
                    m(s.alpha)
                )
            })
            .collect::<String>()
    };
    let spread = |s: Spread| match s {
        Spread::Pad => "pad",
        Spread::Reflect => "reflect",
        Spread::Repeat => "repeat",
    };
    match p {
        Paint::Solid(c, a) => format!("<SolidColor color=\"{}\" alpha=\"{}\"/>", hex(*c), m(*a)),
        Paint::Linear(a, b, t, s, sp) => {
            let (a, b) = (*t * *a, *t * *b);
            let d = b - a;
            format!(
                "<LinearGradient x=\"{}\" y=\"{}\" scaleX=\"{}\" rotation=\"{}\" spreadMethod=\"{}\">{}</LinearGradient>",
                n(a.x), n(a.y), n(d.hypot()), n(d.y.atan2(d.x).to_degrees()), spread(*sp), entries(s)
            )
        }
        Paint::Radial(c, _, r, t, s, sp) => {
            let k = t.as_coeffs();
            let (sx, sy) = (k[0].hypot(k[1]), k[2].hypot(k[3]));
            let c = *t * *c;
            format!(
                "<RadialGradient x=\"{}\" y=\"{}\" scaleX=\"{}\" scaleY=\"{}\" rotation=\"{}\" spreadMethod=\"{}\">{}</RadialGradient>",
                n(c.x), n(c.y), n(2.0 * r * sx), n(2.0 * r * sy), n(k[1].atan2(k[0]).to_degrees()), spread(*sp), entries(s)
            )
        }
    }
}

fn fxg_steps(steps: &[Step], out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth.min(40));
    let winding = |even: bool| if even { "evenOdd" } else { "nonZero" };
    for s in steps {
        match s {
            Step::Group {
                alpha,
                blend,
                clip,
                steps,
            } => {
                let blend = match blend.to_string().as_str() {
                    "color-dodge" => "colorDodge".to_string(),
                    "color-burn" => "colorBurn".to_string(),
                    "hard-light" => "hardLight".to_string(),
                    "soft-light" => "softLight".to_string(),
                    other => other.to_string(),
                };
                let _ = writeln!(out, "{pad}<Group alpha=\"{}\" blendMode=\"{blend}\">", m(*alpha));
                if let Some((p, even)) = clip {
                    let _ = writeln!(
                        out,
                        "{pad}  <mask><Group><Path winding=\"{}\" data=\"{}\"><fill><SolidColor color=\"#000000\"/></fill></Path></Group></mask>",
                        winding(*even),
                        data(p)
                    );
                }
                fxg_steps(steps, out, depth + 1);
                let _ = writeln!(out, "{pad}</Group>");
            }
            Step::Curve { path, fill, line } => {
                let even = fill.as_ref().is_some_and(|f| f.1);
                let _ = write!(
                    out,
                    "{pad}<Path winding=\"{}\" data=\"{}\">",
                    winding(even),
                    data(path)
                );
                if let Some((p, _)) = fill {
                    let _ = write!(out, "<fill>{}</fill>", fxg_paint(p));
                }
                if let Some(l) = line {
                    let cap = match l.cap {
                        usvg::LineCap::Butt => "none",
                        usvg::LineCap::Round => "round",
                        usvg::LineCap::Square => "square",
                    };
                    let join = match l.join {
                        usvg::LineJoin::Round => "round",
                        usvg::LineJoin::Bevel => "bevel",
                        _ => "miter",
                    };
                    let shape = format!(
                        "weight=\"{}\" caps=\"{cap}\" joints=\"{join}\" miterLimit=\"{}\"",
                        m(l.width),
                        n(l.miter.max(1.0))
                    );
                    let _ = match &l.paint {
                        Paint::Solid(c, a) => write!(
                            out,
                            "<stroke><SolidColorStroke color=\"{}\" alpha=\"{}\" {shape}/></stroke>",
                            hex(*c),
                            m(*a)
                        ),
                        p => {
                            let g = fxg_paint(p)
                                .replace("LinearGradient", "LinearGradientStroke")
                                .replace("RadialGradient", "RadialGradientStroke");
                            write!(
                                out,
                                "<stroke>{}</stroke>",
                                g.replacen(" x=", &format!(" {shape} x="), 1)
                            )
                        }
                    };
                }
                out.push_str("</Path>\n");
            }
            Step::Picture { .. } => {}
        }
    }
}

/// One page as FXG 2.0. Dashed outlines are solid: FXG has no dashes.
pub fn page_to_fxg(doc: &Document, page_index: usize) -> Result<String, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Graphic version=\"2.0\" viewWidth=\"{}\" viewHeight=\"{}\" xmlns=\"http://ns.adobe.com/fxg/2008\">\n",
        n(w),
        n(h)
    );
    fxg_steps(&steps, &mut out, 1);
    out.push_str("</Graphic>\n");
    Ok(out)
}

// ----- Synfig ---------------------------------------------------------------

/// Pixels in one Synfig unit.
const SIF_UNIT: f64 = 60.0;

struct Sif {
    out: String,
    /// The page's centre: Synfig's origin, with Y up.
    c: Point,
}

impl Sif {
    fn at(&self, p: Point) -> Point {
        Point::new((p.x - self.c.x) / SIF_UNIT, (self.c.y - p.y) / SIF_UNIT)
    }
    fn open(&mut self, kind: &str, version: &str, blend: u32, amount: f64) {
        let _ = write!(
            self.out,
            "<layer type=\"{kind}\" active=\"true\" version=\"{version}\"><param name=\"z_depth\"><real value=\"0\"/></param><param name=\"amount\"><real value=\"{}\"/></param><param name=\"blend_method\"><integer value=\"{blend}\"/></param>",
            m(amount)
        );
    }
    fn vector(&mut self, name: &str, p: Point) {
        let _ = write!(
            self.out,
            "<param name=\"{name}\"><vector><x>{}</x><y>{}</y></vector></param>",
            m(p.x),
            m(p.y)
        );
    }
    fn flag(&mut self, name: &str, v: bool) {
        let _ = write!(self.out, "<param name=\"{name}\"><bool value=\"{v}\"/></param>");
    }
    fn color(&mut self, c: [u8; 3], a: f64) {
        let f = |v: u8| m(f64::from(v) / 255.0);
        let _ = write!(
            self.out,
            "<param name=\"color\"><color><r>{}</r><g>{}</g><b>{}</b><a>{}</a></color></param>",
            f(c[0]),
            f(c[1]),
            f(c[2]),
            m(a)
        );
    }
    fn spline(&mut self, sub: &Sub) {
        let _ = write!(
            self.out,
            "<param name=\"bline\"><bline type=\"bline_point\" loop=\"{}\">",
            sub.closed
        );
        for (p, before, after) in &sub.nodes {
            let q = self.at(*p);
            let _ = write!(
                self.out,
                "<entry><composite type=\"bline_point\"><point><vector><x>{}</x><y>{}</y></vector></point><width><real value=\"1\"/></width><origin><real value=\"0.5\"/></origin><split><bool value=\"true\"/></split><split_radius><bool value=\"true\"/></split_radius><split_angle><bool value=\"true\"/></split_angle>",
                m(q.x),
                m(q.y)
            );
            // Tangents run the way the curve goes, three handles long.
            for (tag, d) in [("t1", *p - *before), ("t2", *after - *p)] {
                let (x, y) = (3.0 * d.x / SIF_UNIT, -3.0 * d.y / SIF_UNIT);
                let _ = write!(
                    self.out,
                    "<{tag}><radial_composite type=\"vector\"><radius><real value=\"{}\"/></radius><theta><angle value=\"{}\"/></theta></radial_composite></{tag}>",
                    m(x.hypot(y)),
                    m(y.atan2(x).to_degrees())
                );
            }
            self.out.push_str("</composite></entry>");
        }
        self.out.push_str("</bline></param>");
    }
    fn region(&mut self, sub: &Sub, c: [u8; 3], a: f64, blend: u32, invert: bool) {
        self.open("region", "0.1", blend, 1.0);
        self.color(c, a);
        self.flag("invert", invert);
        self.flag("antialias", true);
        self.spline(sub);
        self.out.push_str("</layer>\n");
    }
    /// Every closed curve of `path`, holes cut out of what holds them.
    fn regions(&mut self, path: &BezPath, c: [u8; 3], a: f64) {
        let mut subs: Vec<(Sub, BezPath, f64)> = subs(path)
            .into_iter()
            .map(|s| {
                let p = s.path();
                let area = kurbo::Shape::area(&p).abs();
                (s, p, area)
            })
            .collect();
        subs.sort_by(|a, b| b.2.total_cmp(&a.2));
        for i in 0..subs.len() {
            let Some(at) = subs[i].0.nodes.first().map(|n| n.0) else {
                continue;
            };
            let inside = subs[..i]
                .iter()
                .filter(|o| kurbo::Shape::contains(&o.1, at))
                .count();
            let mut s = subs[i].0.clone();
            s.closed = true;
            // 19: alpha over, which takes away what lies under it.
            self.region(&s, c, a, if inside % 2 == 0 { 0 } else { 19 }, false);
        }
    }
    fn gradient(&mut self, p: &Paint) {
        let (stops, spread) = match p {
            Paint::Solid(..) => return,
            // 21: straight onto, only where the shape is.
            Paint::Linear(a, b, t, s, sp) => {
                self.open("linear_gradient", "0.0", 21, 1.0);
                let (a, b) = (self.at(*t * *a), self.at(*t * *b));
                self.vector("p1", a);
                self.vector("p2", b);
                (s, sp)
            }
            Paint::Radial(c, _, r, t, s, sp) => {
                self.open("radial_gradient", "0.1", 21, 1.0);
                let at = self.at(*t * *c);
                self.vector("center", at);
                let _ = write!(
                    self.out,
                    "<param name=\"radius\"><real value=\"{}\"/></param>",
                    m(r * t.determinant().abs().sqrt() / SIF_UNIT)
                );
                (s, sp)
            }
        };
        self.out.push_str("<param name=\"gradient\"><gradient>");
        for s in stops {
            let f = |v: u8| m(f64::from(v) / 255.0);
            let _ = write!(
                self.out,
                "<color pos=\"{}\"><r>{}</r><g>{}</g><b>{}</b><a>{}</a></color>",
                m(s.at),
                f(s.color[0]),
                f(s.color[1]),
                f(s.color[2]),
                m(s.alpha)
            );
        }
        self.out.push_str("</gradient></param>");
        self.flag("loop", *spread != Spread::Pad);
        self.flag("zigzag", *spread == Spread::Reflect);
        self.out.push_str("</layer>\n");
    }
    fn group(&mut self, blend: u32, amount: f64, add: impl FnOnce(&mut Self)) {
        self.open("group", "0.2", blend, amount);
        self.out.push_str("<param name=\"canvas\"><canvas>\n");
        add(self);
        self.out.push_str("</canvas></param></layer>\n");
    }
    fn steps(&mut self, steps: &[Step]) {
        for s in steps {
            match s {
                Step::Group {
                    alpha,
                    blend,
                    clip,
                    steps,
                } => {
                    let blend = match blend {
                        usvg::BlendMode::Multiply => 6,
                        usvg::BlendMode::Screen => 16,
                        usvg::BlendMode::Darken => 3,
                        usvg::BlendMode::Lighten => 2,
                        usvg::BlendMode::Overlay => 20,
                        usvg::BlendMode::HardLight => 17,
                        usvg::BlendMode::Difference => 18,
                        _ => 0,
                    };
                    self.group(blend, *alpha, |s| {
                        s.steps(steps);
                        if let Some((p, _)) = clip {
                            // All around the clip taken away: a frame past
                            // the page with the clip as its hole.
                            let (w, h) = (s.c.x * 2.0, s.c.y * 2.0);
                            let far = Rect::new(-20.0 * w, -20.0 * h, 21.0 * w, 21.0 * h);
                            let mut around = kurbo::Shape::to_path(&far, 0.1);
                            around.extend(p.elements().iter().copied());
                            s.group(19, 1.0, |s| s.regions(&around, [0, 0, 0], 1.0));
                        }
                    });
                }
                Step::Curve { path, fill, line } => {
                    if let Some((p, _)) = fill {
                        match p {
                            Paint::Solid(c, a) if subs(path).len() < 2 => {
                                self.regions(path, *c, *a);
                            }
                            Paint::Solid(c, a) => {
                                self.group(0, *a, |s| s.regions(path, *c, 1.0));
                            }
                            p => self.group(0, 1.0, |s| {
                                s.regions(path, [0, 0, 0], 1.0);
                                s.gradient(p);
                            }),
                        }
                    }
                    if let Some(l) = line {
                        let (c, a, over) = match &l.paint {
                            Paint::Solid(c, a) => (*c, *a, None),
                            p => ([0, 0, 0], 1.0, Some(p)),
                        };
                        let dashed;
                        let path = if l.dash.is_empty() || l.dash.iter().sum::<f64>() <= 0.0 {
                            path
                        } else {
                            dashed = kurbo::dash(path.elements().iter().copied(), l.offset, &l.dash)
                                .collect::<BezPath>();
                            &dashed
                        };
                        let draw = |s: &mut Self| {
                            for sub in subs(path) {
                                s.open("outline", "0.2", 0, 1.0);
                                s.color(c, a);
                                let _ = write!(
                                    s.out,
                                    "<param name=\"width\"><real value=\"{}\"/></param>",
                                    m(l.width / SIF_UNIT)
                                );
                                s.flag("sharp_cusps", l.join != usvg::LineJoin::Round);
                                let round = l.cap == usvg::LineCap::Round;
                                s.flag("round_tip[0]", round);
                                s.flag("round_tip[1]", round);
                                s.spline(&sub);
                                s.out.push_str("</layer>\n");
                            }
                        };
                        match over {
                            Some(p) => self.group(0, 1.0, |s| {
                                draw(s);
                                s.gradient(p);
                            }),
                            None => draw(self),
                        }
                    }
                }
                Step::Picture { .. } => {}
            }
        }
    }
}

/// One curve as nodes, each with the handles before and after it.
#[derive(Debug, Clone)]
struct Sub {
    nodes: Vec<(Point, Point, Point)>,
    closed: bool,
}

impl Sub {
    fn path(&self) -> BezPath {
        let mut p = BezPath::new();
        let Some(first) = self.nodes.first() else {
            return p;
        };
        p.move_to(first.0);
        for w in self.nodes.windows(2) {
            p.curve_to(w[0].2, w[1].1, w[1].0);
        }
        if let Some(last) = self.nodes.last() {
            p.curve_to(last.2, first.1, first.0);
        }
        p.close_path();
        p
    }
}

fn subs(path: &BezPath) -> Vec<Sub> {
    let mut out: Vec<Sub> = Vec::new();
    let mut cur = Sub {
        nodes: Vec::new(),
        closed: false,
    };
    let mut done = |s: &mut Sub| {
        if s.nodes.len() > 1 {
            out.push(s.clone());
        }
        s.nodes.clear();
        s.closed = false;
    };
    let mut start = Point::ZERO;
    for e in path.elements() {
        let last = cur.nodes.last().map_or(start, |n| n.0);
        let (a, b, p) = match *e {
            PathEl::MoveTo(p) => {
                done(&mut cur);
                start = p;
                cur.nodes.push((p, p, p));
                continue;
            }
            PathEl::LineTo(p) => (last, p, p),
            PathEl::QuadTo(q, p) => (last + (q - last) * (2.0 / 3.0), p + (q - p) * (2.0 / 3.0), p),
            PathEl::CurveTo(a, b, p) => (a, b, p),
            PathEl::ClosePath => {
                cur.closed = true;
                if cur.nodes.len() > 1 && (last - start).hypot() < 1e-6 {
                    if let Some(n) = cur.nodes.pop() {
                        cur.nodes[0].1 = n.1;
                    }
                }
                done(&mut cur);
                continue;
            }
        };
        if cur.nodes.is_empty() {
            cur.nodes.push((start, start, start));
        }
        if let Some(n) = cur.nodes.last_mut() {
            n.2 = a;
        }
        cur.nodes.push((p, b, p));
    }
    done(&mut cur);
    out
}

/// One page as a Synfig drawing, a still to animate there.
pub fn page_to_sif(doc: &Document, page_index: usize) -> Result<String, String> {
    let (steps, w, h) = page_steps(doc, page_index)?;
    let (hw, hh) = (w / 2.0 / SIF_UNIT, h / 2.0 / SIF_UNIT);
    let mut s = Sif {
        out: format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<canvas version=\"1.0\" width=\"{}\" height=\"{}\" xres=\"3779.5\" yres=\"3779.5\" view-box=\"{} {} {} {}\" antialias=\"1\" fps=\"24\" begin-time=\"0f\" end-time=\"5s\" bgcolor=\"1 1 1 1\" gamma-r=\"1.0\" gamma-g=\"1.0\" gamma-b=\"1.0\">\n",
            w.round().max(1.0),
            h.round().max(1.0),
            m(-hw),
            m(hh),
            m(hw),
            m(-hh)
        ),
        c: Point::new(w / 2.0, h / 2.0),
    };
    s.steps(&steps);
    s.out.push_str("</canvas>\n");
    Ok(s.out)
}

// ----- HTML5 canvas ---------------------------------------------------------

struct Js {
    out: String,
    pictures: Vec<String>,
}

impl Js {
    /// Sets `prop` to `p` and draws with `call`; a gradient under a
    /// matrix is drawn with the page turned to it.
    fn paint(&mut self, p: &Paint, prop: &str, call: &str) {
        let rgba = |c: [u8; 3], a: f64| format!("rgba({},{},{},{})", c[0], c[1], c[2], m(a));
        let (make, t, stops) = match p {
            Paint::Solid(c, a) => {
                let _ = writeln!(self.out, "c.{prop}='{}';{call}", rgba(*c, *a));
                return;
            }
            Paint::Linear(a, b, t, s, sp) => {
                let (from, to, s) = unrolled(*a, *b, s, *sp);
                (
                    format!(
                        "c.createLinearGradient({},{},{},{})",
                        m(from.x),
                        m(from.y),
                        m(to.x),
                        m(to.y)
                    ),
                    t,
                    s,
                )
            }
            Paint::Radial(o, f, r, t, s, _) => (
                format!(
                    "c.createRadialGradient({},{},0,{},{},{})",
                    m(f.x),
                    m(f.y),
                    m(o.x),
                    m(o.y),
                    m(*r)
                ),
                t,
                s.clone(),
            ),
        };
        let _ = write!(self.out, "g={make};");
        for s in &stops {
            let _ = write!(
                self.out,
                "g.addColorStop({},'{}');",
                m(s.at.clamp(0.0, 1.0)),
                rgba(s.color, s.alpha)
            );
        }
        if t.determinant().abs() < 1e-12 {
            self.out.push('\n');
            return;
        }
        // The curve in the gradient's own space, so the gradient leans
        // with its matrix.
        let _ = writeln!(self.out, "T(p,[{}],g,'{prop}');", matrix(*t));
    }
    fn steps(&mut self, steps: &[Step]) {
        for s in steps {
            match s {
                Step::Group {
                    alpha,
                    blend,
                    clip,
                    steps,
                } => {
                    self.out.push_str("c.save();\n");
                    if let Some((p, even)) = clip {
                        let _ = writeln!(
                            self.out,
                            "c.clip(new Path2D('{}'),'{}');",
                            data(p),
                            if *even { "evenodd" } else { "nonzero" }
                        );
                    }
                    let blend = blend.to_string();
                    let plain = *alpha >= 1.0 && blend == "normal";
                    if !plain {
                        // Drawn apart, then laid down whole.
                        self.out.push_str("O();\n");
                    }
                    self.steps(steps);
                    if !plain {
                        let blend = if blend == "normal" { "source-over" } else { &blend };
                        let _ = writeln!(self.out, "L({},'{blend}');", m(*alpha));
                    }
                    self.out.push_str("c.restore();\n");
                }
                Step::Curve { path, fill, line } => {
                    let _ = writeln!(self.out, "p=new Path2D('{}');", data(path));
                    if let Some((f, even)) = fill {
                        let rule = if *even { "evenodd" } else { "nonzero" };
                        let _ = write!(self.out, "r='{rule}';");
                        self.paint(f, "fillStyle", "c.fill(p,r);");
                    }
                    if let Some(l) = line {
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
                        let dash: Vec<String> = l.dash.iter().map(|d| n(*d)).collect();
                        let _ = write!(
                            self.out,
                            "c.lineWidth={};c.lineCap='{cap}';c.lineJoin='{join}';c.miterLimit={};c.setLineDash([{}]);c.lineDashOffset={};",
                            m(l.width),
                            n(l.miter.max(1.0)),
                            dash.join(","),
                            n(l.offset)
                        );
                        // A leaning gradient on an outline would lean the
                        // pen too: its ends are moved to the page instead.
                        let flat = match &l.paint {
                            Paint::Linear(a, b, t, s, sp) => {
                                Paint::Linear(*t * *a, *t * *b, Affine::IDENTITY, s.clone(), *sp)
                            }
                            Paint::Radial(o, f, r, t, s, sp) => Paint::Radial(
                                *t * *o,
                                *t * *f,
                                r * t.determinant().abs().sqrt(),
                                Affine::IDENTITY,
                                s.clone(),
                                *sp,
                            ),
                            p => p.clone(),
                        };
                        self.paint(&flat, "strokeStyle", "c.stroke(p);");
                    }
                }
                Step::Picture {
                    at,
                    w,
                    h,
                    mime,
                    bytes,
                } => {
                    let i = self.pictures.len();
                    self.pictures.push(format!(
                        "data:{mime};base64,{}",
                        base64::engine::general_purpose::STANDARD.encode(bytes.as_slice())
                    ));
                    let _ = writeln!(
                        self.out,
                        "c.save();c.transform({});c.drawImage(I[{i}],0,0,{},{});c.restore();",
                        matrix(*at),
                        m(*w),
                        m(*h)
                    );
                }
            }
        }
    }
}

/// A canvas gradient only pads: one that repeats is laid out ten turns
/// each way.
fn unrolled(a: Point, b: Point, stops: &[Stop], sp: Spread) -> (Point, Point, Vec<Stop>) {
    if sp == Spread::Pad {
        return (a, b, stops.to_vec());
    }
    const TURNS: i32 = 10;
    let whole = f64::from(2 * TURNS + 1);
    let mut out = Vec::new();
    for k in -TURNS..=TURNS {
        let back = sp == Spread::Reflect && k.rem_euclid(2) == 1;
        let mut turn: Vec<Stop> = stops.to_vec();
        if back {
            turn.reverse();
        }
        for mut s in turn {
            let at = if back { 1.0 - s.at } else { s.at };
            s.at = (f64::from(k + TURNS) + at) / whole;
            out.push(s);
        }
    }
    let d = b - a;
    let t = f64::from(TURNS);
    (a - d * t, b + d * t, out)
}

/// Every page as one HTML file that draws itself on canvases with
/// JavaScript; no other file and nothing fetched.
pub fn document_to_canvas_html(doc: &Document) -> Result<String, String> {
    let title = if doc.title.trim().is_empty() {
        "Drawing"
    } else {
        doc.title.trim()
    };
    let title = title.replace('&', "&amp;").replace('<', "&lt;");
    let mut js = Js {
        out: String::new(),
        pictures: Vec::new(),
    };
    let mut pages = String::new();
    for i in 0..doc.pages.len() {
        let (steps, w, h) = page_steps(doc, i)?;
        let _ = writeln!(
            pages,
            "<canvas id=\"page{i}\" data-w=\"{}\" data-h=\"{}\"></canvas>",
            n(w),
            n(h)
        );
        let _ = writeln!(js.out, "B('page{i}');");
        js.steps(&steps);
    }
    let pictures: Vec<String> = js.pictures.iter().map(|p| format!("'{p}'")).collect();
    Ok(format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n<style>body{{margin:0;background:#e9e9e9;display:flex;flex-direction:column;align-items:center;gap:24px;padding:16px}}canvas{{background:#fff;max-width:100%}}</style>\n</head>\n<body>\n{pages}<script>\n{HELPERS}function draw(){{\nlet p,g;\n{}}}\nload([{}],draw);\n</script>\n</body>\n</html>\n",
        js.out,
        pictures.join(",")
    ))
}

/// `B` begins a page, `O` opens a layer of its own, `L` lays it down, `T`
/// paints a curve with a gradient under a matrix.
const HELPERS: &str = "let c,r,I=[];const S=[];
function B(id){const e=document.getElementById(id),w=+e.dataset.w,h=+e.dataset.h,k=window.devicePixelRatio||1;
e.width=Math.ceil(w*k);e.height=Math.ceil(h*k);e.style.width=w+'px';c=e.getContext('2d');c.scale(k,k);}
function O(){const e=document.createElement('canvas');e.width=c.canvas.width;e.height=c.canvas.height;
const n=e.getContext('2d');n.setTransform(c.getTransform());S.push(c);c=n;}
function L(a,b){const n=c;c=S.pop();c.save();c.setTransform(1,0,0,1,0,0);c.globalAlpha=a;c.globalCompositeOperation=b;c.drawImage(n.canvas,0,0);c.restore();}
function T(p,m,g,s){const d=new DOMMatrix(m);if(s=='strokeStyle'){c.strokeStyle=g;c.stroke(p);return;}
const q=new Path2D();q.addPath(p,d.inverse());c.save();c.transform(...m);c.fillStyle=g;c.fill(q,r);c.restore();}
function load(u,f){let n=u.length;if(!n)return f();I=u.map(s=>{const i=new Image();i.onload=i.onerror=()=>{if(!--n)f();};i.src=s;return i;});}
";

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::id::IdSource;

    fn doc() -> Document {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
<defs><linearGradient id="a"><stop offset="0" stop-color="#f00"/><stop offset="1" stop-color="#00f" stop-opacity=".5"/></linearGradient>
<radialGradient id="b"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#080"/></radialGradient>
<clipPath id="k"><circle cx="150" cy="50" r="30"/></clipPath></defs>
<rect x="10" y="10" width="60" height="40" fill="url(#a)" stroke="#123456" stroke-width="3" stroke-dasharray="6 3"/>
<path d="M80 10h40v40h-40z M90 20v20h20v-20z" fill="#0a0"/>
<g opacity=".5"><circle cx="40" cy="70" r="20" fill="url(#b)"/></g>
<g clip-path="url(#k)"><rect x="120" y="0" width="80" height="100" fill="#f80"/></g></svg>"##;
        let imp = crate::svg_import::parse(svg, &mut IdSource::default()).unwrap();
        let mut doc = Document::new("a <b>", imp.size);
        doc.pages[0].layers[0].shapes = imp.shapes;
        doc
    }

    #[test]
    fn steps_keep_curves_paints_and_clips() {
        let (steps, w, h) = page_steps(&doc(), 0).unwrap();
        assert!((w - 200.0).abs() < 0.5 && (h - 100.0).abs() < 0.5);
        assert!(steps.len() >= 4, "{steps:#?}");
        let mut clip = false;
        fn look(steps: &[Step], clip: &mut bool) {
            for s in steps {
                if let Step::Group { clip: c, steps, .. } = s {
                    *clip |= c.is_some();
                    look(steps, clip);
                }
            }
        }
        look(&steps, &mut clip);
        assert!(clip);
    }

    #[test]
    fn every_xml_format_is_well_formed() {
        let doc = doc();
        for (name, text) in [
            ("xaml", page_to_xaml(&doc, 0).unwrap()),
            ("fxg", page_to_fxg(&doc, 0).unwrap()),
            ("sif", page_to_sif(&doc, 0).unwrap()),
        ] {
            let x = roxmltree::Document::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(x.descendants().count() > 20, "{name}");
            assert!(text.to_lowercase().contains("lineargradient") || text.contains("linear_gradient"));
        }
        let html = document_to_canvas_html(&doc).unwrap();
        assert!(html.contains("createRadialGradient") && html.contains("a &lt;b>"));
        if let Some(dir) = std::env::var_os("FLAT_OUT") {
            let dir = std::path::PathBuf::from(dir);
            for (f, t) in [
                ("t.xaml", page_to_xaml(&doc, 0).unwrap()),
                ("t.fxg", page_to_fxg(&doc, 0).unwrap()),
                ("t.sif", page_to_sif(&doc, 0).unwrap()),
                ("t.html", html),
                ("t.svg", crate::svg::page_to_svg(&doc, 0)),
            ] {
                std::fs::write(dir.join(f), t).unwrap();
            }
        }
    }

    #[test]
    fn a_hole_is_cut_out_in_synfig() {
        let sif = page_to_sif(&doc(), 0).unwrap();
        assert!(sif.contains("<integer value=\"19\"/>"));
    }
}
