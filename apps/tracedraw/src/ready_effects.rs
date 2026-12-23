//! Effects > Ready Effects: looks made of several bitmap and live effects
//! put on an object with one click (metals, glass, neon, paper, painting,
//! old prints and others). Nothing is baked: every part is an ordinary
//! effect of the object that the Effects docker lists, edits, hides and
//! removes. Sizes follow the object. See docs/behavior/ready-effects.md.

use crate::app::App;
use crate::fx::preview::FxTarget;
use tracedraw_core::geometry::Vec2;
use tracedraw_core::live::{Effect, MergeMode};
use tracedraw_core::{BitmapEffect, Color, Command, Shape, ShapeId};

/// A setting of a bitmap effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum V {
    /// This value.
    Is(f64),
    /// Pixels, as a percent of the object's smaller side.
    Part(f64),
}
use V::{Is, Part};

type Step = (&'static str, &'static [(&'static str, V)]);

/// A ready effect.
#[derive(Debug)]
pub struct Ready {
    /// Its name's key, also its command.
    pub key: &'static str,
    /// The bitmap effects, first to last.
    pub fx: &'static [Step],
    /// The live effects for an object whose smaller side is this long.
    pub look: fn(f64) -> Vec<Effect>,
}

fn hex(v: u32) -> Color {
    Color::rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn glow(inner: bool, color: u32, opacity: f64, blur: f64) -> Effect {
    Effect::Glow {
        inner,
        color: hex(color),
        opacity,
        blur,
        merge: MergeMode::Normal,
    }
}

/// Down and to the right by `by` (the page's y goes up).
fn aside(by: f64) -> Vec2 {
    Vec2::new(by, -by)
}

fn inner(by: f64, color: u32, opacity: f64, blur: f64) -> Effect {
    Effect::InnerShadow {
        offset: aside(by),
        color: hex(color),
        opacity,
        blur,
        merge: MergeMode::Normal,
        spread: 0.0,
    }
}

fn drop(by: f64, color: u32, opacity: f64, blur: f64) -> Effect {
    Effect::OuterShadow {
        offset: aside(by),
        color: hex(color),
        opacity,
        blur,
        merge: MergeMode::Normal,
    }
}

/// A band inside the outline, lit from the upper left; `percent` strong.
fn bev(distance: f64, percent: f64) -> Effect {
    Effect::Bevel {
        distance,
        light_angle: 135.0,
        intensity: percent,
        style: 0,
        shadow_color: Color::BLACK,
        light_color: Color::WHITE,
        level: 3,
        emboss_color: None,
        directional: false,
    }
}

fn over(color: u32, opacity: f64) -> Effect {
    Effect::ColorOverlay {
        color: hex(color),
        opacity,
    }
}

fn grad(from: u32, to: u32, angle: f64, opacity: f64) -> Effect {
    Effect::GradientOverlay {
        from: hex(from),
        to: hex(to),
        angle,
        opacity,
    }
}

fn feather(radius: f64) -> Effect {
    Effect::Feather { radius }
}

fn fill(opacity: f64) -> Effect {
    Effect::FillOpacity { opacity }
}

fn rough(size: f64, detail: u32) -> Effect {
    Effect::Roughen {
        size,
        detail,
        smooth: false,
        seed: 1,
    }
}

/// Every ready effect, in its groups.
#[rustfmt::skip]
pub const GROUPS: &[(&str, &[Ready])] = &[
    ("menu.ready.g_metal", &[
        Ready {
            key: "menu.ready.brushed_steel",
            fx: &[("add_noise", &[("level", Is(40.0)), ("density", Is(80.0))]), ("motion_blur", &[("distance", Part(8.0))])],
            look: |u| vec![grad(0xE4E8EC, 0x7B858F, 60.0, 0.9), bev(0.04 * u, 80.0)],
        },
        Ready {
            key: "menu.ready.pressed_steel",
            fx: &[("add_noise", &[("level", Is(8.0)), ("density", Is(60.0))])],
            look: |u| vec![grad(0xE8ECF0, 0x5D6770, 60.0, 0.9), bev(0.07 * u, 100.0)],
        },
        Ready {
            key: "menu.ready.gold_leaf",
            fx: &[("add_noise", &[("level", Is(12.0)), ("density", Is(60.0))])],
            look: |u| vec![grad(0xFFF1A8, 0xA8701A, 60.0, 0.95), bev(0.05 * u, 85.0)],
        },
        Ready {
            key: "menu.ready.copper",
            fx: &[],
            look: |u| vec![grad(0xF6C39C, 0x7A3A1C, 60.0, 0.9), bev(0.05 * u, 85.0)],
        },
        Ready {
            key: "menu.ready.molten_metal",
            fx: &[("displace", &[("displace_map", Is(0.0)), ("horizontal", Is(6.0)), ("vertical", Is(6.0))]), ("plastic", &[("highlight", Is(80.0)), ("depth", Is(40.0))])],
            look: |u| vec![grad(0xFFD24A, 0xC22A00, 90.0, 0.9), glow(false, 0xFF6A00, 0.8, 0.06 * u)],
        },
        Ready {
            key: "menu.ready.eroded_metal",
            fx: &[("cracked_surface", &[("spacing", Part(8.0))]), ("add_noise", &[("level", Is(20.0)), ("density", Is(50.0))])],
            look: |u| vec![over(0x7C5136, 0.75), bev(0.03 * u, 70.0)],
        },
        Ready {
            key: "menu.ready.shiny_plastic",
            fx: &[("plastic", &[("highlight", Is(70.0)), ("depth", Is(25.0)), ("smoothness", Is(70.0))])],
            look: |u| vec![bev(0.08 * u, 75.0)],
        },
        Ready {
            key: "menu.ready.matte_plastic",
            fx: &[("add_noise", &[("level", Is(6.0)), ("density", Is(60.0))])],
            look: |u| vec![bev(0.1 * u, 40.0), inner(0.0, 0x000000, 0.25, 0.08 * u)],
        },
        Ready {
            key: "menu.ready.raised_button",
            fx: &[],
            look: |u| vec![bev(0.05 * u, 80.0), drop(0.02 * u, 0x000000, 0.45, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.enamel",
            fx: &[],
            look: |u| vec![bev(0.05 * u, 95.0), inner(0.02 * u, 0x000000, 0.35, 0.05 * u), glow(true, 0xFFFFFF, 0.45, 0.05 * u)],
        },
    ]),
    ("menu.ready.g_glass", &[
        Ready {
            key: "menu.ready.jelly",
            fx: &[],
            look: |u| vec![bev(0.12 * u, 90.0), glow(true, 0xFFFFFF, 0.55, 0.08 * u), drop(0.02 * u, 0x000000, 0.3, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.bubble",
            fx: &[],
            look: |u| vec![fill(0.25), glow(true, 0xFFFFFF, 0.9, 0.1 * u), glow(false, 0xFFFFFF, 0.5, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.dark_glass",
            fx: &[],
            look: |u| vec![grad(0x3A4656, 0x05080C, 70.0, 0.8), bev(0.05 * u, 85.0), glow(true, 0x9FC4E8, 0.4, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.ice",
            fx: &[("crystallize", &[("size", Part(5.0))]), ("glass_tiles", &[("width", Part(3.0)), ("height", Part(3.0))])],
            look: |u| vec![grad(0xF4FCFF, 0x7FC6E8, 80.0, 0.85), glow(true, 0xFFFFFF, 0.8, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.cracked_glass",
            fx: &[("stained_glass", &[("size", Part(12.0)), ("solder_width", Is(1.0)), ("solder_color", Is(16777215.0))])],
            look: |u| vec![glow(true, 0xFFFFFF, 0.4, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.stained_window",
            fx: &[("stained_glass", &[("size", Part(10.0)), ("solder_width", Is(3.0)), ("lighting_3d", Is(1.0))])],
            look: |u| vec![inner(0.0, 0x000000, 0.4, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.oil_slick",
            fx: &[("displace", &[("displace_map", Is(1.0)), ("horizontal", Is(20.0)), ("vertical", Is(20.0))]), ("psychedelic", &[("level", Is(90.0))])],
            look: |u| vec![bev(0.05 * u, 60.0)],
        },
        Ready {
            key: "menu.ready.wet_drip",
            fx: &[("wet_paint", &[("percentage", Is(60.0)), ("wetness", Is(70.0))])],
            look: |u| vec![bev(0.03 * u, 70.0)],
        },
    ]),
    ("menu.ready.g_light", &[
        Ready {
            key: "menu.ready.neon_sign",
            fx: &[],
            look: |u| vec![over(0x0A1024, 1.0), inner(0.0, 0x37D5FF, 1.0, 0.05 * u), glow(false, 0x37D5FF, 0.95, 0.08 * u)],
        },
        Ready {
            key: "menu.ready.neon_pink",
            fx: &[],
            look: |u| vec![glow(false, 0xFF2E9A, 0.95, 0.1 * u), glow(true, 0xFFC4E4, 0.8, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.fire",
            fx: &[("wind", &[("strength", Is(40.0)), ("direction", Is(90.0))])],
            look: |u| vec![grad(0xFFE45C, 0xD11F00, 90.0, 0.75), glow(false, 0xFF7A00, 0.9, 0.1 * u)],
        },
        Ready {
            key: "menu.ready.halo",
            fx: &[],
            look: |u| vec![glow(false, 0xFFF3B0, 0.95, 0.14 * u)],
        },
        Ready {
            key: "menu.ready.bloom_soft",
            fx: &[("bloom", &[("threshold", Is(120.0)), ("radius", Part(5.0)), ("intensity", Is(120.0))])],
            look: |u| vec![glow(false, 0xFFFFFF, 0.5, 0.06 * u)],
        },
        Ready {
            key: "menu.ready.sun_rays",
            fx: &[("light_rays", &[("threshold", Is(90.0)), ("intensity", Is(120.0)), ("length", Is(70.0))])],
            look: |u| vec![glow(false, 0xFFF2CC, 0.7, 0.06 * u)],
        },
        Ready {
            key: "menu.ready.black_light",
            fx: &[("invert_colors", &[]), ("colorize", &[("hue", Is(275.0)), ("saturation", Is(80.0))])],
            look: |u| vec![glow(false, 0x8A2BFF, 0.9, 0.08 * u)],
        },
        Ready {
            key: "menu.ready.warm_inside",
            fx: &[],
            look: |u| vec![glow(true, 0xFFB03A, 0.95, 0.12 * u), glow(true, 0xFFF0B0, 0.6, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.cool_outside",
            fx: &[],
            look: |u| vec![glow(false, 0x4FA8FF, 0.9, 0.1 * u), inner(0.0, 0x0B3A78, 0.4, 0.05 * u)],
        },
    ]),
    ("menu.ready.g_shadow", &[
        Ready {
            key: "menu.ready.inset",
            fx: &[],
            look: |u| vec![inner(0.03 * u, 0x000000, 0.65, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.in_and_out",
            fx: &[],
            look: |u| vec![inner(0.025 * u, 0x000000, 0.5, 0.04 * u), drop(0.025 * u, 0x000000, 0.5, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.paper_cutout",
            fx: &[],
            look: |u| vec![fill(0.0), inner(0.03 * u, 0x000000, 0.75, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.floating",
            fx: &[],
            look: |u| vec![drop(0.09 * u, 0x000000, 0.35, 0.1 * u)],
        },
        Ready {
            key: "menu.ready.hard_shadow",
            fx: &[],
            look: |u| vec![drop(0.04 * u, 0x000000, 1.0, 0.0)],
        },
        Ready {
            key: "menu.ready.dark_and_glow",
            fx: &[],
            look: |u| vec![over(0x101418, 0.65), glow(false, 0xFFFFFF, 0.9, 0.08 * u)],
        },
        Ready {
            key: "menu.ready.apparition",
            fx: &[("gaussian_blur", &[("radius", Part(1.0))])],
            look: |u| vec![feather(0.08 * u), glow(false, 0xFFFFFF, 0.6, 0.08 * u)],
        },
        Ready {
            key: "menu.ready.soft_edges",
            fx: &[],
            look: |u| vec![feather(0.1 * u)],
        },
    ]),
    ("menu.ready.g_surface", &[
        Ready {
            key: "menu.ready.marble",
            fx: &[("cracked_surface", &[("spacing", Part(16.0)), ("depth", Is(2.0))]), ("soften", &[("percentage", Is(60.0))])],
            look: |u| vec![grad(0xFFFFFF, 0xC9CED6, 45.0, 0.9), bev(0.03 * u, 55.0)],
        },
        Ready {
            key: "menu.ready.stone_wall",
            fx: &[("cobblestone", &[("size", Part(8.0)), ("spacing", Part(1.0))])],
            look: |_| vec![over(0x9A9286, 0.85)],
        },
        Ready {
            key: "menu.ready.bark",
            fx: &[("bump_map", &[("bump_source", Is(4.0)), ("depth", Is(35.0)), ("smoothness", Is(20.0))]), ("motion_blur", &[("distance", Part(4.0)), ("direction", Is(90.0))])],
            look: |_| vec![over(0x6B4826, 0.9)],
        },
        Ready {
            key: "menu.ready.wood",
            fx: &[("add_noise", &[("level", Is(60.0)), ("density", Is(70.0))]), ("motion_blur", &[("distance", Part(14.0))]), ("ripple", &[("period", Is(40.0)), ("amplitude", Is(2.0))])],
            look: |u| vec![over(0xB87A3C, 0.9), bev(0.02 * u, 50.0)],
        },
        Ready {
            key: "menu.ready.lava",
            fx: &[("cracked_surface", &[("spacing", Part(9.0)), ("depth", Is(8.0))])],
            look: |u| vec![grad(0xFF8A1A, 0x7A1400, 90.0, 0.9), glow(false, 0xFF4400, 0.7, 0.06 * u)],
        },
        Ready {
            key: "menu.ready.lizard_skin",
            fx: &[("cobblestone", &[("size", Part(5.0)), ("spacing", Is(1.0)), ("coarseness", Is(20.0))])],
            look: |_| vec![over(0x5E8F34, 0.8)],
        },
        Ready {
            key: "menu.ready.leather",
            fx: &[("bump_map", &[("bump_source", Is(4.0)), ("depth", Is(20.0)), ("smoothness", Is(60.0))])],
            look: |u| vec![over(0x7A4A2A, 0.9), bev(0.04 * u, 55.0)],
        },
        Ready {
            key: "menu.ready.plaster",
            fx: &[("bump_map", &[("bump_source", Is(4.0)), ("depth", Is(12.0)), ("smoothness", Is(40.0))])],
            look: |u| vec![over(0xEDE9DF, 0.9), bev(0.03 * u, 50.0)],
        },
        Ready {
            key: "menu.ready.bumpy",
            fx: &[("bump_map", &[("bump_source", Is(2.0)), ("depth", Is(15.0)), ("smoothness", Is(70.0))])],
            look: |u| vec![bev(0.04 * u, 60.0)],
        },
        Ready {
            key: "menu.ready.tinfoil",
            fx: &[("crystallize", &[("size", Part(6.0))]), ("plastic", &[("highlight", Is(60.0)), ("depth", Is(60.0)), ("smoothness", Is(15.0))])],
            look: |u| vec![grad(0xF2F4F7, 0x8C949D, 45.0, 0.95), bev(0.02 * u, 80.0)],
        },
        Ready {
            key: "menu.ready.bricks",
            fx: &[("bump_map", &[("bump_source", Is(3.0)), ("depth", Is(35.0)), ("smoothness", Is(15.0))]), ("add_noise", &[("level", Is(12.0)), ("density", Is(60.0))])],
            look: |_| vec![over(0xA5492E, 0.9)],
        },
    ]),
    ("menu.ready.g_paper", &[
        Ready {
            key: "menu.ready.rough_paper",
            fx: &[("paper_grain", &[("brush_pressure", Is(70.0))]), ("bump_map", &[("bump_source", Is(4.0)), ("depth", Is(6.0))])],
            look: |u| vec![drop(0.01 * u, 0x000000, 0.35, 0.015 * u)],
        },
        Ready {
            key: "menu.ready.torn_paper",
            fx: &[("paper_grain", &[("brush_pressure", Is(80.0))])],
            look: |u| vec![rough(0.02 * u, 24), drop(0.015 * u, 0x000000, 0.45, 0.02 * u)],
        },
        Ready {
            key: "menu.ready.burnt_edges",
            fx: &[],
            look: |u| vec![rough(0.015 * u, 20), inner(0.0, 0x3A1A00, 0.95, 0.12 * u)],
        },
        Ready {
            key: "menu.ready.canvas",
            fx: &[("primed_canvas", &[("brush_size", Is(2.0)), ("density", Is(20.0)), ("relief", Is(10.0))])],
            look: |u| vec![inner(0.0, 0x000000, 0.15, 0.03 * u)],
        },
        Ready {
            key: "menu.ready.felt",
            fx: &[("add_noise", &[("level", Is(30.0)), ("density", Is(80.0))]), ("soften", &[("percentage", Is(40.0))])],
            look: |u| vec![rough(0.006 * u, 40), bev(0.03 * u, 40.0), drop(0.01 * u, 0x000000, 0.4, 0.02 * u)],
        },
        Ready {
            key: "menu.ready.quilted",
            fx: &[("quilt_squares", &[("size", Is(16.0)), ("relief", Is(20.0))])],
            look: |u| vec![bev(0.03 * u, 45.0)],
        },
        Ready {
            key: "menu.ready.needlework",
            fx: &[("fabric", &[("fabric_style", Is(0.0)), ("size", Part(2.5))])],
            look: |u| vec![drop(0.01 * u, 0x000000, 0.35, 0.015 * u)],
        },
        Ready {
            key: "menu.ready.crumpled",
            fx: &[("crystallize", &[("size", Part(9.0))]), ("plastic", &[("highlight", Is(60.0)), ("depth", Is(60.0)), ("smoothness", Is(20.0))])],
            look: |u| vec![bev(0.02 * u, 60.0)],
        },
    ]),
    ("menu.ready.g_paint", &[
        Ready {
            key: "menu.ready.oil_painting",
            fx: &[("palette_knife", &[("blade_size", Part(1.2))]), ("bristle_paint", &[("brush_size", Is(4.0)), ("texture", Is(80.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.watercolor_soft",
            fx: &[("watercolor", &[("brush_size", Is(5.0)), ("water", Is(70.0)), ("bleed", Is(70.0))])],
            look: |u| vec![feather(0.02 * u), inner(0.0, 0x203040, 0.25, 0.03 * u)],
        },
        Ready {
            key: "menu.ready.pencil_drawing",
            fx: &[("sketch_pad", &[("style", Is(60.0)), ("pressure", Is(60.0)), ("outline", Is(70.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.colored_pencil",
            fx: &[("pencil_weave", &[("length", Is(14.0)), ("contrast", Is(12.0))]), ("paper_grain", &[("brush_pressure", Is(60.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.chalk",
            fx: &[("pastels", &[("stroke_size", Part(0.8))]), ("add_noise", &[("level", Is(35.0)), ("density", Is(50.0))])],
            look: |u| vec![rough(0.008 * u, 40)],
        },
        Ready {
            key: "menu.ready.pointillism",
            fx: &[("pointillist", &[("size", Part(1.5))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.engraving",
            fx: &[("desaturate", &[]), ("scraperboard", &[("paint", Is(1.0)), ("density", Is(70.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.comics",
            fx: &[("posterize", &[("level", Is(4.0))]), ("inked_poster", &[("edge", Is(6.0)), ("intensity", Is(3.0)), ("levels", Is(4.0))])],
            look: |u| vec![bev(0.02 * u, 50.0)],
        },
        Ready {
            key: "menu.ready.blueprint",
            fx: &[("find_edges", &[("edge_type", Is(1.0)), ("level", Is(60.0))]), ("gradient_map", &[("gradient_preset", Is(0.0)), ("shadow_color", Is(16777215.0)), ("midtone_color", Is(8366304.0)), ("highlight_color", Is(737164.0))])],
            look: |u| vec![inner(0.0, 0x000000, 0.9, 0.01 * u)],
        },
        Ready {
            key: "menu.ready.marbled_ink",
            fx: &[("displace", &[("displace_map", Is(1.0)), ("horizontal", Is(25.0)), ("vertical", Is(25.0))]), ("whirlpool", &[("spacing", Part(6.0)), ("smear_length", Part(3.0)), ("twist", Is(70.0))])],
            look: |_| Vec::new(),
        },
    ]),
    ("menu.ready.g_print", &[
        Ready {
            key: "menu.ready.rubber_stamp",
            fx: &[("add_noise", &[("level", Is(80.0)), ("density", Is(30.0)), ("color_mode", Is(2.0)), ("noise_color", Is(16777215.0))])],
            look: |u| vec![over(0xB3202C, 1.0), rough(0.005 * u, 40)],
        },
        Ready {
            key: "menu.ready.old_photo",
            fx: &[("vintage_photo", &[("style", Is(2.0)), ("intensity", Is(85.0))]), ("image_adjustments", &[("grain", Is(30.0))])],
            look: |u| vec![inner(0.0, 0x2A1600, 0.6, 0.12 * u)],
        },
        Ready {
            key: "menu.ready.postcard",
            fx: &[("vintage_photo", &[("style", Is(5.0)), ("intensity", Is(90.0))]), ("image_adjustments", &[("grain", Is(20.0)), ("brightness", Is(8.0))])],
            look: |u| vec![inner(0.0, 0xFFF4DC, 0.9, 0.04 * u)],
        },
        Ready {
            key: "menu.ready.newspaper",
            fx: &[("newsprint", &[("news_inks", Is(0.0)), ("size", Is(9.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.screen_print",
            fx: &[("riso_print", &[("riso_inks", Is(0.0)), ("size", Is(14.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.pop_dots",
            fx: &[("posterize", &[("level", Is(4.0))]), ("halftone", &[("max_dot_radius", Is(6.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.photocopy",
            fx: &[("copier_toner", &[("detail", Is(8.0)), ("intensity", Is(14.0))])],
            look: |u| vec![inner(0.0, 0x000000, 0.8, 0.06 * u)],
        },
        Ready {
            key: "menu.ready.litho",
            fx: &[("posterize", &[("level", Is(5.0))]), ("grit_screen", &[("screen_type", Is(3.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.film_grain",
            fx: &[("image_adjustments", &[("grain", Is(45.0)), ("contrast", Is(10.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.old_tv",
            fx: &[("scanlines", &[("spacing", Is(5.0)), ("width", Is(2.0)), ("opacity", Is(45.0)), ("curvature", Is(20.0))]), ("rgb_split", &[("distance", Part(0.6))])],
            look: |_| Vec::new(),
        },
    ]),
    ("menu.ready.g_distort", &[
        Ready {
            key: "menu.ready.ripples",
            fx: &[("ripple", &[("period", Is(25.0)), ("amplitude", Is(3.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.twirl",
            fx: &[("swirl", &[("additional_degrees", Is(120.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.pixels",
            fx: &[("pixelate", &[("width", Part(5.0)), ("height", Part(5.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.glass_blocks",
            fx: &[("glass_tiles", &[("width", Part(6.0)), ("height", Part(6.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.shaken",
            fx: &[("band_shift", &[("height", Part(4.0)), ("amount", Is(60.0)), ("distance", Part(3.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.broken_signal",
            fx: &[("rgb_split", &[("distance", Part(1.5))]), ("compression_blocks", &[("size", Is(16.0)), ("amount", Is(30.0)), ("distance", Part(4.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.rough_outline",
            fx: &[],
            look: |u| vec![rough(0.02 * u, 30)],
        },
        Ready {
            key: "menu.ready.speed",
            fx: &[("motion_blur", &[("distance", Part(12.0))]), ("sharpen", &[("edge_level", Is(40.0))])],
            look: |_| Vec::new(),
        },
    ]),
    ("menu.ready.g_color", &[
        Ready {
            key: "menu.ready.soft_colors",
            fx: &[("image_adjustments", &[("saturation", Is(-35.0)), ("brightness", Is(18.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.fluorescent",
            fx: &[("image_adjustments", &[("saturation", Is(90.0)), ("vibrance", Is(80.0)), ("contrast", Is(25.0))])],
            look: |u| vec![glow(false, 0xE6FF3A, 0.5, 0.05 * u)],
        },
        Ready {
            key: "menu.ready.poster_colors",
            fx: &[("smart_blur", &[("amount", Is(60.0))]), ("posterize", &[("level", Is(3.0))]), ("image_adjustments", &[("saturation", Is(50.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.two_inks",
            fx: &[("gradient_map", &[("gradient_preset", Is(0.0)), ("shadow_color", Is(1192043.0)), ("midtone_color", Is(14701373.0)), ("highlight_color", Is(16247241.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.sunset",
            fx: &[("gradient_map", &[("gradient_preset", Is(1.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.infrared",
            fx: &[("gradient_map", &[("gradient_preset", Is(5.0))])],
            look: |_| Vec::new(),
        },
        Ready {
            key: "menu.ready.silhouette",
            fx: &[],
            look: |_| vec![over(0x000000, 1.0)],
        },
        Ready {
            key: "menu.ready.night",
            fx: &[("image_adjustments", &[("brightness", Is(-30.0)), ("temperature", Is(-60.0)), ("contrast", Is(15.0))])],
            look: |_| vec![over(0x0A1A4A, 0.45)],
        },
    ]),
];

/// The ready effect named by `key`.
pub fn find(key: &str) -> Option<&'static Ready> {
    GROUPS.iter().flat_map(|(_, g)| g.iter()).find(|r| r.key == key)
}

impl Ready {
    /// The live effects for an object whose smaller side is `u` mm. A
    /// bevel takes the colour laid over the object, not the one below it.
    pub fn live(&self, u: f64) -> Vec<Effect> {
        let mut list = (self.look)(u);
        let cover = list.iter().find_map(|e| match e {
            Effect::ColorOverlay { color, opacity } if *opacity >= 0.7 => Some(*color),
            Effect::GradientOverlay { from, to, opacity, .. } if *opacity >= 0.7 => {
                Some(tracedraw_core::style::lerp_color(*from, *to, 0.5))
            }
            _ => None,
        });
        for e in &mut list {
            if let Effect::Bevel { emboss_color, .. } = e {
                *emboss_color = cover;
            }
        }
        list
    }

    /// The bitmap effects for an object whose smaller side is `px` pixels.
    pub fn bitmap_effects(&self, px: f64) -> Vec<BitmapEffect> {
        self.fx
            .iter()
            .map(|(id, params)| BitmapEffect {
                id: (*id).to_string(),
                params: params
                    .iter()
                    .map(|(name, v)| {
                        let v = match v {
                            Is(v) => *v,
                            // The effects keep it within their own range.
                            // A motion blur reads that many pixels for each
                            // one it draws: a large object would wait long.
                            Part(p) if *id == "motion_blur" => {
                                (px * p / 100.0).round().clamp(1.0, 24.0)
                            }
                            Part(p) => (px * p / 100.0).round().max(1.0),
                        };
                        ((*name).to_string(), v)
                    })
                    .collect(),
                visible: true,
            })
            .collect()
    }
}

/// The smaller side of `s` on the page, mm.
fn side(s: &Shape) -> f64 {
    let b = s.visual_bounds();
    b.width().min(b.height()).max(b.width().max(b.height()) * 0.1).max(0.1)
}

impl App {
    /// The commands that add `ready` to the object `id`.
    fn ready_commands(&self, ready: &Ready, id: ShapeId) -> Vec<Command> {
        let Some(s) = self.doc().find_shape(id) else {
            return Vec::new();
        };
        let u = side(s);
        let px = u / 25.4 * crate::fx::vector_fx_dpi(&self.doc().metadata);
        let mut cmds = Vec::new();
        let look = ready.live(u);
        let mut worn = s.clone();
        if !look.is_empty() {
            let mut stack = s.effect_stack();
            stack.extend(look.into_iter().map(|e| (e, true)));
            let (effects, parked) = Shape::split_stack(stack);
            worn.effects.clone_from(&effects);
            worn.parked_effects.clone_from(&parked);
            cmds.push(Command::SetEffectStack {
                shape: id,
                effects,
                parked,
            });
        }
        let fx = ready.bitmap_effects(px);
        if !fx.is_empty() {
            // The picture of the bitmap effects holds the live ones too,
            // so it is made of the object already wearing them.
            let target = match self.fx_target(id) {
                Some(FxTarget::Vector { .. }) => Some(FxTarget::Vector {
                    shape: Box::new(worn),
                }),
                other => other,
            };
            cmds.extend(target.and_then(|t| {
                let meta = &self.doc().metadata;
                t.command(
                    |list| list.extend(fx),
                    &self.doc().symbols,
                    meta.auto_inflate_bitmaps(),
                    crate::fx::vector_fx_dpi(meta),
                    None,
                )
            }));
        }
        cmds
    }

    /// Adds `ready` to every selected object, as one undo step.
    pub fn apply_ready_effect(&mut self, ready: &Ready) {
        let cmds: Vec<Command> = self
            .selection
            .iter()
            .flat_map(|id| self.ready_commands(ready, *id))
            .collect();
        if cmds.is_empty() {
            return;
        }
        if let Err(e) = self.engine.run_batch("Ready Effect", &cmds) {
            self.status = e.to_string();
        }
    }
}

/// The object the pictures show: a rounded square with a gradient.
fn sample() -> Shape {
    use tracedraw_core::style::{Fountain, FountainKind};
    let mut s = Shape::new(
        ShapeId(1),
        tracedraw_core::ShapeKind::Rect {
            rect: tracedraw_core::Rect::new(0.0, 0.0, 12.0, 12.0),
            radius: 3.0,
            corners: None,
        },
    );
    s.fill = tracedraw_core::Fill::Fountain(Fountain::two(
        FountainKind::Linear,
        hex(0x2F7DE1),
        hex(0x7BE0B0),
        60.0,
    ));
    s.stroke = None;
    s
}

/// The picture of `ready`, premultiplied RGBA with its size, at most `px`
/// on a side.
pub fn picture(ready: &Ready, px: u32) -> Option<(Vec<u8>, u32, u32)> {
    let mut s = sample();
    let u = side(&s);
    s.effects = ready.live(u);
    let fx = ready.bitmap_effects(u / 25.4 * 300.0);
    if !fx.is_empty() {
        s.raster_fx = Some(crate::fx::vector_raster_fx_until(&s, &[], fx, true, 300.0, None)?);
    }
    crate::style_presets::shape_picture(s, px, u * 0.12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_names_a_real_effect_and_setting() {
        let mut keys = std::collections::HashSet::new();
        for r in GROUPS.iter().flat_map(|(_, g)| g.iter()) {
            // Only a "menu." row is a command that takes a shortcut.
            assert!(r.key.starts_with("menu."), "{}", r.key);
            assert!(keys.insert(r.key), "{} twice", r.key);
            assert!(!r.fx.is_empty() || !(r.look)(10.0).is_empty(), "{} is empty", r.key);
            for (id, params) in r.fx {
                let spec = crate::fx::groups()
                    .iter()
                    .flat_map(|(_, g)| g.iter())
                    .find(|s| s.id == *id)
                    .unwrap_or_else(|| panic!("{}: no effect {id}", r.key));
                for (name, _) in *params {
                    assert!(spec.params.iter().any(|p| p.name == *name), "{}: {id} has no {name}", r.key);
                }
            }
        }
        assert!(keys.len() >= 80, "{}", keys.len());
    }

    /// Every picture draws, and shows something other than the plain
    /// sample. `READY_SHEET=file.png` saves them all.
    #[test]
    fn every_ready_effect_changes_the_look() {
        let plain = crate::style_presets::shape_picture(sample(), 96, 1.5).unwrap().0;
        let all: Vec<&Ready> = GROUPS.iter().flat_map(|(_, g)| g.iter()).collect();
        let sheet = std::env::var("READY_SHEET").ok();
        let mut out = image::RgbaImage::from_pixel(1000, 1000, image::Rgba([235, 235, 235, 255]));
        for (i, r) in all.iter().enumerate() {
            let (data, w, h) = picture(r, 96).unwrap_or_else(|| panic!("{} draws nothing", r.key));
            assert_ne!(data, plain, "{} changes nothing", r.key);
            assert!(data.iter().any(|b| *b != 0), "{} is blank", r.key);
            if sheet.is_some() {
                let (x0, y0) = ((i % 10) as u32 * 100, (i / 10) as u32 * 100);
                for y in 0..h {
                    for x in 0..w {
                        let k = ((y * w + x) * 4) as usize;
                        let a = u32::from(data[k + 3]);
                        let p = out.get_pixel_mut(x0 + x, y0 + y);
                        for c in 0..3 {
                            p[c] = (u32::from(data[k + c]) + u32::from(p[c]) * (255 - a) / 255).min(255) as u8;
                        }
                    }
                }
            }
        }
        if let Some(f) = sheet {
            out.save(f).unwrap();
        }
    }

    #[test]
    fn a_ready_effect_is_one_step_and_stays_editable() {
        let mut app = App::headless();
        app.canvas_rect =
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let id = app.new_shape(tracedraw_core::ShapeKind::Rect {
            rect: tracedraw_core::Rect::new(10.0, 10.0, 30.0, 30.0),
            radius: 0.0,
            corners: None,
        })
        .unwrap();
        app.selection = vec![id];
        let before = app.doc().find_shape(id).unwrap().clone();
        app.apply_ready_effect(find("menu.ready.brushed_steel").unwrap());
        let s = app.doc().find_shape(id).unwrap();
        assert_eq!(s.raster_fx.as_ref().unwrap().effects.len(), 2);
        assert_eq!(s.effect_stack().len(), 2);
        assert_eq!(s.kind, before.kind);
        app.engine.undo().unwrap();
        assert_eq!(app.doc().find_shape(id).unwrap(), &before);
    }
}
