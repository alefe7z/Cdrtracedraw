//! Pixel Art to Curves (Image > Trace): a small picture made pixel by
//! pixel becomes smooth areas, one per colour. After the published method
//! of Kopf and Lischinski ("Depixelizing Pixel Art", 2011): pixels of like
//! colours are joined, also across corners; where two such joins cross,
//! the one that carries on a line, or stands out from its surroundings,
//! stays; each pixel's cell takes the shape its joins give it, and the
//! edges between colours are smoothed as quadratic curves. Two areas share
//! their edge exactly, so nothing shows between them.

use crate::app::App;
use crate::i18n::tr;
use image::RgbaImage;
use std::collections::HashMap;
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect};
use tracedraw_core::shaping::FillRule;
use tracedraw_core::{Command, Fill, Shape, ShapeId, ShapeKind, Stroke};

/// The most pixels taken, once blocks of equal ones count as one.
pub const MOST: usize = 512 * 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Smooth,
    /// The cells as they are, with straight edges.
    Straight,
    /// Every pixel a square.
    Squares,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::Smooth, Look::Straight, Look::Squares];
    pub fn key(self) -> &'static str {
        match self {
            Look::Smooth => "pixel_art.smooth",
            Look::Straight => "pixel_art.straight",
            Look::Squares => "pixel_art.squares",
        }
    }
}

/// The dialog's settings, kept for the next time it opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub look: Look,
    /// How far steps are evened out, percent.
    pub smooth: f64,
    /// What each sign counts when two joins cross.
    pub lines: f64,
    pub sparse: f64,
    pub islands: f64,
    /// One object for each colour, not for each area.
    pub by_color: bool,
    /// A hair of outline in the area's colour, against light seams.
    pub cover: bool,
    pub delete_original: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: Look::Smooth,
            smooth: 60.0,
            lines: 1.0,
            sparse: 1.0,
            islands: 5.0,
            by_color: true,
            cover: true,
            delete_original: false,
        }
    }
}

type Px = [u8; 4];

/// The pixels of the art: a picture enlarged by whole steps counts each
/// block once.
struct Art {
    w: usize,
    h: usize,
    px: Vec<Px>,
}

impl Art {
    fn read(img: &RgbaImage) -> Option<Art> {
        let (w, h) = (img.width() as usize, img.height() as usize);
        if w == 0 || h == 0 {
            return None;
        }
        let at = |x: usize, y: usize| {
            let p = img.get_pixel(x as u32, y as u32).0;
            if p[3] == 0 { [0; 4] } else { p }
        };
        // Block edges can lie only where two neighbours differ: the
        // greatest step that all of them and the size share.
        let gcd = |mut a: usize, mut b: usize| {
            while b > 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let mut step = gcd(w, h);
        for y in 0..h {
            for x in 0..w {
                if step == 1 {
                    break;
                }
                if x > 0 && x % step > 0 && at(x, y) != at(x - 1, y) {
                    step = gcd(step, x);
                }
                if y > 0 && y % step > 0 && at(x, y) != at(x, y - 1) {
                    step = gcd(step, y);
                }
            }
        }
        let (w, h) = (w / step, h / step);
        (w * h <= MOST).then(|| Art {
            w,
            h,
            px: (0..w * h).map(|i| at(i % w * step, i / w * step)).collect(),
        })
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h)
            .then(|| y as usize * self.w + x as usize)
    }

    /// Whether two colours read as one tone.
    fn like(&self, a: usize, b: usize) -> bool {
        let (a, b) = (self.px[a], self.px[b]);
        if a[3] != b[3] {
            return false;
        }
        let yuv = |c: Px| {
            let [r, g, b] = [c[0], c[1], c[2]].map(f64::from);
            let y = 0.299 * r + 0.587 * g + 0.114 * b;
            [y, 0.492 * (b - y), 0.877 * (r - y)]
        };
        let (a, b) = (yuv(a), yuv(b));
        (a[0] - b[0]).abs() <= 48.0 && (a[1] - b[1]).abs() <= 7.0 && (a[2] - b[2]).abs() <= 6.0
    }
}

const AROUND: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// Which of its eight neighbours each pixel is joined to, no two joins
/// crossing.
fn joins(art: &Art, s: &Settings) -> Vec<u8> {
    let (w, h) = (art.w as i32, art.h as i32);
    let mut g = vec![0u8; art.px.len()];
    for y in 0..h {
        for x in 0..w {
            let i = art.at(x, y).unwrap_or(0);
            for (k, d) in AROUND.iter().enumerate() {
                if art.at(x + d.0, y + d.1).is_some_and(|j| art.like(i, j)) {
                    g[i] |= 1 << k;
                }
            }
        }
    }
    let first = g.clone();
    let cut = |g: &mut Vec<u8>, i: usize, j: usize, k: usize| {
        g[i] &= !(1 << k);
        g[j] &= !(1 << ((k + 4) % 8));
    };
    for y in 0..h - 1 {
        for x in 0..w - 1 {
            // a b
            // c d
            let i = art.at(x, y).unwrap_or(0);
            let (a, b, c, d) = (i, i + 1, i + art.w, i + art.w + 1);
            let (ad, bc) = (first[a] & 2 > 0, first[b] & 8 > 0);
            if !(ad && bc) {
                continue;
            }
            if first[a] & 1 > 0 && first[c] & 1 > 0 && first[a] & 4 > 0 && first[b] & 4 > 0 {
                // All one tone: neither is needed.
                cut(&mut g, a, d, 1);
                cut(&mut g, b, c, 3);
                continue;
            }
            let weigh = |p: usize, q: usize, from: usize| {
                let alone = |i: usize| first[i].count_ones() == 1;
                let line = run(art, &first, p, q, from) as f64;
                let size = spread(art, &first, p, x, y) as f64;
                s.lines * line - s.sparse * size + if alone(p) || alone(q) { s.islands } else { 0.0 }
            };
            let (u, v) = (weigh(a, d, 1), weigh(b, c, 3));
            if u <= v {
                cut(&mut g, a, d, 1);
            }
            if v <= u {
                cut(&mut g, b, c, 3);
            }
        }
    }
    g
}

fn step(art: &Art, i: usize, k: usize) -> usize {
    let (dx, dy) = AROUND[k];
    (i as i64 + i64::from(dy) * art.w as i64 + i64::from(dx)) as usize
}

/// How many joins the line through `a` and `b` has: it goes on while each
/// pixel is joined to two others only.
fn run(art: &Art, g: &[u8], a: usize, b: usize, k: usize) -> usize {
    let mut n = 1;
    for (start, back) in [(a, k), (b, (k + 4) % 8)] {
        let (mut i, mut from) = (start, back);
        while g[i].count_ones() == 2 && n < 4096 {
            let next = (g[i] & !(1 << from)).trailing_zeros() as usize;
            if next > 7 {
                break;
            }
            i = step(art, i, next);
            from = (next + 4) % 8;
            n += 1;
            if i == a || i == b {
                return n;
            }
        }
    }
    n
}

/// How many pixels joined to `a` lie within the eight by eight about the
/// crossing below and right of `x`, `y`.
fn spread(art: &Art, g: &[u8], a: usize, x: i32, y: i32) -> usize {
    let mut seen = 0u64;
    let mut todo = vec![a];
    let mut n = 0;
    while let Some(i) = todo.pop() {
        let (u, v) = ((i % art.w) as i32 - x + 3, (i / art.w) as i32 - y + 3);
        if !(0..8).contains(&u) || !(0..8).contains(&v) {
            continue;
        }
        let bit = 1u64 << (v * 8 + u);
        if seen & bit > 0 {
            continue;
        }
        seen |= bit;
        n += 1;
        todo.extend((0..8).filter(|k| g[i] >> k & 1 > 0).map(|k| step(art, i, k)));
    }
    n
}

/// Clear pixels and what lies outside the picture.
const NONE: u32 = u32::MAX;

/// The areas: pixels of one very colour that are joined.
fn areas(art: &Art, g: &[u8]) -> (Vec<u32>, Vec<Px>) {
    let mut of = vec![NONE; art.px.len()];
    let mut colors = Vec::new();
    for i in 0..of.len() {
        if of[i] != NONE || art.px[i][3] == 0 {
            continue;
        }
        let id = colors.len() as u32;
        colors.push(art.px[i]);
        let mut todo = vec![i];
        of[i] = id;
        while let Some(i) = todo.pop() {
            for k in (0..8).filter(|k| g[i] >> k & 1 > 0) {
                let j = step(art, i, k);
                if of[j] == NONE && art.px[j] == art.px[i] {
                    of[j] = id;
                    todo.push(j);
                }
            }
        }
    }
    (of, colors)
}

/// The edges between areas: points and, at each, the points it leads to
/// with the area left (y down: right) of the way there.
struct Edges {
    at: Vec<Point>,
    out: Vec<Vec<(u32, u32)>>,
}

impl Edges {
    fn new(art: &Art, g: &[u8], of: &[u32], look: Look) -> Edges {
        let mut e = Edges { at: Vec::new(), out: Vec::new() };
        let mut known: HashMap<(i32, i32), u32> = HashMap::new();
        let (w, h) = (art.w as i32, art.h as i32);
        let area = |x: i32, y: i32| art.at(x, y).map_or(NONE, |i| of[i]);
        // How the corner's two pairs are joined: 1 across from the top
        // left, 2 from the top right.
        let kind = |x: i32, y: i32| {
            if look == Look::Squares || x == 0 || y == 0 || x == w || y == h {
                return 0;
            }
            let a = art.at(x - 1, y - 1).unwrap_or(0);
            let (b, c) = (a + 1, a + art.w);
            let (j, round) = if g[a] & 2 > 0 {
                (1, (g[a] & 1 > 0 && g[c + 1] & 64 > 0) || (g[a] & 4 > 0 && g[c + 1] & 16 > 0))
            } else if g[b] & 8 > 0 {
                (2, (g[a] & 5 == 5) || (g[c + 1] & 80 == 80))
            } else {
                return 0;
            };
            // Pixels joined round the corner too leave a true corner to
            // the fourth: a block keeps it, steps are smoothed later.
            if look == Look::Smooth && round { 0 } else { j }
        };
        let mut link = |a: (i32, i32), b: (i32, i32), left: u32, right: u32| {
            if left == right || a == b {
                return;
            }
            let mut id = |p: (i32, i32)| {
                *known.entry(p).or_insert_with(|| {
                    e.at.push(Point::new(f64::from(p.0) / 4.0, f64::from(p.1) / 4.0));
                    e.out.push(Vec::new());
                    e.at.len() as u32 - 1
                })
            };
            let (i, j) = (id(a), id(b));
            e.out[i as usize].push((j, right));
            e.out[j as usize].push((i, left));
        };
        for y in 0..=h {
            for x in 0..=w {
                let (px, py) = (4 * x, 4 * y);
                let k = kind(x, y);
                let side = |k: i32, one: (i32, i32), two: (i32, i32)| match k {
                    1 => one,
                    2 => two,
                    _ => (0, 0),
                };
                let put = |x: i32, y: i32, d: (i32, i32)| (4 * x + d.0, 4 * y + d.1);
                match k {
                    1 => link((px + 1, py - 1), (px - 1, py + 1), area(x, y), area(x - 1, y - 1)),
                    2 => link((px - 1, py - 1), (px + 1, py + 1), area(x, y - 1), area(x - 1, y)),
                    _ => {}
                }
                if y < h {
                    // Down from here, between left and right.
                    let a = put(x, y, side(k, (-1, 1), (1, 1)));
                    let b = put(x, y + 1, side(kind(x, y + 1), (1, -1), (-1, -1)));
                    link(a, b, area(x, y), area(x - 1, y));
                }
                if x < w {
                    let a = put(x, y, side(k, (1, -1), (1, 1)));
                    let b = put(x + 1, y, side(kind(x + 1, y), (-1, 1), (-1, -1)));
                    link(a, b, area(x, y - 1), area(x, y));
                }
            }
        }
        e
    }

    fn next_to(&self, i: usize) -> Vec<usize> {
        let mut v: Vec<usize> = self.out[i].iter().map(|o| o.0 as usize).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The two ways the edge runs on smoothly at each point; none where
    /// several meet and none of them go together.
    fn through(&self) -> Vec<Option<(usize, usize)>> {
        (0..self.at.len())
            .map(|i| {
                let v = self.next_to(i);
                match v.as_slice() {
                    [a, b] => Some((*a, *b)),
                    [a, b, c] => {
                        // The straightest pair of the three.
                        let turn = |a: usize, b: usize| {
                            let (u, v) = (self.at[a] - self.at[i], self.at[b] - self.at[i]);
                            u.dot(v) / (u.hypot() * v.hypot()).max(1e-9)
                        };
                        let pairs = [(*a, *b), (*b, *c), (*a, *c)];
                        pairs.into_iter().min_by(|p, q| turn(p.0, p.1).total_cmp(&turn(q.0, q.1)))
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// How far the edge runs straight from `i` towards `j`.
    fn straight(&self, through: &[Option<(usize, usize)>], i: usize, j: usize) -> f64 {
        let d = self.at[j] - self.at[i];
        let (mut from, mut to) = (i, j);
        for _ in 0..64 {
            let Some((a, b)) = through[to] else { break };
            let next = if a == from { b } else if b == from { a } else { break };
            let e = self.at[next] - self.at[to];
            if d.cross(e).abs() > 1e-9 || d.dot(e) <= 0.0 || next == i {
                break;
            }
            (from, to) = (to, next);
        }
        (self.at[to] - self.at[i]).hypot()
    }

    /// Corners meant as corners: a right angle between two sides of some
    /// length.
    fn corners(&self, through: &[Option<(usize, usize)>]) -> Vec<bool> {
        (0..self.at.len())
            .map(|i| {
                let Some((a, b)) = through[i] else { return true };
                let (u, v) = (self.at[a] - self.at[i], self.at[b] - self.at[i]);
                if u.dot(v).abs() > 1e-9 {
                    return false;
                }
                let (p, q) = (self.straight(through, i, a), self.straight(through, i, b));
                p.min(q) >= 1.7 && p.max(q) >= 2.7
            })
            .collect()
    }

    /// Steps evened out: the points move towards their neighbours and
    /// back out, so that round shapes keep their size; never further than
    /// `most`.
    fn smooth(&mut self, through: &[Option<(usize, usize)>], fixed: &[bool], most: f64) {
        if most <= 0.0 {
            return;
        }
        let first = self.at.clone();
        // Small closed shapes are left alone: they would melt.
        let mut still = fixed.to_vec();
        let mut seen = vec![false; first.len()];
        for i in 0..first.len() {
            if seen[i] || fixed[i] {
                continue;
            }
            let mut all = vec![i];
            seen[i] = true;
            let mut ends = 0;
            let mut k = 0;
            while k < all.len() {
                if let Some((a, b)) = through[all[k]] {
                    for n in [a, b] {
                        if fixed[n] {
                            ends += 1;
                        } else if !seen[n] {
                            seen[n] = true;
                            all.push(n);
                        }
                    }
                }
                k += 1;
            }
            if ends == 0 && all.len() <= 12 {
                all.iter().for_each(|i| still[*i] = true);
            }
        }
        for pass in 0..40 {
            let k = if pass % 2 == 0 { 0.5 } else { -0.52 };
            let old = self.at.clone();
            for i in 0..old.len() {
                let Some((a, b)) = through[i].filter(|_| !still[i]) else { continue };
                let p = old[i] + (old[a].midpoint(old[b]) - old[i]) * k;
                let d = p - first[i];
                self.at[i] = first[i] + d * (most / d.hypot().max(most));
            }
        }
    }

    /// The outline of every area.
    fn outlines(&self, count: usize, through: &[Option<(usize, usize)>], corner: &[bool], curved: bool) -> Vec<BezPath> {
        let mut out: Vec<BezPath> = vec![BezPath::new(); count];
        let mut used: Vec<Vec<bool>> = self.out.iter().map(|o| vec![false; o.len()]).collect();
        for i in 0..self.out.len() {
            for k in 0..self.out[i].len() {
                let area = self.out[i][k].1;
                if used[i][k] || area == NONE {
                    continue;
                }
                let mut ring = Vec::new();
                let (mut at, mut way) = (i, k);
                loop {
                    used[at][way] = true;
                    ring.push(at);
                    let to = self.out[at][way].0 as usize;
                    // On along the same area: the nearest way round from
                    // where it came.
                    let back = (self.at[at] - self.at[to]).atan2();
                    let next = (0..self.out[to].len())
                        .filter(|n| self.out[to][*n].1 == area && !used[to][*n])
                        .min_by(|m, n| {
                            let turn = |n: usize| {
                                let v = self.at[self.out[to][n].0 as usize] - self.at[to];
                                let t = (back - v.atan2()).rem_euclid(std::f64::consts::TAU);
                                if t < 1e-9 { std::f64::consts::TAU } else { t }
                            };
                            turn(*m).total_cmp(&turn(*n))
                        });
                    let Some(n) = next else { break };
                    (at, way) = (to, n);
                }
                if ring.len() > 2 {
                    self.ring(&ring, through, corner, curved, &mut out[area as usize]);
                }
            }
        }
        out
    }

    fn ring(&self, ring: &[usize], through: &[Option<(usize, usize)>], corner: &[bool], curved: bool, out: &mut BezPath) {
        let n = ring.len();
        // From a true corner if there is one, so that no point is left in
        // the middle of a side.
        let sharp = |k: usize| {
            let (p, i, q) = (self.at[ring[(k + n - 1) % n]], self.at[ring[k]], self.at[ring[(k + 1) % n]]);
            (i - p).cross(q - i).abs() > 1e-9 && (!curved || corner[ring[k]])
        };
        let first = (0..n).find(|k| sharp(*k));
        let from = first.unwrap_or(0);
        let mut pen = Pen { out, start: None, last: Point::ZERO, held: None };
        if let Some(k) = first {
            pen.line(self.at[ring[k]]);
        }
        for k in (from + usize::from(first.is_some())..from + n).map(|k| k % n) {
            let (p, i, q) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
            let c = self.at[i];
            if !curved {
                pen.line(c);
                continue;
            }
            let (a, b) = (self.at[p].midpoint(c), c.midpoint(self.at[q]));
            pen.line(a);
            match through[i] {
                Some((s, t)) if !corner[i] => {
                    if (p, q) == (s, t) || (q, p) == (s, t) {
                        pen.quad(c, b);
                    } else {
                        // The third way leaves from the curve of the two.
                        let on = ((self.at[s].to_vec2() + self.at[t].to_vec2() + c.to_vec2() * 6.0) / 8.0).to_point();
                        if p == s || p == t {
                            pen.quad(a.midpoint(c), on);
                            pen.line(b);
                        } else {
                            pen.line(on);
                            pen.quad(c.midpoint(b), b);
                        }
                    }
                }
                _ => {
                    pen.line(c);
                    pen.line(b);
                }
            }
        }
        if let Some(k) = first {
            pen.line(self.at[ring[k]]);
        }
        pen.close();
    }
}

/// Writes a ring, lines that go on straight made one.
struct Pen<'a> {
    out: &'a mut BezPath,
    start: Option<Point>,
    last: Point,
    held: Option<Point>,
}

impl Pen<'_> {
    fn line(&mut self, p: Point) {
        if self.start.is_none() {
            self.out.move_to(p);
            (self.start, self.last) = (Some(p), p);
            return;
        }
        if let Some(h) = self.held {
            let (u, v) = (h - self.last, p - h);
            if u.cross(v).abs() > 1e-9 || u.dot(v) < 0.0 {
                self.put();
            }
        }
        if (p - self.last).hypot() > 1e-9 {
            self.held = Some(p);
        }
    }
    fn put(&mut self) {
        if let Some(h) = self.held.take() {
            self.out.line_to(h);
            self.last = h;
        }
    }
    fn quad(&mut self, c: Point, p: Point) {
        let from = self.held.unwrap_or(self.last);
        if (c - from).cross(p - c).abs() < 1e-9 {
            self.line(p);
            return;
        }
        self.put();
        self.out.quad_to(c, p);
        self.last = p;
    }
    fn close(&mut self) {
        if let (Some(h), Some(s)) = (self.held, self.start) {
            if (h - s).hypot() < 1e-9 {
                self.held = None;
            }
        }
        self.put();
        self.out.close_path();
    }
}

/// The picture's areas, largest first, over the unit square (y down).
/// None when it has too many pixels.
pub fn areas_of(img: &RgbaImage, s: &Settings) -> Option<Vec<(Px, BezPath)>> {
    let art = Art::read(img)?;
    let g = joins(&art, s);
    let (of, colors) = areas(&art, &g);
    let mut e = Edges::new(&art, &g, &of, s.look);
    let through = e.through();
    let corner = e.corners(&through);
    let curved = s.look == Look::Smooth;
    if curved {
        e.smooth(&through, &corner, s.smooth.clamp(0.0, 100.0) / 100.0 * 0.6);
    }
    let paths = e.outlines(colors.len(), &through, &corner, curved);
    let mut out: Vec<(Px, BezPath)> = Vec::new();
    let mut known: HashMap<Px, usize> = HashMap::new();
    for (c, p) in colors.into_iter().zip(paths) {
        match known.get(&c) {
            Some(i) if s.by_color => out[*i].1.extend(p),
            _ => {
                known.insert(c, out.len());
                out.push((c, p));
            }
        }
    }
    let unit = Affine::scale_non_uniform(1.0 / art.w as f64, 1.0 / art.h as f64);
    let size = |p: &BezPath| kurbo::Shape::area(p).abs();
    out.sort_by(|a, b| size(&b.1).total_cmp(&size(&a.1)));
    out.iter_mut().for_each(|a| a.1.apply_affine(unit));
    Some(out)
}

/// The areas as objects over `rect`.
pub fn objects(found: Vec<(Px, BezPath)>, s: &Settings, rect: Rect, id: &mut dyn FnMut() -> ShapeId) -> Vec<Shape> {
    let place = Affine::translate((rect.x0, rect.y1)) * Affine::scale_non_uniform(rect.width(), -rect.height());
    found
        .into_iter()
        .map(|(c, path)| {
            let mut o = Shape::new(id(), ShapeKind::Path { path: place * path, closed: true });
            let color = tracedraw_core::Color::rgb8(c[0], c[1], c[2]);
            o.fill = Fill::Solid(color);
            o.fill_rule = FillRule::EvenOdd;
            o.opacity = f64::from(c[3]) / 255.0;
            o.stroke = (s.cover && c[3] == 255).then(|| Stroke {
                color,
                width: rect.width().min(rect.height()) / 2000.0,
                join: tracedraw_core::LineJoin::Round,
                ..Default::default()
            });
            o
        })
        .collect()
}

impl App {
    /// The selected pictures as curves, each a group over its picture (or
    /// in its place), in one undo step.
    pub fn pixel_art_to_curves(&mut self, s: &Settings) {
        self.last_pixel_art = *s;
        let mut cmds = Vec::new();
        let mut made = Vec::new();
        let mut large = false;
        for src in self.selected_shapes() {
            let ShapeKind::Bitmap { rect, png, .. } = &src.kind else { continue };
            let Some(img) = crate::bitmap_fx::decode(png) else { continue };
            let Some(found) = areas_of(&img, s) else {
                large = true;
                continue;
            };
            let children = objects(found, s, *rect, &mut || self.engine.new_shape_id());
            if children.is_empty() {
                continue;
            }
            let gid = self.engine.new_shape_id();
            let mut group = Shape::new(gid, ShapeKind::Group { children });
            group.transform = src.transform;
            group.name = Some(tr("pixel_art.name"));
            let Some(layer) = self.doc().shape(src.id).map(|(l, _)| l.id).ok().or_else(|| self.active_layer()) else {
                continue;
            };
            cmds.push(Command::AddShape { layer, shape: group });
            cmds.push(Command::PlaceBeside { shapes: vec![gid], reference: src.id, in_front: true });
            if s.delete_original {
                cmds.push(Command::DeleteShapes { shapes: vec![src.id] });
            }
            made.push(gid);
        }
        if large {
            self.status = tr("pixel_art.too_large");
        }
        if made.is_empty() {
            return;
        }
        match self.engine.run_batch("Pixel Art to Curves", &cmds) {
            Ok(_) => self.select(made),
            Err(e) => self.status = e.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::Shape as _;

    fn art(rows: &[&str], step: u32) -> RgbaImage {
        let (w, h) = (rows[0].len() as u32, rows.len() as u32);
        RgbaImage::from_fn(w * step, h * step, |x, y| {
            image::Rgba(match rows[(y / step) as usize].as_bytes()[(x / step) as usize] {
                b'#' => [0, 0, 0, 255],
                b'r' => [220, 30, 30, 255],
                b'g' => [30, 160, 60, 255],
                b'w' => [255; 4],
                _ => [0; 4],
            })
        })
    }

    const FACE: [&str; 12] = [
        "....####....",
        "..##rrrr##..",
        ".#rrrrrrrr#.",
        ".#rr#rr#rr#.",
        "#rrr#rr#rrr#",
        "#rrrrrrrrrr#",
        "#rr#rrrr#rr#",
        "#rrr####rrr#",
        ".#rrrrrrrr#.",
        ".#gggggggg#.",
        "..##gggg##..",
        "....####....",
    ];

    #[test]
    fn areas_share_their_edges_and_cover_what_the_pixels_do() {
        for look in Look::ALL {
            let s = Settings { look, ..Default::default() };
            let img = art(&FACE, 1);
            let found = areas_of(&img, &s).expect("small");
            assert_eq!(found.len(), 3, "{look:?}");
            // Together they leave no gap: their sizes add up to the
            // outer outline's.
            let all: f64 = found.iter().map(|f| f.1.area().abs()).sum::<f64>() * 144.0;
            let solid = FACE.iter().flat_map(|r| r.bytes()).filter(|b| *b != b'.').count() as f64;
            assert!((all - solid).abs() < if look == Look::Squares { 1e-6 } else { 6.0 }, "{look:?}: {all} {solid}");
        }
    }

    #[test]
    fn an_enlarged_picture_reads_as_the_small_one() {
        let s = Settings::default();
        assert_eq!(areas_of(&art(&FACE, 1), &s), areas_of(&art(&FACE, 7), &s));
    }

    #[test]
    fn a_thin_slanted_line_stays_whole_and_a_block_keeps_its_corners() {
        let s = Settings::default();
        let line = areas_of(&art(&["#wwww", "w#www", "ww#ww", "www#w", "wwww#"], 1), &s).expect("small");
        let black = line.iter().find(|a| a.0[0] == 0).expect("line");
        assert_eq!(black.1.subpaths().count(), 1);
        let block = areas_of(&art(&["......", ".####.", ".####.", ".####.", "......"], 1), &s).expect("small");
        assert_eq!(block.len(), 1);
        assert!((block[0].1.area().abs() * 30.0 - 12.0).abs() < 1e-6);
        assert_eq!(block[0].1.elements().len(), 5, "{:?}", block[0].1);
    }

    #[test]
    fn the_command_makes_one_group_in_one_step() {
        let mut app = App::headless();
        let img = art(&FACE, 4);
        let png = tracedraw_io::svg::encode_png(48, 48, img.as_raw());
        let id = app
            .new_shape(ShapeKind::Bitmap {
                rect: Rect::new(10.0, 10.0, 34.0, 34.0),
                width_px: 48,
                height_px: 48,
                png: png.into(),
                fx: None,
            })
            .expect("picture");
        app.select(vec![id]);
        app.pixel_art_to_curves(&Settings::default());
        let made = app.selected_shapes();
        assert_eq!(made.len(), 1);
        let ShapeKind::Group { children } = &made[0].kind else { panic!("group") };
        assert_eq!(children.len(), 3);
        let b = made[0].bounds();
        assert!((b.center() - Point::new(22.0, 22.0)).hypot() < 0.3, "{b:?}");
        app.undo();
        assert!(app.doc().shape(made[0].id).is_err());
        // In a group that was turned: beside the picture, in that group.
        app.new_shape(ShapeKind::Rect { rect: Rect::new(60.0, 0.0, 70.0, 10.0), radius: 0.0, corners: Default::default() }).expect("rectangle");
        app.select_all();
        app.group_selection();
        let group = app.selection[0];
        app.run(Command::TransformShapes { shapes: vec![group], transform: kurbo::Affine::rotate(0.3) });
        app.select(vec![id]);
        let at = app.selected_shapes()[0].bounds().center();
        app.pixel_art_to_curves(&Settings { delete_original: true, ..Default::default() });
        let made = app.selected_shapes();
        assert_eq!(app.doc().ancestors(made[0].id), vec![group]);
        assert!((made[0].bounds().center() - at).hypot() < 0.3);
        if let Some(dir) = std::env::var_os("PIXEL_OUT") {
            let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 3.2 2.1' width='1280' height='840'>");
            let step = ["#.......", "##......", ".###....", "...####.", "......##", ".rr...g.", "r..r.g.g", ".rr...g."];
            for (row, art) in [art(&FACE, 1), art(&step, 1)].iter().enumerate() {
                for (col, look) in Look::ALL.iter().enumerate() {
                    for (c, p) in areas_of(art, &Settings { look: *look, ..Default::default() }).expect("small") {
                        svg += &format!("<path transform='translate({} {})' fill='rgb({},{},{})' fill-rule='evenodd' d='{}'/>", col as f64 * 1.05, row as f64 * 1.05, c[0], c[1], c[2], p.to_svg());
                    }
                }
            }
            std::fs::write(std::path::Path::new(&dir).join("p.svg"), svg + "</svg>").expect("written");
        }
    }
}
