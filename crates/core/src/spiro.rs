//! Spiro curves: a smooth curve through the nodes made of pieces of the
//! Euler spiral, whose bend grows evenly along it, so that the bend
//! never jumps at a node. Worked out from the geometry of the spiral: a
//! piece is set by the angles it makes with its chord at both ends, and
//! the directions at the nodes are moved until the bend on both sides of
//! every node is the same.

use crate::geometry::{BezPath, Point, Vec2};
use std::f64::consts::{PI, TAU};

/// An angle brought within half a turn of 0.
fn near(a: f64) -> f64 {
    let r = (a + PI).rem_euclid(TAU) - PI;
    if r.is_finite() {
        r
    } else {
        0.0
    }
}

/// A piece one unit long along the spiral: its direction at `s` from the
/// middle is `k0 s + k1 s² / 2`.
#[derive(Clone, Copy)]
struct Piece {
    k0: f64,
    k1: f64,
    /// The chord: its length and direction.
    chord: f64,
    turn: f64,
}

/// The way from `a` to `b` along the unit piece.
fn way(k0: f64, k1: f64, a: f64, b: f64) -> Vec2 {
    // Gauss-Legendre, five points, on parts that turn little.
    const X: [f64; 5] = [
        0.0,
        0.538_469_310_105_683_1,
        -0.538_469_310_105_683_1,
        0.906_179_845_938_664,
        -0.906_179_845_938_664,
    ];
    const W: [f64; 5] = [
        0.568_888_888_888_888_9,
        0.478_628_670_499_366_5,
        0.478_628_670_499_366_5,
        0.236_926_885_056_189_1,
        0.236_926_885_056_189_1,
    ];
    let n = ((k0.abs() + k1.abs() / 2.0) * (b - a)).ceil().clamp(1.0, 24.0) as usize;
    let h = (b - a) / n as f64;
    let mut v = Vec2::ZERO;
    for i in 0..n {
        let m = a + h * (i as f64 + 0.5);
        for (x, w) in X.iter().zip(W) {
            let s = m + x * h / 2.0;
            v += Vec2::from_angle(k0 * s + k1 * s * s / 2.0) * (w * h / 2.0);
        }
    }
    v
}

impl Piece {
    fn new(k0: f64, k1: f64) -> Piece {
        let v = way(k0, k1, -0.5, 0.5);
        Piece {
            k0,
            k1,
            chord: v.hypot().max(1e-6),
            turn: v.atan2(),
        }
    }

    /// The piece that leaves its chord by `-a` and meets it by `b`
    /// (directions against the chord's at the start and the end).
    fn between(a: f64, b: f64) -> Piece {
        // Over the piece the direction turns by k0 = b - a; what is left,
        // a + b, sets how the bend grows.
        let (k0, sum) = (b - a, a + b);
        let miss = |p: &Piece| p.k1 / 4.0 - 2.0 * p.turn - sum;
        let mut p0 = Piece::new(k0, 0.0);
        let mut e0 = miss(&p0);
        let mut p1 = Piece::new(k0, 6.0 * sum);
        for _ in 0..12 {
            let e1 = miss(&p1);
            if e1.abs() < 1e-11 || (e1 - e0).abs() < 1e-15 {
                break;
            }
            let k = p1.k1 - e1 * (p1.k1 - p0.k1) / (e1 - e0);
            p0 = p1;
            e0 = e1;
            p1 = Piece::new(k0, if k.is_finite() { k.clamp(-60.0, 60.0) } else { 6.0 * sum });
        }
        p1
    }

    /// The bend at the start and the end of a piece with chord `l` long.
    fn bends(&self, l: f64) -> (f64, f64) {
        let size = l / self.chord;
        ((self.k0 - self.k1 / 2.0) / size, (self.k0 + self.k1 / 2.0) / size)
    }
}

/// The spiro curve through `pts`; `closed` joins its ends smoothly.
pub fn through(pts: &[Point], closed: bool) -> BezPath {
    let mut q: Vec<Point> = Vec::with_capacity(pts.len());
    for p in pts {
        if q.last().is_none_or(|l| l.distance(*p) > 1e-9) {
            q.push(*p);
        }
    }
    while closed && q.len() > 1 && q[0].distance(q[q.len() - 1]) <= 1e-9 {
        q.pop();
    }
    let n = q.len();
    let mut out = BezPath::new();
    let Some(first) = q.first() else { return out };
    out.move_to(*first);
    if n < 3 {
        if n == 2 {
            out.line_to(q[1]);
        }
        if closed {
            out.close_path();
        }
        return out;
    }
    let segs = if closed { n } else { n - 1 };
    let chord: Vec<Vec2> = (0..segs).map(|i| q[(i + 1) % n] - q[i]).collect();
    let len: Vec<f64> = chord.iter().map(|c| c.hypot()).collect();
    let dir: Vec<f64> = chord.iter().map(|c| c.atan2()).collect();
    // Begin with the circle through each node and its neighbours.
    let mut way_at: Vec<f64> = (0..n)
        .map(|i| {
            if !closed && i == 0 {
                return dir[0];
            }
            if !closed && i == n - 1 {
                return dir[n - 2];
            }
            let (l, r) = ((i + segs - 1) % segs, i % segs);
            dir[l] + near(dir[r] - dir[l]) * len[r] / (len[l] + len[r])
        })
        .collect();
    let ends = |w: &[f64], s: usize| (near(w[s] - dir[s]), near(w[(s + 1) % n] - dir[s]));
    // The jump of the bend at a node.
    let jump = |w: &[f64], i: usize| -> f64 {
        let (l, r) = ((i + segs - 1) % segs, i % segs);
        let (la, lb) = ends(w, l);
        let (ra, rb) = ends(w, r);
        Piece::between(ra, rb).bends(len[r]).0 - Piece::between(la, lb).bends(len[l]).1
    };
    for _ in 0..200 {
        let mut most: f64 = 0.0;
        if !closed {
            // The end pieces are arcs of circles.
            way_at[0] = dir[0] - near(way_at[1] - dir[0]);
            way_at[n - 1] = dir[n - 2] - near(way_at[n - 2] - dir[n - 2]);
        }
        let inner = if closed { 0..n } else { 1..n - 1 };
        for i in inner {
            const D: f64 = 1e-5;
            let e = jump(&way_at, i);
            let was = way_at[i];
            way_at[i] = was + D;
            let slope = (jump(&way_at, i) - e) / D;
            let step = if slope.abs() > 1e-12 { (-e / slope).clamp(-0.5, 0.5) } else { 0.0 };
            way_at[i] = if step.is_finite() { was + step } else { was };
            most = most.max(step.abs());
        }
        if most < 1e-7 {
            break;
        }
    }
    for s in 0..segs {
        let (a, b) = ends(&way_at, s);
        let p = Piece::between(a, b);
        let size = len[s] / p.chord;
        let turn = dir[s] - p.turn;
        let bend = p.k0.abs() + p.k1.abs() / 2.0;
        let parts = (bend / 0.7).ceil().clamp(1.0, 24.0) as usize;
        let angle = |t: f64| turn + p.k0 * t + p.k1 * t * t / 2.0;
        let mut from = q[s];
        for i in 0..parts {
            let t0 = i as f64 / parts as f64 - 0.5;
            let t1 = (i + 1) as f64 / parts as f64 - 0.5;
            let step = way(p.k0, p.k1, t0, t1) * size;
            let step = Vec2::from_angle(turn).x * step
                + Vec2::from_angle(turn).y * Vec2::new(-step.y, step.x);
            let to = if i + 1 == parts { q[(s + 1) % n] } else { from + step };
            let (d0, d1) = (angle(t0), angle(t1));
            let arm = (to - from).hypot() * 2.0 / 3.0 / (1.0 + ((d1 - d0) / 2.0).cos()).max(0.2);
            out.curve_to(from + Vec2::from_angle(d0) * arm, to - Vec2::from_angle(d1) * arm, to);
            from = to;
        }
    }
    if closed {
        out.close_path();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{ParamCurve, ParamCurveDeriv, PathSeg};
    use kurbo::ParamCurveCurvature as _;

    fn bend(s: &PathSeg, t: f64) -> f64 {
        s.to_cubic().curvature(t)
    }

    #[test]
    fn nodes_on_a_circle_give_the_circle() {
        for (n, open) in [(3, false), (4, false), (7, false), (5, true)] {
            let pts: Vec<Point> = (0..n)
                .map(|i| Point::ORIGIN + Vec2::from_angle(i as f64 * TAU / n as f64 * if open { 0.6 } else { 1.0 }) * 10.0)
                .collect();
            for s in through(&pts, !open).segments() {
                for t in [0.0, 0.3, 0.7, 1.0] {
                    let r = s.eval(t).to_vec2().hypot();
                    assert!((r - 10.0).abs() < 0.01, "{n} {open}: {r}");
                }
            }
        }
    }

    #[test]
    fn the_curve_meets_every_node_and_its_bend_never_jumps() {
        let pts = [(0.0, 0.0), (20.0, 15.0), (45.0, 5.0), (60.0, 30.0), (20.0, 50.0), (5.0, 30.0)]
            .map(|p| Point::new(p.0, p.1));
        for closed in [false, true] {
            let path = through(&pts, closed);
            assert!(path.is_finite());
            let segs: Vec<PathSeg> = path.segments().collect();
            for p in pts {
                let d = segs
                    .iter()
                    .flat_map(|s| [s.start().distance(p), s.end().distance(p)])
                    .fold(f64::INFINITY, f64::min);
                assert!(d < 1e-6);
            }
            for w in segs.windows(2) {
                let (a, b) = (w[0].to_cubic().deriv().eval(1.0), w[1].to_cubic().deriv().eval(0.0));
                assert!(near(a.to_vec2().atan2() - b.to_vec2().atan2()).abs() < 1e-3);
                assert!((bend(&w[0], 1.0) - bend(&w[1], 0.0)).abs() < 0.02);
            }
        }
    }

    #[test]
    fn hard_cases_stay_finite() {
        let p = |v: &[(f64, f64)]| v.iter().map(|q| Point::new(q.0, q.1)).collect::<Vec<_>>();
        for v in [
            p(&[]),
            p(&[(1.0, 1.0)]),
            p(&[(0.0, 0.0), (0.0, 0.0), (0.0, 0.0)]),
            p(&[(0.0, 0.0), (10.0, 0.0), (0.0, 0.0), (10.0, 0.0)]),
            p(&[(0.0, 0.0), (10.0, 0.0), (10.001, 0.0), (0.0, 0.1), (900.0, 1.0)]),
        ] {
            for closed in [false, true] {
                assert!(through(&v, closed).is_finite());
            }
        }
    }
}
