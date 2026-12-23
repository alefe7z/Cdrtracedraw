//! View > Colour Blindness: the drawing window as people with a colour
//! vision deficiency see it, over every colour, picture and effect. The
//! drawing itself is not changed, nor what is printed or exported.
//!
//! The matrices are those Machado, Oliveira and Fernandes published in
//! 2009 ("A Physiologically-based Model for Simulation of Color Vision
//! Deficiency"), for linear red, green and blue.

use crate::app::App;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Sight {
    #[default]
    Normal,
    /// No red cones; weak ones.
    Protanopia,
    Protanomaly,
    /// No green cones; weak ones.
    Deuteranopia,
    Deuteranomaly,
    /// No blue cones; weak ones.
    Tritanopia,
    Tritanomaly,
    /// No colours at all.
    Achromatopsia,
}

impl Sight {
    /// As View > Colour Blindness lists them, with the end of their keys.
    pub const ALL: [(Sight, &'static str); 8] = [
        (Sight::Normal, "menu.view.sight.normal"),
        (Sight::Deuteranomaly, "menu.view.sight.deuteranomaly"),
        (Sight::Deuteranopia, "menu.view.sight.deuteranopia"),
        (Sight::Protanomaly, "menu.view.sight.protanomaly"),
        (Sight::Protanopia, "menu.view.sight.protanopia"),
        (Sight::Tritanomaly, "menu.view.sight.tritanomaly"),
        (Sight::Tritanopia, "menu.view.sight.tritanopia"),
        (Sight::Achromatopsia, "menu.view.sight.achromatopsia"),
    ];

    fn matrix(self) -> Option<[[f32; 3]; 3]> {
        Some(match self {
            Sight::Normal => return None,
            Sight::Protanopia => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Sight::Protanomaly => [
                [0.458064, 0.679578, -0.137642],
                [0.092785, 0.846313, 0.060902],
                [-0.007494, -0.016807, 1.024301],
            ],
            Sight::Deuteranopia => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Sight::Deuteranomaly => [
                [0.547494, 0.607765, -0.155259],
                [0.181692, 0.781742, 0.036566],
                [-0.010410, 0.027275, 0.983136],
            ],
            Sight::Tritanopia => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
            Sight::Tritanomaly => [
                [1.017277, 0.027029, -0.044306],
                [-0.006113, 0.958479, 0.047634],
                [0.006379, 0.248708, 0.744913],
            ],
            // How light each colour is.
            Sight::Achromatopsia => [[0.2126, 0.7152, 0.0722]; 3],
        })
    }

    /// `rgb` (0 to 1, as the screen takes it) as this sight sees it.
    pub fn see(self, rgb: [f32; 3]) -> [f32; 3] {
        let Some(m) = self.matrix() else { return rgb };
        let light = rgb.map(|v| {
            let v = v.clamp(0.0, 1.0);
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        });
        m.map(|row| {
            let v = (row[0] * light[0] + row[1] * light[1] + row[2] * light[2]).clamp(0.0, 1.0);
            if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        })
    }
}

/// How the screen's colours are changed before they show: as they print
/// (Proof Colours) and as a sight sees them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    pub proof: bool,
    pub sight: Sight,
}

impl Shown {
    pub fn is_plain(self) -> bool {
        self == Shown::default()
    }
}

impl From<bool> for Shown {
    fn from(proof: bool) -> Self {
        Shown { proof, sight: Sight::Normal }
    }
}

impl App {
    /// The colours of the drawing window as View has them.
    pub fn shown_colors(&self) -> Shown {
        Shown { proof: self.proof_colors, sight: self.sight }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greys_stay_and_the_confused_colours_come_together() {
        let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>();
        for (s, _) in Sight::ALL {
            for v in [0.0, 0.25, 0.6, 1.0] {
                assert!(far(s.see([v; 3]), [v; 3]) < 0.01, "{s:?} {v}");
            }
        }
        let (red, green) = ([0.8, 0.3, 0.1], [0.45, 0.5, 0.1]);
        let was = far(red, green);
        assert!(far(Sight::Deuteranopia.see(red), Sight::Deuteranopia.see(green)) < was * 0.5);
        let weak = far(Sight::Deuteranomaly.see(red), Sight::Deuteranomaly.see(green));
        assert!(weak < was && weak > far(Sight::Deuteranopia.see(red), Sight::Deuteranopia.see(green)));
        let g = Sight::Achromatopsia.see([1.0, 0.0, 0.0]);
        assert!(g[0] == g[1] && g[1] == g[2]);
        assert_eq!(Sight::Normal.see(red), red);
    }
}
