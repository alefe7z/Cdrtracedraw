//! Transition math adapted to f64 from Godot 4.4 Math::ease and Bevy
//! v0.16.1 easing_functions. See THIRD_PARTY_MOTION.md for MIT notices.
use super::{ease, Clip, Pose};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub(super) enum Timing {
    #[default]
    Curve,
    Hold,
    Power(f64),
    Bounce,
    BounceIn,
    BounceBoth,
}
fn power(t: f64, c: f64) -> f64 {
    if c > 0.0 && c < 1.0 {
        1.0 - (1.0 - t).powf(1.0 / c)
    } else if c >= 1.0 {
        t.powf(c)
    } else if c < 0.0 && t < 0.5 {
        (2.0 * t).powf(-c) * 0.5
    } else if c < 0.0 {
        1.0 - (2.0 * (1.0 - t)).powf(-c) * 0.5
    } else {
        0.0
    }
}
fn bounce(t: f64) -> f64 {
    let v = if t < 4. / 11. {
        121. * t * t / 16.
    } else if t < 8. / 11. {
        363. / 40. * t * t - 99. / 10. * t + 17. / 5.
    } else if t < 9. / 10. {
        4356. / 361. * t * t - 35442. / 1805. * t + 16061. / 1805.
    } else {
        54. / 5. * t * t - 513. / 25. * t + 268. / 25.
    };
    v.clamp(0., 1.)
}
impl Pose {
    pub(super) fn progress(&self, t: f64) -> f64 {
        if t <= 0. || t >= 1. {
            return t.clamp(0., 1.);
        }
        match self.timing {
            Timing::Curve if self.smooth => ease(t, self.handles.unwrap_or([0., 1.])),
            Timing::Curve => t,
            Timing::Hold => 0.,
            Timing::Power(c) => power(t, c),
            Timing::Bounce => bounce(t),
            Timing::BounceIn => 1. - bounce(1. - t),
            Timing::BounceBoth if t < 0.5 => (1. - bounce(1. - 2. * t)) * 0.5,
            Timing::BounceBoth => (1. + bounce(2. * t - 1.)) * 0.5,
        }
    }
}
impl Clip {
    // Reflect time at both ends as in Rive LinearAnimationInstance.
    // Integer phase handles skipped frames without iterating over cycles.
    pub(super) fn sequence(&self) -> impl Iterator<Item = u32> {
        (0..=self.end).chain((1..if self.ping_pong { self.end } else { 1 }).rev())
    }
    pub(super) fn advance(&self, frame: u32, reverse: bool, steps: u32) -> (u32, bool, bool) {
        let end = self.end.max(1);
        let frame = frame.min(end);
        if self.ping_pong && self.repeat {
            let period = 2 * end;
            let phase = if reverse { period - frame } else { frame };
            let next = (phase + steps % period) % period;
            (next.min(period - next), next >= end, true)
        } else if self.repeat {
            ((frame + steps % (end + 1)) % (end + 1), false, true)
        } else {
            let next = frame.saturating_add(steps);
            (next.min(end), false, next <= end)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::Track;
    use super::*;
    #[test]
    fn curves_and_legacy() {
        let mut t = Track::default();
        let a: Pose =
            serde_json::from_str(r#"{"x":0,"y":0,"deg":0,"scale":100,"alpha":100,"smooth":true}"#)
                .unwrap();
        t.keys.insert(0, a);
        t.keys.insert(
            8,
            Pose {
                x: 100.,
                ..Default::default()
            },
        );
        assert_eq!(t.at(2).x, 15.625);
        for (style, expected) in [
            (Timing::Hold, 0.),
            (Timing::Power(-2.), 12.5),
            (Timing::Power(2.), 6.25),
            (Timing::Power(0.5), 43.75),
        ] {
            t.keys.get_mut(&0).unwrap().timing = style;
            assert_eq!(t.at(2).x, expected);
            assert_eq!(t.at(8).x, 100.);
        }
        for style in [Timing::Bounce, Timing::BounceIn, Timing::BounceBoth] {
            let pose = Pose { timing: style, ..a };
            for i in 0..=500 {
                assert!((0.0..=1.0).contains(&pose.progress(i as f64 / 500.)));
            }
            let copy: Pose = serde_json::from_str(&serde_json::to_string(&pose).unwrap()).unwrap();
            assert_eq!(copy, pose);
        }
        assert!(bounce(0.4) > bounce(0.5));
    }
    #[test]
    fn reflected_playback_matches_export() {
        let mut c = Clip {
            end: 3,
            ping_pong: true,
            ..Default::default()
        };
        let seq = c.sequence().collect::<Vec<_>>();
        assert_eq!(seq, [0, 1, 2, 3, 2, 1]);
        for i in 0..40 {
            assert_eq!(c.advance(0, false, i).0, seq[i as usize % 6]);
        }
        assert_eq!(c.advance(2, true, 3), (1, false, true));
        c.repeat = false;
        c.ping_pong = false;
        assert_eq!(c.advance(2, false, 4), (3, false, false));
    }
}
