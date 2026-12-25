//! Edit > Tiled Copies: the selection repeated in one of the seventeen
//! ways a pattern can cover a plane, every copy moved, sized, turned,
//! faded, blurred and coloured a little more than the one before it, or
//! by the picture beneath it. Worked out from the geometry of the wallpaper
//! groups; see docs/behavior/tiled-copies.md.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::path_fx::Rng;
use crate::ui::btn_icons::IconUi;
use crate::ui::dialogs::{ok_cancel, window, Dialog};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use tracedraw_core::color_convert::{map_shape_parts, ColorParts};
use tracedraw_core::geometry::{Affine, BezPath, Point, Rect, Shape as _, Vec2};
use tracedraw_core::live::Effect;
use tracedraw_core::{Color, Command, Shape, ShapeId};

/// The most copies one run makes, and the most linked ones (each follows
/// its master after every edit).
pub const MAX_COPIES: usize = 5000;
pub const MAX_LINKED: usize = 1000;

/// The seventeen wallpaper groups, by their short names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symmetry {
    P1,
    P2,
    Pm,
    Pg,
    Cm,
    Pmm,
    Pmg,
    Pgg,
    Cmm,
    P4,
    P4m,
    P4g,
    P3,
    P31m,
    P3m1,
    P6,
    P6m,
}

impl Symmetry {
    pub const ALL: [Symmetry; 17] = [
        Symmetry::P1,
        Symmetry::P2,
        Symmetry::Pm,
        Symmetry::Pg,
        Symmetry::Cm,
        Symmetry::Pmm,
        Symmetry::Pmg,
        Symmetry::Pgg,
        Symmetry::Cmm,
        Symmetry::P4,
        Symmetry::P4m,
        Symmetry::P4g,
        Symmetry::P3,
        Symmetry::P31m,
        Symmetry::P3m1,
        Symmetry::P6,
        Symmetry::P6m,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Symmetry::P1 => "tiler.p1",
            Symmetry::P2 => "tiler.p2",
            Symmetry::Pm => "tiler.pm",
            Symmetry::Pg => "tiler.pg",
            Symmetry::Cm => "tiler.cm",
            Symmetry::Pmm => "tiler.pmm",
            Symmetry::Pmg => "tiler.pmg",
            Symmetry::Pgg => "tiler.pgg",
            Symmetry::Cmm => "tiler.cmm",
            Symmetry::P4 => "tiler.p4",
            Symmetry::P4m => "tiler.p4m",
            Symmetry::P4g => "tiler.p4g",
            Symmetry::P3 => "tiler.p3",
            Symmetry::P31m => "tiler.p31m",
            Symmetry::P3m1 => "tiler.p3m1",
            Symmetry::P6 => "tiler.p6",
            Symmetry::P6m => "tiler.p6m",
        }
    }

    /// How far apart its columns and rows are for a tile of box `b`.
    fn step(self, b: Rect) -> Vec2 {
        let (w, h) = (b.width(), b.height());
        match self {
            Symmetry::P4 | Symmetry::P4m | Symmetry::P4g => Vec2::new(w.max(h), w.max(h)),
            Symmetry::P3 | Symmetry::P31m | Symmetry::P3m1 | Symmetry::P6 | Symmetry::P6m => {
                Vec2::new(1.5 * w, w * 3f64.sqrt())
            }
            _ => Vec2::new(w, h),
        }
    }

    /// Where the tile goes in column `col` and row `row` (rows go down,
    /// y is up): one map, or one for each tile of a rosette. The first of
    /// cell 0, 0 leaves the tile where it is.
    pub fn maps(self, col: usize, row: usize, b: Rect) -> Vec<Affine> {
        let (odd_c, odd_r) = (col % 2 == 1, row % 2 == 1);
        let step = self.step(b);
        let go = Vec2::new(col as f64 * step.x, -(row as f64) * step.y);
        let about = |c: Point, t: Affine| Affine::translate(c.to_vec2()) * t * Affine::translate(-c.to_vec2());
        // Turned over about the tile's own middle, then moved.
        let flip = |x: bool, y: bool| {
            let f = |v: bool| if v { -1.0 } else { 1.0 };
            vec![Affine::translate(go) * about(b.center(), Affine::scale_non_uniform(f(x), f(y)))]
        };
        match self {
            Symmetry::P1 => flip(false, false),
            Symmetry::P2 => flip(odd_c, odd_c),
            Symmetry::Pm => flip(odd_c, false),
            Symmetry::Pg => flip(odd_r, false),
            Symmetry::Cm => flip(odd_c ^ odd_r, false),
            Symmetry::Pmm => flip(odd_c, odd_r),
            Symmetry::Pmg => flip(odd_c ^ odd_r, odd_r),
            Symmetry::Pgg => flip(odd_r, odd_c),
            Symmetry::Cmm => {
                let (x, y) = [(false, false), (true, true), (true, false), (false, true)][row % 4];
                flip(x ^ odd_c, y)
            }
            Symmetry::P4 | Symmetry::P4m | Symmetry::P4g => {
                // The other half of the square, over its rising diagonal.
                let swap = about(b.center(), Affine::new([0.0, 1.0, 1.0, 0.0, 0.0, 0.0]));
                let quarter = match (odd_c, odd_r) {
                    (false, false) => 0.0,
                    (false, true) => 1.0,
                    (true, true) => 2.0,
                    (true, false) => 3.0,
                };
                let turn = Affine::rotate(quarter * std::f64::consts::FRAC_PI_2);
                let own = match self {
                    Symmetry::P4m => flip(odd_c, odd_r)[0],
                    _ => Affine::translate(go) * about(b.center(), turn),
                };
                match self {
                    Symmetry::P4 => vec![own],
                    _ => vec![own, own * swap],
                }
            }
            _ => {
                // Rosettes about the tile's lower left corner, in
                // columns of hexagons, every other one half a step down.
                let mut go = go;
                if odd_c {
                    go.y -= step.y / 2.0;
                }
                let c = Point::new(b.x0, b.y0);
                let a = b.width();
                // Turned over the line through `p` at `degrees`.
                let mirror = |p: Point, degrees: f64| {
                    let r = degrees.to_radians();
                    about(p, Affine::rotate(r) * Affine::scale_non_uniform(1.0, -1.0) * Affine::rotate(-r))
                };
                let (turns, other) = match self {
                    Symmetry::P3 => (3, None),
                    Symmetry::P31m => (3, Some(mirror(Point::new(c.x + a, c.y), 150.0))),
                    Symmetry::P3m1 => (3, Some(mirror(c, 60.0))),
                    Symmetry::P6 => (6, None),
                    _ => (6, Some(mirror(c, 30.0))),
                };
                let mut out = Vec::with_capacity(turns * 2);
                for i in 0..turns {
                    let t = std::f64::consts::TAU * i as f64 / turns as f64;
                    let m = Affine::translate(go) * about(c, Affine::rotate(t));
                    out.push(m);
                    if let Some(o) = other {
                        out.push(m * o);
                    }
                }
                out
            }
        }
    }
}

/// What changes from copy to copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Across,
    Down,
    Width,
    Height,
    Turn,
    Fade,
    Blur,
    Hue,
    Saturation,
    Lightness,
}

impl Part {
    pub const ALL: [Part; 10] = [
        Part::Across,
        Part::Down,
        Part::Width,
        Part::Height,
        Part::Turn,
        Part::Fade,
        Part::Blur,
        Part::Hue,
        Part::Saturation,
        Part::Lightness,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Part::Across => "tiler.across",
            Part::Down => "tiler.down",
            Part::Width => "tiler.width",
            Part::Height => "tiler.height",
            Part::Turn => "tiler.turn",
            Part::Fade => "tiler.fade",
            Part::Blur => "tiler.blur",
            Part::Hue => "tiler.hue",
            Part::Saturation => "tiler.saturation",
            Part::Lightness => "tiler.lightness",
        }
    }
    fn degrees(self) -> bool {
        matches!(self, Part::Turn | Part::Hue)
    }
}

/// How much a part changes: with each row, each column and at random; or
/// only on every other row or column.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Change {
    pub row: f64,
    pub col: f64,
    pub random: f64,
    pub every_other_row: bool,
    pub every_other_col: bool,
}

/// What of the picture beneath a copy is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Read {
    Darkness,
    Red,
    Green,
    Blue,
    Hue,
    Saturation,
    Lightness,
}

impl Read {
    pub const ALL: [Read; 7] = [
        Read::Darkness,
        Read::Red,
        Read::Green,
        Read::Blue,
        Read::Hue,
        Read::Saturation,
        Read::Lightness,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Read::Darkness => "tiler.read_dark",
            Read::Red => "tiler.read_red",
            Read::Green => "tiler.read_green",
            Read::Blue => "tiler.read_blue",
            Read::Hue => "tiler.hue",
            Read::Saturation => "tiler.saturation",
            Read::Lightness => "tiler.lightness",
        }
    }
    fn of(self, c: Color) -> f64 {
        let [r, g, b] = c.to_rgb8().map(|v| f64::from(v) / 255.0);
        let light = 0.299 * r + 0.587 * g + 0.114 * b;
        match self {
            Read::Darkness => 1.0 - light,
            Read::Red => r,
            Read::Green => g,
            Read::Blue => b,
            Read::Hue => c.to_hsb().0 / 360.0,
            Read::Saturation => c.to_hsb().1,
            Read::Lightness => light,
        }
    }
}

/// The picture beneath, and what it does to the copies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beneath {
    pub on: bool,
    pub read: Read,
    pub invert: bool,
    /// Above 1 the middle tones count for less.
    pub gamma: f64,
    pub to_presence: bool,
    pub to_size: bool,
    pub to_fade: bool,
    pub to_color: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CloneTiler {
    pub symmetry: Symmetry,
    pub cols: usize,
    pub rows: usize,
    /// Cover a width and height (mm) instead of counting.
    pub cover: Option<(f64, f64)>,
    /// Every copy starts from the tile's own place: only what changes
    /// moves it (circles and spirals).
    pub stacked: bool,
    /// How far below the tile's middle it turns and grows about, percent
    /// of its height.
    pub pivot: f64,
    /// How the changes add up: 1 evenly, more ever faster.
    pub pace: f64,
    pub changes: [Change; 10],
    pub beneath: Beneath,
    pub seed: u32,
    pub linked: bool,
    pub grouped: bool,
}

impl Default for CloneTiler {
    fn default() -> Self {
        CloneTiler {
            symmetry: Symmetry::P1,
            cols: 5,
            rows: 5,
            cover: None,
            stacked: false,
            pivot: 0.0,
            pace: 1.0,
            changes: [Change::default(); 10],
            beneath: Beneath {
                on: false,
                read: Read::Darkness,
                invert: false,
                gamma: 1.0,
                to_presence: false,
                to_size: true,
                to_fade: false,
                to_color: false,
            },
            seed: 1,
            linked: false,
            grouped: true,
        }
    }
}

/// Ready settings to start from.
pub const STARTS: [&str; 4] = ["tiler.start_grid", "tiler.start_circle", "tiler.start_spiral", "tiler.start_tiles"];

impl CloneTiler {
    pub fn part(&mut self, p: Part) -> &mut Change {
        &mut self.changes[p as usize]
    }

    pub fn start(which: usize) -> CloneTiler {
        let mut t = CloneTiler::default();
        match which {
            1 => {
                (t.cols, t.rows, t.stacked, t.pivot) = (12, 1, true, 200.0);
                t.part(Part::Turn).col = 30.0;
            }
            2 => {
                (t.cols, t.rows, t.stacked, t.pivot) = (40, 1, true, 300.0);
                t.part(Part::Turn).col = 20.0;
                t.part(Part::Width).col = -4.0;
                t.part(Part::Height).col = -4.0;
            }
            3 => {
                (t.cols, t.rows, t.symmetry) = (6, 6, Symmetry::Pmm);
            }
            _ => {}
        }
        t
    }

    /// The columns and rows made for a tile of box `b`.
    pub fn counts(&self, b: Rect) -> (usize, usize) {
        let (mut c, mut r) = (self.cols.max(1), self.rows.max(1));
        if let Some((w, h)) = self.cover {
            let s = self.symmetry.step(b);
            let fit = |all: f64, one: f64| {
                if one > 1e-9 && all.is_finite() {
                    ((all / one - 1e-6).ceil().max(1.0) as usize).min(MAX_COPIES)
                } else {
                    1
                }
            };
            (c, r) = (fit(w, s.x), fit(h, s.y));
        }
        let each = self.symmetry.maps(0, 0, b).len();
        c = c.min(MAX_COPIES / each);
        r = r.min((MAX_COPIES / each / c).max(1));
        (c, r)
    }

    /// Every copy but the tile itself.
    pub fn plan(&self, b: Rect, look: &dyn Fn(Rect) -> Option<Color>) -> Vec<Copy> {
        let mut out = Vec::new();
        if !(b.is_finite() && b.width() > 0.0 && b.height() > 0.0) {
            return out;
        }
        let (cols, rows) = self.counts(b);
        let mut rng = Rng::new(self.seed, 0x7469_6c65);
        let foot = b.center() - Vec2::new(0.0, self.pivot / 100.0 * b.height());
        let far = |n: usize, other: bool| {
            if other {
                (n % 2) as f64
            } else {
                (n as f64).powf(self.pace.clamp(0.05, 10.0))
            }
        };
        for row in 0..rows {
            for col in 0..cols {
                for (k, sym) in self.symmetry.maps(col, row, b).into_iter().enumerate() {
                    // The draws come first, so a tile left out changes
                    // no other one.
                    let deals: [f64; 10] = std::array::from_fn(|_| rng.unit() * 2.0 - 1.0);
                    let chance = rng.unit();
                    if (row, col, k) == (0, 0, 0) {
                        continue;
                    }
                    let v = |p: Part| {
                        let c = &self.changes[p as usize];
                        c.row * far(row, c.every_other_row)
                            + c.col * far(col, c.every_other_col)
                            + c.random * deals[p as usize]
                    };
                    // Sizes multiply, so a spiral keeps its form.
                    let size = |p: Part| {
                        let c = &self.changes[p as usize];
                        let part = |x: f64| (1.0 + x / 100.0).max(0.01);
                        (part(c.row).powf(far(row, c.every_other_row))
                            * part(c.col).powf(far(col, c.every_other_col))
                            * part(c.random * deals[p as usize]))
                        .clamp(1e-4, 1e4)
                    };
                    let sym = if self.stacked {
                        Affine::translate(b.center() - sym * b.center()) * sym
                    } else {
                        sym
                    };
                    let moved = Vec2::new(
                        v(Part::Across) / 100.0 * b.width(),
                        -v(Part::Down) / 100.0 * b.height(),
                    );
                    let mut copy = Copy {
                        map: Affine::IDENTITY,
                        fade: (v(Part::Fade) / 100.0).clamp(0.0, 1.0),
                        blur: (v(Part::Blur) / 100.0).clamp(0.0, 1.0) * b.width().max(b.height()) / 2.0,
                        hue: v(Part::Hue),
                        saturation: v(Part::Saturation) / 100.0,
                        lightness: v(Part::Lightness) / 100.0,
                        color: None,
                    };
                    let mut grow = 1.0;
                    let map = |grow: f64| {
                        Affine::translate(moved)
                            * sym
                            * Affine::translate(foot.to_vec2())
                            * Affine::rotate(v(Part::Turn).to_radians())
                            * Affine::scale_non_uniform(size(Part::Width) * grow, size(Part::Height) * grow)
                            * Affine::translate(-foot.to_vec2())
                    };
                    if self.beneath.on {
                        let Some(c) = look(map(1.0).transform_rect_bbox(b)) else {
                            continue;
                        };
                        let mut x = self.beneath.read.of(c);
                        if self.beneath.invert {
                            x = 1.0 - x;
                        }
                        let x = x.clamp(0.0, 1.0).powf(self.beneath.gamma.clamp(0.05, 20.0));
                        if self.beneath.to_presence && chance >= x {
                            continue;
                        }
                        if self.beneath.to_size {
                            grow = x;
                        }
                        if grow < 0.005 {
                            continue;
                        }
                        if self.beneath.to_fade {
                            copy.fade = 1.0 - (1.0 - copy.fade) * x;
                        }
                        copy.color = self.beneath.to_color.then_some(c);
                    }
                    // Sized by the picture it stays centred on its place.
                    let m = map(1.0);
                    copy.map = m
                        * Affine::translate(b.center().to_vec2())
                        * Affine::scale(grow)
                        * Affine::translate(-b.center().to_vec2());
                    if copy.fade < 0.999 && copy.map.is_finite() {
                        out.push(copy);
                    }
                }
            }
        }
        out
    }
}

/// One copy of the tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Copy {
    pub map: Affine,
    pub fade: f64,
    /// Blur radius, mm.
    pub blur: f64,
    pub hue: f64,
    pub saturation: f64,
    pub lightness: f64,
    pub color: Option<Color>,
}

impl Copy {
    fn recolors(&self) -> bool {
        self.color.is_some() || self.hue != 0.0 || self.saturation != 0.0 || self.lightness != 0.0
    }

    fn paint(&self, c: Color) -> Color {
        let (h, s, b) = self.color.unwrap_or(c).to_hsb();
        Color::from_hsb(
            (h + self.hue).rem_euclid(360.0),
            (s + self.saturation).clamp(0.0, 1.0),
            (b + self.lightness).clamp(0.0, 1.0),
        )
    }
}

impl App {
    pub fn open_clone_tiler(&mut self) {
        if !self.selection.is_empty() {
            self.dialog = Dialog::CloneTiler(self.last_clone_tiler.clone());
        }
    }

    /// The copies the settings make of the selection, with the drawing
    /// beneath read once.
    fn clone_tiler_plan(&self, st: &CloneTiler) -> Vec<Copy> {
        let Some(b) = self.selection_bounds() else {
            return Vec::new();
        };
        if !st.beneath.on {
            return st.plan(b, &|_| None);
        }
        // Where the copies go, whatever lies there.
        let mut all = st.clone();
        all.beneath.on = false;
        let area = all
            .plan(b, &|_| None)
            .iter()
            .fold(b, |r, c| r.union(c.map.transform_rect_bbox(b)))
            .intersect(self.page_rect());
        if !(area.width() > 0.0 && area.height() > 0.0) {
            return Vec::new();
        }
        let mut doc = self.doc().clone();
        let own: std::collections::HashSet<ShapeId> =
            self.selection.iter().map(|id| doc.top_level_of(*id).unwrap_or(*id)).collect();
        for l in doc.pages.iter_mut().flat_map(|p| p.layers.iter_mut()) {
            if l.shapes.iter().any(|s| own.contains(&s.id)) {
                l.shapes.retain(|s| !own.contains(&s.id));
            }
        }
        let dpi = (1500.0 / area.width().max(area.height()) * 25.4).clamp(1.0, 300.0);
        let Some(pm) = tracedraw_render::render_area_image(&doc, self.page, area, dpi) else {
            return Vec::new();
        };
        let (pw, ph) = (pm.width() as f64, pm.height() as f64);
        st.plan(b, &|r: Rect| {
            let r = r.intersect(area);
            if !(r.width() > 0.0 && r.height() > 0.0) {
                return None;
            }
            let x = |v: f64| (v - area.x0) / area.width() * pw;
            let y = |v: f64| (area.y1 - v) / area.height() * ph;
            // At most sixteen readings each way.
            let spots = |a: f64, b: f64, most: f64| {
                let n = ((b - a).ceil().clamp(1.0, 16.0)) as usize;
                (0..n).map(move |i| (a + (b - a) * (i as f64 + 0.5) / n as f64).clamp(0.0, most - 1.0) as u32)
            };
            let (mut sum, mut n) = ([0.0; 3], 0.0);
            for j in spots(y(r.y1), y(r.y0), ph) {
                for i in spots(x(r.x0), x(r.x1), pw) {
                    if let Some(c) = pm.pixel(i, j).map(|p| p.demultiply()) {
                        for (s, v) in sum.iter_mut().zip([c.red(), c.green(), c.blue()]) {
                            *s += f64::from(v);
                        }
                        n += 1.0;
                    }
                }
            }
            (n > 0.0).then(|| {
                let [r, g, b] = sum.map(|s| (s / n).round() as u8);
                Color::rgb8(r, g, b)
            })
        })
    }

    /// What the page shows while the dialog is open.
    pub(crate) fn clone_tiler_preview(&self, st: &CloneTiler) -> Vec<BezPath> {
        let copies = self.clone_tiler_plan(st);
        let own: Vec<BezPath> = self.selected_shapes().iter().map(|s| s.page_path()).collect();
        let nodes: usize = own.iter().map(|p| p.elements().len()).sum();
        let tile = match self.selection_bounds() {
            // Too much to draw: a box for each.
            Some(b) if nodes == 0 || nodes * copies.len() > 60_000 => b.to_path(1e-3),
            _ => own.into_iter().fold(BezPath::new(), |mut a, p| {
                a.extend(p);
                a
            }),
        };
        copies.iter().map(|c| c.map * tile.clone()).collect()
    }

    /// Make the copies, one undo step; how many.
    pub fn tile_copies(&mut self, st: &CloneTiler) -> usize {
        *self.last_clone_tiler = st.clone();
        let copies = self.clone_tiler_plan(st);
        let tiles = self.selected_shapes();
        let Some(layer) = self.active_layer() else {
            return 0;
        };
        let linked = st.linked && copies.len() * tiles.len() <= MAX_LINKED;
        let mut made: Vec<Shape> = Vec::with_capacity(copies.len() * tiles.len());
        for c in &copies {
            for tile in &tiles {
                let id = self.engine.new_shape_id();
                let mut s = crate::app::reid_pub(tile.clone(), id, &mut self.engine);
                s.transform_by(c.map);
                s.opacity *= 1.0 - c.fade;
                if c.recolors() {
                    map_shape_parts(&mut s, &|x| c.paint(x), ColorParts::All);
                }
                if c.blur > 0.01 {
                    s.effects.push(Effect::GaussianBlur { radius: c.blur, pins: Vec::new() });
                }
                s.uid = None;
                if linked {
                    crate::object_clone::link_copy(tile, &mut s);
                }
                made.push(s);
            }
        }
        let n = copies.len();
        if made.is_empty() {
            self.status = tr("tiler.none");
            return 0;
        }
        let mut ids: Vec<ShapeId> = made.iter().map(|s| s.id).collect();
        if st.grouped && !linked && made.len() > 1 {
            let id = self.engine.new_shape_id();
            let mut g = Shape::new(id, tracedraw_core::ShapeKind::Group { children: made });
            g.fill = tracedraw_core::Fill::None;
            g.stroke = None;
            g.name = Some(tr("menu.edit.tiled_copies").trim_end_matches('.').to_string());
            made = vec![g];
            ids = vec![id];
        }
        let cmds: Vec<Command> = made.into_iter().map(|shape| Command::AddShape { layer, shape }).collect();
        if let Err(e) = self.engine.run_batch("Tiled Copies", &cmds) {
            self.status = e.to_string();
            return 0;
        }
        if linked {
            self.clone_sync_revision = self.engine.revision();
        }
        self.status = trf("tiler.made", &[("n", &n.to_string())]);
        self.select(ids);
        n
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut CloneTiler, close: &mut bool) {
    let title = tr("menu.edit.tiled_copies");
    let units = app.units;
    let mut preview = app.dialog_preview;
    let mut ok = false;
    let bounds = app.selection_bounds();
    window(ctx, title.trim_end_matches('.').to_string()).beside_drawing().show(ctx, |ui| {
        ui.set_width(430.0);
        ui.horizontal(|ui| {
            ui.label(tr("tiler.start_from"));
            for (i, key) in STARTS.iter().enumerate() {
                if ui.button(tr(key)).rich_tip(keyed("tiler.start_from")).clicked() {
                    *st = CloneTiler::start(i);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("tiler.symmetry"));
            crate::ui::keynav::ComboBox::from_id_salt("tiler_symmetry")
                .selected_text(tr(st.symmetry.key()))
                .width(300.0)
                .show_ui(ui, |ui| {
                    for s in Symmetry::ALL {
                        ui.selectable_value(&mut st.symmetry, s, tr(s.key()));
                    }
                })
                .response
                .rich_tip(keyed("tiler.symmetry"));
        });
        ui.horizontal(|ui| {
            let mut cover = st.cover.is_some();
            if ui.checkbox(&mut cover, tr("tiler.cover")).rich_tip(keyed("tiler.cover")).changed() {
                st.cover = cover.then(|| {
                    let s = bounds.map_or(Vec2::new(20.0, 20.0), |b| st.symmetry.step(b));
                    (s.x * st.cols as f64, s.y * st.rows as f64)
                });
            }
            match &mut st.cover {
                Some((w, h)) => {
                    for (v, key) in [(w, "tiler.area_width"), (h, "tiler.area_height")] {
                        let mut u = units.from_mm(*v);
                        let field = NumField::new(&mut u)
                            .range(units.from_mm(0.1)..=units.from_mm(100_000.0))
                            .suffix(format!(" {}", units.short()));
                        ui.label(tr(key));
                        if ui.add(field).rich_tip(keyed(key)).changed() {
                            *v = units.to_mm(u);
                        }
                    }
                }
                None => {
                    for (v, key) in [(&mut st.cols, "tiler.columns"), (&mut st.rows, "tiler.rows")] {
                        ui.label(tr(key));
                        ui.add(NumField::new(v).range(1..=MAX_COPIES)).rich_tip(keyed(key));
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.strong(tr("tiler.changes"));
        egui::Grid::new("tiler_changes").num_columns(6).spacing([6.0, 4.0]).show(ui, |ui| {
            ui.label("");
            for k in ["tiler.per_row", "tiler.per_col", "tiler.random"] {
                ui.label(tr(k)).rich_tip(keyed(k));
            }
            ui.label(tr("tiler.every_other")).rich_tip(keyed("tiler.every_other"));
            ui.end_row();
            for p in Part::ALL {
                ui.label(tr(p.key()));
                let c = st.part(p);
                let unit = if p.degrees() { "\u{b0}" } else { " %" };
                for (v, k) in [
                    (&mut c.row, "tiler.per_row"),
                    (&mut c.col, "tiler.per_col"),
                    (&mut c.random, "tiler.random"),
                ] {
                    ui.add(NumField::new(v).range(-3600.0..=3600.0).suffix(unit).width(70.0))
                        .rich_tip(crate::ui::tips::pair(p.key(), &format!("{k}_desc")));
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut c.every_other_row, tr("tiler.row"))
                        .rich_tip(keyed("tiler.every_other"));
                    ui.checkbox(&mut c.every_other_col, tr("tiler.col"))
                        .rich_tip(keyed("tiler.every_other"));
                });
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("tiler.pace"));
            ui.add(NumField::new(&mut st.pace).range(0.05..=10.0).speed(0.05).width(60.0))
                .rich_tip(keyed("tiler.pace"));
            ui.label(tr("tiler.seed"));
            ui.add(NumField::new(&mut st.seed).range(0..=999_999).width(60.0)).rich_tip(keyed("tiler.seed"));
            if ui.ibutton("path_fx.another").rich_tip(keyed("path_fx.another")).clicked() {
                st.seed = crate::path_fx::fresh_seed() % 1_000_000;
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut st.stacked, tr("tiler.stacked")).rich_tip(keyed("tiler.stacked"));
            ui.label(tr("tiler.pivot"));
            ui.add(NumField::new(&mut st.pivot).range(-10_000.0..=10_000.0).suffix(" %").width(70.0))
                .rich_tip(keyed("tiler.pivot"));
        });
        ui.add_space(4.0);
        ui.checkbox(&mut st.beneath.on, tr("tiler.beneath")).rich_tip(keyed("tiler.beneath"));
        if st.beneath.on {
            let b = &mut st.beneath;
            ui.horizontal(|ui| {
                ui.label(tr("tiler.read"));
                crate::ui::keynav::ComboBox::from_id_salt("tiler_read")
                    .selected_text(tr(b.read.key()))
                    .show_ui(ui, |ui| {
                        for r in Read::ALL {
                            ui.selectable_value(&mut b.read, r, tr(r.key()));
                        }
                    })
                    .response
                    .rich_tip(keyed("tiler.read"));
                ui.checkbox(&mut b.invert, tr("tiler.invert")).rich_tip(keyed("tiler.invert"));
                ui.label(tr("tiler.gamma"));
                ui.add(NumField::new(&mut b.gamma).range(0.05..=20.0).speed(0.05).width(55.0))
                    .rich_tip(keyed("tiler.gamma"));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("tiler.gives"));
                for (v, key) in [
                    (&mut b.to_size, "tiler.to_size"),
                    (&mut b.to_color, "tiler.to_color"),
                    (&mut b.to_fade, "tiler.to_fade"),
                    (&mut b.to_presence, "tiler.to_presence"),
                ] {
                    ui.checkbox(v, tr(key)).rich_tip(keyed(key));
                }
            });
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut st.linked, tr("tiler.linked")).rich_tip(keyed("tiler.linked"));
            ui.add_enabled(!st.linked, egui::Checkbox::new(&mut st.grouped, tr("tiler.grouped")))
                .rich_tip(keyed("tiler.grouped"));
            ui.checkbox(&mut preview, tr("dialog.preview"))
                .rich_tip(crate::ui::tips::pair("dialog.preview", "dialog.preview_desc"));
        });
        if let Some(b) = bounds {
            let (c, r) = st.counts(b);
            let n = c * r * st.symmetry.maps(0, 0, b).len();
            let cut = st.cover.is_none() && (c, r) != (st.cols, st.rows);
            let key = if cut {
                "tiler.count_cut"
            } else if st.linked && n > MAX_LINKED {
                "tiler.count_unlinked"
            } else {
                "tiler.count"
            };
            ui.label(trf(key, &[("n", &n.to_string())]));
        }
        ok = ok_cancel(ui, close);
    });
    app.dialog_preview = preview;
    if ok {
        app.tile_copies(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{Fill, ShapeKind};

    const B: Rect = Rect::new(3.0, 5.0, 13.0, 15.0);

    fn same(a: Affine, b: Affine) -> bool {
        a.as_coeffs().iter().zip(b.as_coeffs()).all(|(x, y)| (x - y).abs() < 1e-6)
    }

    /// What makes a pattern of a wallpaper group: the map from any copy to
    /// any other near it, laid on a third copy, gives a copy again.
    #[test]
    fn each_symmetry_is_a_whole_group() {
        for s in Symmetry::ALL {
            let wide: Vec<Affine> = (0..12)
                .flat_map(|r| (0..12).flat_map(move |c| s.maps(c, r, B)))
                .collect();
            assert!(same(wide[0], Affine::IDENTITY), "{s:?}");
            // Around the middle, where every neighbour has been made.
            let mid: Vec<Affine> = (4..8).flat_map(|r| (4..8).flat_map(move |c| s.maps(c, r, B))).collect();
            let home = mid[0];
            for m in mid.iter().take(40) {
                let t = *m * home.inverse();
                let got = t * mid[mid.len() / 2 - 1];
                let near = got * B.center();
                let (all, step) = (s.step(B), 11.0);
                let inside = near.x > B.x1 + all.x
                    && near.x < B.x0 + all.x * (step - 1.0)
                    && near.y < B.y0 - all.y
                    && near.y > B.y1 - all.y * (step - 1.0);
                assert!(!inside || wide.iter().any(|w| same(*w, got)), "{s:?} {m:?}");
            }
            // No copy twice.
            for (i, a) in wide.iter().enumerate().take(60) {
                assert!(!wide[i + 1..].iter().any(|b| same(*a, *b)), "{s:?} twice");
            }
        }
    }

    #[test]
    fn a_circle_goes_round_and_changes_add_up() {
        let t = CloneTiler::start(1);
        let c = t.plan(B, &|_| None);
        assert_eq!(c.len(), 11);
        let hub = B.center() - Vec2::new(0.0, 20.0);
        assert!(c.iter().all(|c| ((c.map * B.center()).distance(hub) - 20.0).abs() < 1e-9));
        let mut t = CloneTiler { cols: 3, rows: 1, ..Default::default() };
        t.part(Part::Across).col = 50.0;
        t.part(Part::Fade).col = 40.0;
        let c = t.plan(B, &|_| None);
        assert!(same(c[1].map, Affine::translate((30.0, 0.0))) && (c[1].fade - 0.8).abs() < 1e-9);
        t.part(Part::Fade).col = 60.0;
        assert_eq!(t.plan(B, &|_| None).len(), 1, "faded away");
        t.cover = Some((45.0, 11.0));
        assert_eq!(t.counts(B), (5, 2));
        t.cover = None;
        (t.cols, t.rows) = (100_000, 100_000);
        let (c, r) = t.counts(B);
        assert!(c * r <= MAX_COPIES);
    }

    fn square(app: &mut App, r: Rect, c: Color) -> ShapeId {
        let id = app.new_shape(ShapeKind::Rect { rect: r, radius: 0.0, corners: None }).expect("rect");
        app.run(Command::SetFill { shapes: vec![id], fill: Fill::Solid(c) });
        id
    }

    #[test]
    fn copies_are_one_step_and_linked_ones_follow() {
        let mut app = App::headless();
        let id = square(&mut app, B, Color::rgb8(255, 0, 0));
        app.select(vec![id]);
        let mut t = CloneTiler { cols: 3, rows: 2, ..Default::default() };
        t.part(Part::Hue).col = 120.0;
        assert_eq!(app.tile_copies(&t), 5);
        let g = app.selected_shapes().remove(0);
        let ShapeKind::Group { children } = &g.kind else { panic!("a group") };
        let Fill::Solid(c) = &children[0].fill else { panic!("a colour") };
        assert_eq!(c.to_rgb8(), [0, 255, 0]);
        app.undo();
        assert_eq!(app.doc().find_shape(id).map(|s| s.id), Some(id));
        app.select(vec![id]);
        t = CloneTiler { cols: 3, rows: 1, linked: true, ..Default::default() };
        app.tile_copies(&t);
        let ids = app.selection.clone();
        assert_eq!(ids.len(), 2);
        app.run(Command::SetFill { shapes: vec![id], fill: Fill::Solid(Color::rgb8(0, 0, 255)) });
        app.sync_object_clones();
        for i in ids {
            assert_eq!(app.doc().find_shape(i).expect("copy").fill, Fill::Solid(Color::rgb8(0, 0, 255)));
        }
    }

    #[test]
    fn the_picture_beneath_sizes_and_colours_the_copies() {
        let mut app = App::headless();
        square(&mut app, Rect::new(50.0, 50.0, 100.0, 60.0), Color::rgb8(0, 0, 0));
        square(&mut app, Rect::new(100.0, 50.0, 150.0, 60.0), Color::rgb8(255, 255, 255));
        let id = square(&mut app, Rect::new(50.0, 50.0, 60.0, 60.0), Color::rgb8(255, 0, 0));
        app.select(vec![id]);
        let mut t = CloneTiler { cols: 10, rows: 1, ..Default::default() };
        t.beneath.on = true;
        t.beneath.to_color = true;
        let c = app.clone_tiler_plan(&t);
        assert_eq!(c.len(), 4, "only over the dark half");
        assert_eq!(c[0].color.map(|c| c.to_rgb8()), Some([0, 0, 0]));
        assert!(same(c[0].map, Affine::translate((10.0, 0.0))));
    }
}
