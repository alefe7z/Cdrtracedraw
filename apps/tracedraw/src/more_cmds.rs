//! Commands other vector programs have and CD Draw had not: the size of
//! what was copied given to other objects, a selection kept aside, the
//! layers from the keyboard, guidelines on the page's proportions, a
//! pattern fill back to objects, a tile that repeats without seams, the
//! outlines seen through the drawing, icon sizes, a colour chart, and a
//! network drawn clear of itself. See docs/behavior/more-commands.md.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::path_fx::Rng;
use crate::ui::menus::{access, check, item, item_described, radio, sep, sub};
use egui::Ui;
use tracedraw_core::document::GuideLine;
use tracedraw_core::geometry::{Affine, Point, Rect, Vec2};
use tracedraw_core::style::Pattern;
use tracedraw_core::{Color, Command, Fill, LayerId, Shape, ShapeId, ShapeKind};

/// The outlines seen through the drawing, in the drawing window only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lines {
    #[default]
    Off,
    /// In a round lens under the pointer.
    Lens,
    /// On the right half of the window.
    Half,
    /// Over the whole drawing.
    Over,
}

impl Lines {
    pub const ALL: [Lines; 4] = [Lines::Off, Lines::Lens, Lines::Half, Lines::Over];
    pub fn key(self) -> &'static str {
        match self {
            Lines::Off => "menu.view.lines_off",
            Lines::Lens => "menu.view.lines_lens",
            Lines::Half => "menu.view.lines_half",
            Lines::Over => "menu.view.lines_over",
        }
    }
}

/// What these commands keep for the session.
#[derive(Default)]
pub struct Kept {
    /// The selection kept aside.
    selection: Vec<ShapeId>,
    pub lines: Lines,
    /// The bars shown before they were hidden.
    bars: Option<(crate::settings::ShownBars, bool)>,
    pub icons_open: bool,
    /// File > Convert Several Files: its settings, files just picked and
    /// the conversion under way.
    pub batch: crate::batch_convert::Batch,
    pub batch_added: Option<Vec<std::path::PathBuf>>,
    pub batch_job: Option<crate::batch_convert::Job>,
    /// File > Compare with Another Version: the comparison shown.
    pub compare: Option<Box<crate::compare_files::Compare>>,
    pub trap: crate::trapping::Trap,
    pub cloth: Box<crate::shirt_separation::Separation>,
    pub approval: Box<crate::approval_sheet::Approval>,
    pub quote: Box<crate::quote::Quote>,
    pub font_job: Option<crate::identify_font::Job>,
}

/// Which side of what was copied Paste Size gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Both,
    Width,
    Height,
}

const SIZES: [(&str, Side, bool); 6] = [
    ("menu.edit.paste_size_all", Side::Both, false),
    ("menu.edit.paste_width_all", Side::Width, false),
    ("menu.edit.paste_height_all", Side::Height, false),
    ("menu.edit.paste_size_each", Side::Both, true),
    ("menu.edit.paste_width_each", Side::Width, true),
    ("menu.edit.paste_height_each", Side::Height, true),
];

/// Guidelines on a page's proportions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageGuides {
    Edges,
    Middle,
    Thirds,
    Golden,
    Diagonals,
}

impl PageGuides {
    pub const ALL: [(&'static str, PageGuides); 5] = [
        ("menu.layout.guides_edges", PageGuides::Edges),
        ("menu.layout.guides_middle", PageGuides::Middle),
        ("menu.layout.guides_thirds", PageGuides::Thirds),
        ("menu.layout.guides_golden", PageGuides::Golden),
        ("menu.layout.guides_diagonals", PageGuides::Diagonals),
    ];

    pub fn lines(self, r: Rect) -> Vec<GuideLine> {
        let at = |shares: &[f64]| {
            shares
                .iter()
                .flat_map(|k| {
                    [
                        GuideLine::Vertical { x: r.x0 + r.width() * k },
                        GuideLine::Horizontal { y: r.y0 + r.height() * k },
                    ]
                })
                .collect::<Vec<_>>()
        };
        let golden = (5f64.sqrt() - 1.0) / 2.0;
        match self {
            PageGuides::Edges => at(&[0.0, 1.0]),
            PageGuides::Middle => at(&[0.5]),
            PageGuides::Thirds => at(&[1.0 / 3.0, 2.0 / 3.0]),
            PageGuides::Golden => at(&[1.0 - golden, golden]),
            PageGuides::Diagonals => {
                let a = r.height().atan2(r.width()).to_degrees();
                let c = r.center();
                [a, -a].map(|angle| GuideLine::Angled { x: c.x, y: c.y, angle }).to_vec()
            }
        }
    }
}

/// Letters of other alphabets that look like `c`, for Fancy Letters.
fn fancy(c: char, rng: &mut Rng) -> char {
    let like: &[char] = match c {
        'a' => &['á', 'ä', 'å', 'ª', 'α', 'ã'],
        'b' => &['β', 'ƀ', 'ь', 'ъ'],
        'c' => &['ç', '¢', 'ć', 'ς'],
        'd' => &['đ', 'δ', 'ð', 'ď'],
        'e' => &['é', 'ë', '€', 'ε', 'є', 'ę'],
        'f' => &['ƒ', 'ſ'],
        'g' => &['ğ', 'ǥ', 'ĝ'],
        'h' => &['ħ', 'ђ', 'ĥ'],
        'i' => &['ï', 'í', 'ı', 'ι'],
        'j' => &['ĵ', 'ј'],
        'k' => &['ķ', 'κ', 'ќ'],
        'l' => &['ł', 'ľ', '|'],
        'm' => &['м', 'ɱ'],
        'n' => &['ñ', 'η', 'и', 'п'],
        'o' => &['ø', 'ö', 'º', 'σ', 'õ'],
        'p' => &['þ', 'ρ', 'р'],
        'r' => &['ř', 'я', 'г', 'ŕ'],
        's' => &['š', 'ş', '§', '$'],
        't' => &['ţ', 'τ', 'ŧ', '†'],
        'u' => &['ü', 'µ', 'ů', 'υ'],
        'v' => &['ν'],
        'w' => &['ω', 'ŵ', 'ш'],
        'x' => &['×', 'χ', 'ж'],
        'y' => &['ÿ', 'γ', 'у', 'ý'],
        'z' => &['ž', 'ż', 'ź'],
        'A' => &['Å', 'Ä', 'Λ', 'Д', 'Ã'],
        'B' => &['ß', 'В', 'Б'],
        'C' => &['Ç', '©', 'Ć'],
        'D' => &['Ð', 'Đ'],
        'E' => &['Σ', 'Ë', 'É', 'Э'],
        'F' => &['Ғ'],
        'G' => &['Ğ', 'Ĝ'],
        'H' => &['Ħ', 'Н'],
        'I' => &['Ï', 'Í', 'Ї'],
        'J' => &['Ĵ'],
        'K' => &['Ķ', 'Ж'],
        'L' => &['Ł', '£'],
        'M' => &['М'],
        'N' => &['Ñ', 'И', 'Й'],
        'O' => &['Ø', 'Ω', 'Θ', 'Ö'],
        'P' => &['Þ', 'Р'],
        'R' => &['Я', '®', 'Ř'],
        'S' => &['§', 'Š', 'Ş'],
        'T' => &['Ţ', 'Ŧ'],
        'U' => &['Ü', 'Ů'],
        'V' => &['Ѵ'],
        'W' => &['Ш', 'Ŵ', 'Щ'],
        'X' => &['Ж', 'Χ'],
        'Y' => &['¥', 'Ÿ', 'Ψ'],
        'Z' => &['Ž', 'Ż'],
        _ => return c,
    };
    like[rng.below(like.len() as u32) as usize]
}

/// Where each box goes so linked ones stand `apart` from each other and
/// all of them clear: links pull like springs, every pair pushes.
pub fn network(boxes: &[Rect], links: &[(usize, usize)], apart: f64) -> Vec<Vec2> {
    let start: Vec<Point> = boxes.iter().map(|b| b.center()).collect();
    let n = start.len();
    if n < 2 || !(apart > 0.0) {
        return vec![Vec2::ZERO; n];
    }
    let mut at = start.clone();
    // Things on one spot get a way to part.
    for (i, p) in at.iter_mut().enumerate() {
        let a = i as f64 * 2.399_963;
        *p += Vec2::new(a.cos(), a.sin()) * apart * 0.05;
    }
    let turns = 300;
    for step in 0..turns {
        let mut push = vec![Vec2::ZERO; n];
        for i in 0..n {
            for j in i + 1..n {
                let d = at[i] - at[j];
                let l = d.hypot().max(apart * 1e-3);
                let f = d / l * (apart * apart / l);
                push[i] += f;
                push[j] -= f;
            }
        }
        for (a, b) in links {
            let d = at[*a] - at[*b];
            let f = d * (d.hypot() / apart);
            push[*a] -= f;
            push[*b] += f;
        }
        let most = apart * 0.3 * (1.0 - step as f64 / turns as f64);
        for (p, f) in at.iter_mut().zip(&push) {
            let l = f.hypot();
            if l > 1e-9 {
                *p += *f / l * l.min(most);
            }
        }
    }
    // The whole keeps its place on the page.
    let mid = |v: &[Point]| v.iter().fold(Vec2::ZERO, |s, p| s + p.to_vec2()) / n as f64;
    let back = mid(&start) - mid(&at);
    let moved: Vec<Rect> = boxes
        .iter()
        .zip(start.iter().zip(&at))
        .map(|(b, (s, p))| *b + (*p + back - *s))
        .collect();
    let gap = apart * 0.1;
    let clear = crate::path_fx::push_apart(&moved, Vec2::new(gap, gap));
    moved
        .iter()
        .zip(boxes)
        .zip(clear)
        .map(|((m, b), c)| m.center() - b.center() + c)
        .collect()
}

impl App {
    /// The box of what was last copied here.
    fn copied_box(&self) -> Option<Rect> {
        let c = self.clipboard.as_ref()?;
        c.shapes.iter().map(|s| s.bounds()).reduce(|a, b| a.union(b))
    }

    /// Edit > Paste Size: the selection (or `each` of its objects) as wide
    /// or high as what was copied, about its own middle. One side alone
    /// keeps the other as it is.
    pub fn paste_size(&mut self, side: Side, each: bool) -> bool {
        let (Some(to), Some(all)) = (self.copied_box(), self.selection_bounds()) else {
            return false;
        };
        let targets: Vec<(Vec<ShapeId>, Rect)> = if each {
            self.selected_rc()
                .iter()
                .zip(self.selected_bounds().iter())
                .map(|(s, b)| (vec![s.id], *b))
                .collect()
        } else {
            vec![(self.selection.clone(), all)]
        };
        let part = |to: f64, now: f64| if to > 1e-9 && now > 1e-9 { to / now } else { 1.0 };
        let cmds: Vec<Command> = targets
            .into_iter()
            .map(|(shapes, b)| {
                let x = if side == Side::Height { 1.0 } else { part(to.width(), b.width()) };
                let y = if side == Side::Width { 1.0 } else { part(to.height(), b.height()) };
                let c = b.center().to_vec2();
                Command::TransformShapes {
                    shapes,
                    transform: Affine::translate(c) * Affine::scale_non_uniform(x, y) * Affine::translate(-c),
                }
            })
            .collect();
        if let Err(e) = self.engine.run_batch("Paste Size", &cmds) {
            self.status = e.to_string();
            return false;
        }
        true
    }

    /// The selected objects turned back upright, each about its middle.
    pub fn turn_upright(&mut self) -> bool {
        let cmds: Vec<Command> = self
            .selected_rc()
            .iter()
            .zip(self.selected_bounds().iter())
            .filter_map(|(s, b)| {
                let [a, k, ..] = s.transform.as_coeffs();
                let turn = k.atan2(a);
                let c = b.center().to_vec2();
                (turn.abs() > 1e-9).then(|| Command::TransformShapes {
                    shapes: vec![s.id],
                    transform: Affine::translate(c) * Affine::rotate(-turn) * Affine::translate(-c),
                })
            })
            .collect();
        if cmds.is_empty() {
            return false;
        }
        if let Err(e) = self.engine.run_batch("Turn Upright", &cmds) {
            self.status = e.to_string();
        }
        true
    }

    pub fn keep_selection(&mut self) {
        self.more.selection = self.selection.clone();
        self.status = trf("more.kept", &[("n", &self.selection.len().to_string())]);
    }

    pub fn bring_selection_back(&mut self) {
        let ids: Vec<ShapeId> = self
            .more
            .selection
            .iter()
            .copied()
            .filter(|id| self.doc().shape_on_page(*id).is_some())
            .collect();
        self.select(ids);
    }

    pub fn add_page_guides(&mut self, which: PageGuides) {
        let mut guides = self.page_guides();
        for line in which.lines(self.page_rect()) {
            if !guides.iter().any(|g| g.line == line) {
                guides.push(tracedraw_core::document::Guide::from(line));
            }
        }
        self.set_guides(guides, "Page Guidelines");
        self.show_guides = true;
    }

    /// Layout > DVD Cover: the page as an open DVD case's sleeve, with
    /// guidelines at the back and the spine.
    pub fn dvd_cover(&mut self) {
        const SIDE: (f64, f64, f64) = (130.0, 14.0, 184.0);
        let mark = self.engine.begin_group();
        let size = tracedraw_core::geometry::Size::new(SIDE.0 * 2.0 + SIDE.1, SIDE.2);
        self.run(Command::ResizePage { page: self.page, size });
        let mut guides = self.page_guides();
        let x0 = self.page_rect().x0;
        for x in [x0 + SIDE.0, x0 + SIDE.0 + SIDE.1] {
            let line = GuideLine::Vertical { x };
            if !guides.iter().any(|g| g.line == line) {
                guides.push(tracedraw_core::document::Guide::from(line));
            }
        }
        self.set_guides(guides, "DVD Cover");
        self.engine.end_group(mark, "DVD Cover");
        self.show_guides = true;
    }

    /// File > Layers as Files: each visible layer of the page with objects
    /// on it as a file of its own in the Export panel, cropped to what it holds.
    pub fn layers_as_files(&mut self) -> usize {
        use crate::export_assets::{AssetSource, ExportAsset};
        let Ok(page) = self.doc().page(self.page) else { return 0 };
        let layers: Vec<(String, Vec<ShapeId>)> = page
            .layers
            .iter()
            .filter(|l| l.visible && !l.guides)
            .map(|l| (l.name.clone(), l.shapes.iter().filter(|s| s.visible).map(|s| s.id).collect()))
            .filter(|(_, s): &(String, Vec<ShapeId>)| !s.is_empty())
            .collect();
        let n = layers.len();
        for (name, shapes) in layers {
            let source = AssetSource::Objects { page: self.page, shapes };
            if self.export_assets.assets.iter().any(|a| a.source == source) {
                continue;
            }
            self.export_assets.assets.push(ExportAsset {
                name,
                source,
                format: self.export_assets.format,
                dpi: self.export_assets.dpi,
                color_mode: self.export_assets.color_mode,
                checked: true,
            });
        }
        self.open_docker(crate::app::DockerTab::Export);
        n
    }

    /// The page's own layers, back to front, and the active one's place.
    fn own_layers(&self) -> Option<(Vec<LayerId>, usize)> {
        let page = self.doc().page(self.page).ok()?;
        let ids: Vec<LayerId> = page.layers.iter().map(|l| l.id).collect();
        let now = self.picked_layer.or_else(|| self.active_layer())?;
        let i = ids.iter().position(|l| *l == now)?;
        Some((ids, i))
    }

    fn layer_beside(&self, up: bool) -> Option<LayerId> {
        let (ids, i) = self.own_layers()?;
        let j = if up { i + 1 } else { i.checked_sub(1)? };
        ids.get(j).copied()
    }

    pub(crate) fn pick_layer(&mut self, id: LayerId) {
        self.picked_layer = Some(id);
        self.selected_layers = vec![id];
        let name = self.doc().layer(id).map(|l| l.name.clone()).unwrap_or_default();
        self.status = trf("more.layer_now", &[("name", &name)]);
    }

    pub fn go_to_layer(&mut self, up: bool) {
        if let Some(id) = self.layer_beside(up) {
            self.pick_layer(id);
        }
    }

    pub fn selection_to_layer(&mut self, up: bool) {
        if let Some(layer) = self.layer_beside(up) {
            let ids = self.selection.clone();
            crate::ui::objects_docker::move_to_layer(self, &ids, layer);
        }
    }

    /// The active layer to place `to` among the page's (0 is the back).
    fn place_layer(&mut self, to: impl Fn(usize, usize) -> Option<usize>) {
        if let Some((ids, i)) = self.own_layers() {
            if let Some(index) = to(i, ids.len()).filter(|j| *j < ids.len() && *j != i) {
                self.run(Command::ReorderLayer { layer: ids[i], index });
            }
        }
    }

    /// A new layer right above the active one, named `name`.
    fn layer_above(&mut self, name: String) -> Option<LayerId> {
        let (ids, i) = self.own_layers()?;
        self.run(Command::AddLayer { page: self.page, name });
        let id = self
            .doc()
            .page(self.page)
            .ok()?
            .layers
            .iter()
            .map(|l| l.id)
            .find(|l| !ids.contains(l))?;
        self.run(Command::ReorderLayer { layer: id, index: i + 1 });
        Some(id)
    }

    pub fn copy_layer(&mut self) {
        let Some((ids, i)) = self.own_layers() else { return };
        let Ok(layer) = self.doc().layer(ids[i]).cloned() else { return };
        let mark = self.engine.begin_group();
        if let Some(id) = self.layer_above(trf("more.layer_copy", &[("name", &layer.name)])) {
            for s in layer.shapes {
                let new = self.engine.new_shape_id();
                let mut shape = crate::app::reid_pub(s, new, &mut self.engine);
                shape.uid = None;
                self.run(Command::AddShape { layer: id, shape });
            }
            self.pick_layer(id);
        }
        self.engine.end_group(mark, "Duplicate Layer");
    }

    fn selected_top_group(&self) -> Option<Shape> {
        match self.selection.as_slice() {
            [id] => {
                let s = self.doc().find_shape(*id)?;
                let top = self.doc().top_level_of(*id) == Some(*id);
                (top && matches!(s.kind, ShapeKind::Group { .. })).then(|| s.clone())
            }
            _ => None,
        }
    }

    /// The selected group's objects on a layer of their own.
    pub fn group_to_layer(&mut self) {
        let Some(g) = self.selected_top_group() else { return };
        let ShapeKind::Group { children } = &g.kind else { return };
        let ids: Vec<ShapeId> = children.iter().map(|c| c.id).collect();
        let name = g.name.clone().unwrap_or_else(|| tr("more.layer_of_group"));
        let mark = self.engine.begin_group();
        if let Some(layer) = self.layer_above(name) {
            self.run(Command::Ungroup { group: g.id });
            crate::ui::objects_docker::move_to_layer(self, &ids, layer);
            self.pick_layer(layer);
        }
        self.engine.end_group(mark, "Layer from Group");
    }

    /// Everything on the active layer as one group with the layer's name.
    pub fn layer_to_group(&mut self) {
        let Some((all, i)) = self.own_layers() else { return };
        let Ok(l) = self.doc().layer(all[i]) else { return };
        let name = l.name.clone();
        let ids: Vec<ShapeId> = l.shapes.iter().filter(|s| !s.locked && s.visible).map(|s| s.id).collect();
        if ids.is_empty() {
            return;
        }
        let mark = self.engine.begin_group();
        self.select(ids);
        self.group_selection();
        if let [shape] = self.selection[..] {
            self.run(Command::SetShapeName { shape, name: Some(name) });
        }
        self.engine.end_group(mark, "Group from Layer");
    }

    /// The tile of a selected object's pattern fill as objects.
    fn pattern_filled(&self) -> Option<(Shape, Pattern)> {
        self.selected_rc().iter().find_map(|s| match &s.fill {
            Fill::Pattern(p @ (Pattern::Vector { .. } | Pattern::Bitmap { .. })) => Some((s.clone(), p.clone())),
            _ => None,
        })
    }

    pub fn pattern_to_objects(&mut self) {
        let Some((s, p)) = self.pattern_filled() else { return };
        let Some(layer) = self.active_layer() else { return };
        let p = crate::pattern_fill_tool::near_point(&p, s.transform, s.bounds().center());
        let place = p.placement().sanitized().place();
        let map = if p.placement().transform_with_object { s.transform * place } else { place };
        let size = p.tile_size();
        let mut parts = Vec::new();
        match p {
            Pattern::Vector { shapes, .. } => {
                for part in shapes {
                    let id = self.engine.new_shape_id();
                    parts.push(crate::app::reid_pub(part, id, &mut self.engine));
                }
            }
            Pattern::Bitmap { png, width_px, height_px, .. } => {
                let rect = Rect::new(0.0, 0.0, size.width, size.height);
                let kind = ShapeKind::Bitmap { rect, width_px, height_px, png, fx: None };
                let mut one = Shape::new(self.engine.new_shape_id(), kind);
                one.fill = Fill::None;
                one.stroke = None;
                parts.push(one);
            }
            Pattern::TwoColor { .. } => return,
        }
        let mut ids = Vec::new();
        let cmds: Vec<Command> = parts
            .into_iter()
            .map(|mut shape| {
                shape.transform_by(map);
                ids.push(shape.id);
                Command::AddShape { layer, shape }
            })
            .collect();
        if cmds.is_empty() {
            return;
        }
        match self.engine.run_batch("Pattern to Objects", &cmds) {
            Ok(()) => self.select(ids),
            Err(e) => self.status = e.to_string(),
        }
    }

    /// What crosses the page's edge copied to the opposite side, so the
    /// page repeats without seams. The selection, or the whole page.
    pub fn seamless_page(&mut self) -> usize {
        let page = self.page_rect();
        let ids: Vec<ShapeId> = if self.selection.is_empty() {
            let own = self.doc().page(self.page).map(|p| p.layers.clone()).unwrap_or_default();
            own.iter()
                .filter(|l| l.visible && !l.locked && !l.guides)
                .flat_map(|l| l.shapes.iter().filter(|s| s.visible && !s.locked).map(|s| s.id))
                .collect()
        } else {
            self.selection.clone()
        };
        let (mut cmds, mut n) = (Vec::new(), 0);
        for id in ids {
            let (Some(own), Some(seen)) = (self.doc().find_shape(id).cloned(), self.doc().shape_on_page(id)) else {
                continue;
            };
            if self.doc().top_level_of(id) != Some(id) {
                continue;
            }
            let b = crate::effect_drag_preview::drawn_area(self.doc(), &seen);
            let ways = |lo: f64, hi: f64, from: f64, to: f64| {
                let mut v = vec![0.0];
                if lo < from - 1e-6 && hi > from {
                    v.push(to - from);
                }
                if hi > to + 1e-6 && lo < to {
                    v.push(from - to);
                }
                v
            };
            for dx in ways(b.x0, b.x1, page.x0, page.x1) {
                for dy in ways(b.y0, b.y1, page.y0, page.y1) {
                    if (dx, dy) == (0.0, 0.0) {
                        continue;
                    }
                    let new = self.engine.new_shape_id();
                    let mut shape = crate::app::reid_pub(own.clone(), new, &mut self.engine);
                    shape.transform_by(Affine::translate((dx, dy)));
                    shape.uid = None;
                    let Ok((layer, _)) = self.doc().locate(id) else { continue };
                    n += 1;
                    cmds.push(Command::AddShape { layer, shape });
                    cmds.push(Command::PlaceBeside { shapes: vec![new], reference: id, in_front: true });
                }
            }
        }
        if n > 0 {
            if let Err(e) = self.engine.run_batch("Seamless Page", &cmds) {
                self.status = e.to_string();
                return 0;
            }
        }
        self.status = trf("more.seamless", &[("n", &n.to_string())]);
        n
    }

    /// Text > Fancy Letters: each letter a look-alike of another alphabet.
    pub fn fancy_letters(&mut self) {
        let mut rng = Rng::new(crate::path_fx::fresh_seed(), 0x464c);
        self.map_text("Fancy Letters", &mut |c| fancy(c, &mut rng).to_string());
    }

    /// The selected objects joined by connectors laid out so the
    /// connectors are short and nothing is crowded.
    pub fn arrange_network(&mut self) -> bool {
        use crate::connectors::Connection;
        let nodes: Vec<(ShapeId, Rect)> = self
            .selected_rc()
            .iter()
            .zip(self.selected_bounds().iter())
            .filter(|(s, _)| Connection::of(s).is_none() && !s.locked)
            .map(|(s, b)| (s.id, *b))
            .collect();
        let place = |id: ShapeId| nodes.iter().position(|n| n.0 == id);
        let links: Vec<(usize, usize)> = self
            .page_layers()
            .iter()
            .flat_map(|l| l.shapes.iter())
            .filter_map(Connection::of)
            .filter_map(|c| Some((place(c.from)?, place(c.to)?)))
            .filter(|(a, b)| a != b)
            .collect();
        if nodes.len() < 2 || links.is_empty() {
            self.status = tr("more.no_network");
            return false;
        }
        let boxes: Vec<Rect> = nodes.iter().map(|n| n.1).collect();
        let size = boxes.iter().map(|b| b.width().max(b.height())).sum::<f64>() / boxes.len() as f64;
        let cmds: Vec<Command> = network(&boxes, &links, (size * 2.0).max(1.0))
            .into_iter()
            .zip(&nodes)
            .map(|(d, (id, _))| Command::TransformShapes { shapes: vec![*id], transform: Affine::translate(d) })
            .collect();
        if let Err(e) = self.engine.run_batch("Arrange Network", &cmds) {
            self.status = e.to_string();
            return false;
        }
        true
    }

    /// The colours of the selection (of the drawing with none) written on
    /// the page: a swatch and its values each, at the right of the page.
    pub fn color_chart(&mut self) -> usize {
        use tracedraw_core::{TextAlign, TextSpan};
        // Of the objects themselves: a group's own colours show nowhere.
        fn drawn(shapes: &[Shape], out: &mut Vec<Color>) {
            for s in shapes {
                match &s.kind {
                    ShapeKind::Group { children } => drawn(children, out),
                    _ => App::colors_of(std::slice::from_ref(s), out),
                }
            }
        }
        let mut colors: Vec<Color> = Vec::new();
        if self.selection.is_empty() {
            for l in self.doc().pages.iter().flat_map(|p| &p.layers) {
                drawn(&l.shapes, &mut colors);
            }
        } else {
            drawn(&self.selected_shapes(), &mut colors);
        }
        let mut seen: Vec<Color> = Vec::new();
        for c in colors {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        seen.truncate(500);
        let Some(layer) = self.active_layer().filter(|_| !seen.is_empty()) else {
            return 0;
        };
        let page = self.page_rect();
        let (side, step) = (8.0, 11.0);
        let rows = ((page.height() / step).floor() as usize).max(1);
        let font = self.text_font.clone();
        let mut children = Vec::new();
        for (i, c) in seen.iter().enumerate() {
            let x = page.x1 + 10.0 + (i / rows) as f64 * 62.0;
            let y = page.y1 - (i % rows) as f64 * step;
            let rect = Rect::new(x, y - side, x + side, y);
            let mut swatch = Shape::new(
                self.engine.new_shape_id(),
                ShapeKind::Rect { rect, radius: 0.0, corners: None },
            );
            swatch.fill = Fill::Solid(*c);
            swatch.stroke = Some(tracedraw_core::Stroke::hairline(Color::BLACK));
            children.push(swatch);
            let text = format!("{}  {}", crate::ui::palette::color_values(*c), c.to_hex());
            let mut label = Shape::new(
                self.engine.new_shape_id(),
                ShapeKind::Text {
                    spans: vec![TextSpan::new(&text, font.clone(), 8.0)],
                    origin: Point::new(x + side + 2.0, y - side / 2.0 - 1.0),
                    frame: None,
                    align: TextAlign::Left,
                    para: Default::default(),
                    on_path: None,
                },
            );
            label.fill = Fill::Solid(Color::BLACK);
            label.stroke = None;
            children.push(label);
        }
        let id = self.engine.new_shape_id();
        let mut g = Shape::new(id, ShapeKind::Group { children });
        g.fill = Fill::None;
        g.stroke = None;
        g.name = Some(tr("menu.object.color_chart"));
        if let Err(e) = self.engine.run_batch("Color Chart", &[Command::AddShape { layer, shape: g }]) {
            self.status = e.to_string();
            return 0;
        }
        self.select(vec![id]);
        seen.len()
    }

    /// Hide every bar and panel around the drawing, or bring back those
    /// that were there.
    pub fn toggle_bars(&mut self) {
        match self.more.bars.take() {
            Some((bars, palette)) => {
                self.set_shown_bars(bars);
                self.settings.palette.show_palette = palette;
            }
            None => {
                self.more.bars = Some((self.shown_bars(), self.settings.palette.show_palette));
                self.set_shown_bars(crate::settings::ShownBars {
                    standard_toolbar: false,
                    property_bar: false,
                    toolbox: false,
                    status_bar: false,
                    dockers: false,
                    rulers: false,
                    text_toolbar: false,
                    zoom_toolbar: false,
                    transform_toolbar: false,
                });
                self.settings.palette.show_palette = false;
                self.status = tr("menu.view.hide_bars_desc");
            }
        }
    }

    /// File > Save a Copy: the drawing written to another file, the one
    /// open staying the one worked on.
    pub fn save_copy(&mut self) {
        let cdr = self.file.as_ref().is_some_and(|p| crate::app::is_cdr_path(p));
        let name = format!("{}.{}", self.export_stem(), if cdr { "cdr" } else { "tdraw" });
        let mut filters = [("TraceDraw (*.tdraw)", "tdraw"), ("CorelDRAW (*.cdr)", "cdr")];
        if cdr {
            filters.reverse();
        }
        let mut d = crate::files::Dialog::new();
        for (label, ext) in filters {
            d = d.add_filter(label, &[ext]);
        }
        d.set_file_name(name).save_file(self, |app, path| {
            app.save_copy_to(path);
        });
    }

    pub fn save_copy_to(&mut self, path: std::path::PathBuf) -> bool {
        let doc = self.doc();
        let done = if crate::app::is_cdr_path(&path) {
            let previews = crate::app::cdr_previews(doc);
            let bytes = tracedraw_cdr::write::document_to_cdr_version_with(doc, self.cdr_save_version(), &previews);
            crate::files::write(&path, bytes)
        } else {
            let doc = tracedraw_text::fonts().with_carried_fonts(doc);
            crate::files::write_with(&path, |w| {
                doc.write_tdraw_version(w, tracedraw_core::document::TDRAW_FORMAT_VERSION)
                    .map_err(std::io::Error::other)
            })
        };
        self.status = match &done {
            Ok(()) => trf("more.copy_saved", &[("p", &path.display().to_string())]),
            Err(e) => trf("status.save_failed", &[("e", &e.to_string())]),
        };
        done.is_ok()
    }

    /// Effects > Tiles: the Grid effect laid edge to edge, its settings
    /// open in the Effects panel.
    pub fn open_tiles(&mut self, ctx: &egui::Context) {
        use tracedraw_core::live::Effect;
        for s in self.selected_shapes() {
            let mut stack = s.effect_stack();
            if s.locked || stack.iter().any(|(e, _)| matches!(e, Effect::Grid { .. })) {
                continue;
            }
            stack.push((
                Effect::Grid {
                    columns: 4,
                    rows: 4,
                    gap_x: 0.0,
                    gap_y: 0.0,
                    shift_x: 0.0,
                    shift_y: 0.0,
                    more: Default::default(),
                },
                true,
            ));
            let (effects, parked) = Shape::split_stack(stack);
            self.run(Command::SetEffectStack { shape: s.id, effects, parked });
        }
        self.open_docker(crate::app::DockerTab::Effects);
        crate::ui::layer_effects::show_grid(ctx);
    }
}

/// The outlines over the drawing window (`paint` runs after the drawing).
pub fn paint_lines(app: &App, painter: &egui::Painter) {
    let whole = painter.clip_rect();
    let (area, round) = match app.more.lines {
        Lines::Off => return,
        Lines::Lens => {
            let Some(p) = painter.ctx().pointer_latest_pos().filter(|p| whole.contains(*p)) else {
                return;
            };
            painter.ctx().request_repaint_after(std::time::Duration::from_millis(30));
            (egui::Rect::from_center_size(p, egui::vec2(220.0, 220.0)), true)
        }
        Lines::Half => {
            let mut r = whole;
            r.min.x = whole.center().x;
            (r, false)
        }
        Lines::Over => (whole, false),
    };
    let ppp = painter.ctx().pixels_per_point();
    let (w, h) = ((area.width() * ppp).round() as u32, (area.height() * ppp).round() as u32);
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return;
    }
    let corner = app.view.to_page(area.min);
    let zoom = app.view.zoom64() * f64::from(ppp);
    type Kept = ([u64; 8], egui::TextureHandle);
    let id = egui::Id::new("lines_through");
    let key = [
        app.engine.revision(),
        app.engine.instance(),
        u64::from(app.page.0),
        corner.x.to_bits(),
        corner.y.to_bits(),
        zoom.to_bits(),
        u64::from(w),
        u64::from(h),
    ];
    let kept = painter.ctx().data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == key);
    let texture = match kept {
        Some(k) => k.1,
        None => {
            let options = tracedraw_render::RenderOptions {
                width: w,
                height: h,
                view: tracedraw_render::ViewTransform {
                    zoom,
                    origin_x: -corner.x * zoom,
                    origin_y: corner.y * zoom,
                    stretch_y: 1.0,
                },
                wireframe: true,
                draft: true,
                ..Default::default()
            };
            let Some(pm) = tracedraw_render::render_page(app.doc(), app.page, &options) else {
                return;
            };
            let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data());
            let t = painter.ctx().load_texture("lines_through", image, egui::TextureOptions::LINEAR);
            painter.ctx().data_mut(|d| d.insert_temp(id, (key, t.clone())));
            t
        }
    };
    let edge = egui::Stroke::new(1.5, egui::Color32::from_gray(90));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    if round {
        let (c, r) = (area.center(), area.width() / 2.0);
        painter.circle_filled(c, r, egui::Color32::WHITE);
        let mut mesh = egui::Mesh::with_texture(texture.id());
        let mut put = |p: egui::Pos2| {
            let at = (p - area.min) / area.size();
            mesh.vertices.push(egui::epaint::Vertex { pos: p, uv: at.to_pos2(), color: egui::Color32::WHITE });
        };
        put(c);
        const N: u32 = 72;
        for i in 0..N {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            put(c + egui::vec2(a.cos(), a.sin()) * r);
        }
        for i in 0..N {
            mesh.add_triangle(0, 1 + i, 1 + (i + 1) % N);
        }
        painter.add(mesh);
        painter.circle_stroke(c, r, edge);
    } else {
        if app.more.lines == Lines::Half {
            painter.rect_filled(area, 0.0, egui::Color32::WHITE);
            painter.vline(area.left(), area.y_range(), edge);
        }
        let r = app.page_rect();
        let paper = egui::Rect::from_two_pos(
            app.view.to_screen(Point::new(r.x0, r.y0)),
            app.view.to_screen(Point::new(r.x1, r.y1)),
        );
        painter.with_clip_rect(area).rect_stroke(
            paper,
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_gray(150)),
            egui::StrokeKind::Middle,
        );
        painter.image(texture.id(), area, uv, egui::Color32::WHITE);
    }
}

/// View > Icon Sizes: the selection, or the page, as small pictures.
pub fn icon_window(app: &mut App, ctx: &egui::Context) {
    if !app.more.icons_open {
        return;
    }
    let mut open = true;
    egui::Window::new(tr("menu.view.icon_sizes"))
        .id(egui::Id::new("icon_sizes"))
        .open(&mut open)
        .default_pos(egui::pos2(260.0, 160.0))
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            let b = app.selection_bounds().unwrap_or_else(|| app.page_rect());
            let side = b.width().max(b.height());
            if !(side > 1e-6 && side.is_finite()) {
                return;
            }
            let c = b.center();
            let area = Rect::new(c.x - side / 2.0, c.y - side / 2.0, c.x + side / 2.0, c.y + side / 2.0);
            type Kept = ((u64, u64, Vec<ShapeId>, u64), Vec<egui::TextureHandle>);
            let key = (app.engine.revision(), app.engine.instance(), app.selection.clone(), u64::from(app.page.0));
            let id = egui::Id::new("icon_sizes_pictures");
            let kept = ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == key);
            const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 128];
            let pictures = match kept {
                Some(k) => k.1,
                None => {
                    let alone = if app.selection.is_empty() { None } else { app.selection_alone(area) };
                    let made: Vec<egui::TextureHandle> = SIZES
                        .iter()
                        .filter_map(|px| {
                            let (rgba, w, h) = match &alone {
                                Some(d) => {
                                    let page = d.pages.first()?;
                                    let whole = Rect::new(0.0, 0.0, page.size.width, page.size.height);
                                    let zoom = f64::from(*px) / whole.width().max(whole.height());
                                    crate::effect_drag_preview::render_area(d, page.id, whole, zoom - 1e-9)?
                                }
                                None => crate::effect_drag_preview::render_area(
                                    app.doc(),
                                    app.page,
                                    area,
                                    f64::from(*px) / side - 1e-9,
                                )?,
                            };
                            let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], &rgba);
                            Some(ctx.load_texture(format!("icon_{px}"), image, egui::TextureOptions::NEAREST))
                        })
                        .collect();
                    ui.data_mut(|d| d.insert_temp(id, (key, made.clone())));
                    made
                }
            };
            let ppp = ctx.pixels_per_point();
            for back in [egui::Color32::WHITE, egui::Color32::from_gray(40)] {
                egui::Frame::new().fill(back).inner_margin(8.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for t in &pictures {
                            ui.image((t.id(), t.size_vec2() / ppp));
                        }
                    });
                });
            }
            ui.label(SIZES.map(|s| s.to_string()).join("  ·  "));
        });
    app.more.icons_open = open;
}

pub(crate) fn file_items(app: &mut App, ui: &mut Ui) {
    access::without(|| {
        if item_described(ui, "menu.file.save_copy", "", app.has_document()) {
            app.save_copy();
        }
        if item_described(ui, "menu.file.layers_as_files", "", app.has_document()) {
            app.layers_as_files();
        }
        if item_described(ui, "menu.file.batch_convert", "", true) {
            app.open_batch_convert();
        }
        if item_described(ui, "menu.file.version_history", "", app.has_document()) {
            app.dialog = crate::ui::dialogs::Dialog::Versions(Default::default());
        }
        if item_described(ui, "menu.file.keep_version", "", app.has_document() && app.file.is_some()) {
            app.status = match app.keep_version_now("") {
                Ok(true) => tr("versions.kept"),
                Ok(false) => tr("versions.same"),
                Err(e) => e,
            };
        }
        if item_described(ui, "menu.file.compare", "", app.has_document()) {
            app.compare_with_file();
        }
    });
}

pub(crate) fn edit_items(app: &mut App, ui: &mut Ui) {
    let has = !app.selection.is_empty();
    access::without(|| {
        sub(ui, "menu.edit.paste_size", |ui| {
            access::without(|| {
                let can = has && app.copied_box().is_some();
                for (key, side, each) in SIZES {
                    if item(ui, key, "", can) {
                        app.paste_size(side, each);
                    }
                }
            });
        });
        if item_described(ui, "menu.edit.keep_selection", "", has) {
            app.keep_selection();
        }
        if item_described(ui, "menu.edit.selection_back", "", !app.more.selection.is_empty()) {
            app.bring_selection_back();
        }
    });
}

pub(crate) fn layout_items(app: &mut App, ui: &mut Ui) {
    let doc = app.has_document();
    access::without(|| {
        sub(ui, "menu.layout.layers", |ui| {
            access::without(|| {
                let (n, i) = app.own_layers().map_or((0, 0), |(l, i)| (l.len(), i));
                let (above, below) = (i + 1 < n, i > 0);
                let has = !app.selection.is_empty();
                if item(ui, "menu.layout.layer_new", "", doc) {
                    crate::ui::objects_docker::new_layer(app);
                }
                if item(ui, "menu.layout.layer_copy", "", n > 0) {
                    app.copy_layer();
                }
                if item(ui, "menu.layout.layer_from_group", "", app.selected_top_group().is_some()) {
                    app.group_to_layer();
                }
                if item(ui, "menu.layout.layer_to_group", "", n > 0) {
                    app.layer_to_group();
                }
                sep(ui);
                if item(ui, "menu.layout.layer_go_up", "", above) {
                    app.go_to_layer(true);
                }
                if item(ui, "menu.layout.layer_go_down", "", below) {
                    app.go_to_layer(false);
                }
                if item(ui, "menu.layout.layer_send_up", "", above && has) {
                    app.selection_to_layer(true);
                }
                if item(ui, "menu.layout.layer_send_down", "", below && has) {
                    app.selection_to_layer(false);
                }
                sep(ui);
                if item(ui, "menu.layout.layer_raise", "", above) {
                    app.place_layer(|i, _| Some(i + 1));
                }
                if item(ui, "menu.layout.layer_lower", "", below) {
                    app.place_layer(|i, _| i.checked_sub(1));
                }
                if item(ui, "menu.layout.layer_top", "", above) {
                    app.place_layer(|_, n| n.checked_sub(1));
                }
                if item(ui, "menu.layout.layer_bottom", "", below) {
                    app.place_layer(|_, _| Some(0));
                }
                sep(ui);
                let now = app.own_layers().and_then(|(l, i)| {
                    let l = app.doc().layer(l[i]).ok()?;
                    Some((l.id, l.visible, l.locked))
                });
                if check(ui, "menu.layout.layer_visible", "", now.is_some_and(|l| l.1)) {
                    if let Some((layer, visible, _)) = now {
                        app.picked_layer = Some(layer);
                        app.run(Command::SetLayerVisible { layer, visible: !visible });
                    }
                }
                if check(ui, "menu.layout.layer_locked", "", now.is_some_and(|l| l.2)) {
                    if let Some((layer, _, locked)) = now {
                        app.picked_layer = Some(layer);
                        app.run(Command::SetLayerLocked { layer, locked: !locked });
                    }
                }
            });
        });
        sub(ui, "menu.layout.page_guides", |ui| {
            access::without(|| {
                for (key, which) in PageGuides::ALL {
                    if item(ui, key, "", doc) {
                        app.add_page_guides(which);
                    }
                }
                sep(ui);
                if item(ui, "menu.layout.guides_delete_all", "", doc && !app.page_guides().is_empty()) {
                    app.delete_all_page_guides();
                }
            });
        });
        if item_described(ui, "menu.layout.seamless", "", doc) {
            app.seamless_page();
        }
        if item_described(ui, "menu.layout.dvd_cover", "", doc) {
            app.dvd_cover();
        }
    });
}

pub(crate) fn object_items(app: &mut App, ui: &mut Ui) {
    let has = !app.selection.is_empty();
    access::without(|| {
        if item_described(ui, "menu.object.swap_fill_outline", "", has) {
            app.swap_colors();
        }
        if item_described(ui, "menu.object.turn_upright", "", has) {
            app.turn_upright();
        }
        if item_described(ui, "menu.object.pattern_to_objects", "", app.pattern_filled().is_some()) {
            app.pattern_to_objects();
        }
        if item_described(ui, "menu.object.arrange_network", "", app.selection.len() > 1) {
            app.arrange_network();
        }
        if item_described(ui, "menu.object.approval", "", has) {
            app.open_approval();
        }
        if item_described(ui, "menu.object.quote", "", has) {
            app.open_quote();
        }
        if item_described(ui, "menu.object.color_chart", "", app.has_document()) {
            app.color_chart();
        }
    });
}

pub(crate) fn view_items(app: &mut App, ui: &mut Ui) {
    access::without(|| {
        sub(ui, "menu.view.lines", |ui| {
            access::without(|| {
                for l in Lines::ALL {
                    if radio(ui, l.key(), "", app.more.lines == l) {
                        app.more.lines = l;
                    }
                }
            });
        });
        if item(ui, "menu.view.zoom_half", "", true) {
            app.set_zoom_percent(50.0);
        }
        if item(ui, "menu.view.zoom_double", "", true) {
            app.set_zoom_percent(200.0);
        }
        if check(ui, "menu.view.icon_sizes", "", app.more.icons_open) {
            app.more.icons_open = !app.more.icons_open;
        }
        if check(ui, "menu.view.hide_bars", "", app.more.bars.is_some()) {
            app.toggle_bars();
        }
    });
}

pub(crate) fn text_items(app: &mut App, ui: &mut Ui, is_text: bool) {
    access::without(|| {
        if item_described(ui, "menu.text.identify_font", "", !app.selection.is_empty()) {
            app.open_identify_font();
        }
        if item_described(ui, "menu.text.fancy_letters", "", is_text) {
            app.fancy_letters();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(app: &mut App, r: Rect) -> ShapeId {
        app.new_shape(ShapeKind::Rect { rect: r, radius: 0.0, corners: None }).expect("rect")
    }

    fn size(app: &App, id: ShapeId) -> (f64, f64) {
        let b = app.doc().shape_on_page(id).expect("there").bounds();
        ((b.width() * 1e6).round() / 1e6, (b.height() * 1e6).round() / 1e6)
    }

    #[test]
    fn the_copied_size_goes_to_other_objects() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 30.0, 12.0));
        let b = rect(&mut app, Rect::new(50.0, 0.0, 60.0, 10.0));
        let c = rect(&mut app, Rect::new(90.0, 0.0, 95.0, 5.0));
        app.select(vec![a]);
        app.copy();
        app.select(vec![b, c]);
        assert!(app.paste_size(Side::Both, true));
        assert_eq!((size(&app, b), size(&app, c)), ((30.0, 12.0), (30.0, 12.0)));
        app.undo();
        app.select(vec![b, c]);
        app.paste_size(Side::Width, false);
        assert_eq!(size(&app, b).1, 10.0, "the height stays");
        assert!((app.selection_bounds().expect("box").width() - 30.0).abs() < 1e-6);
    }

    #[test]
    fn layers_from_the_keyboard() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        let b = rect(&mut app, Rect::new(20.0, 0.0, 30.0, 10.0));
        let names = |app: &App| app.doc().page(app.page).expect("page").layers.len();
        let start = names(&app);
        app.select(vec![a, b]);
        app.group_selection();
        app.group_to_layer();
        assert_eq!(names(&app), start + 1);
        let on = |app: &App, id| app.doc().locate(id).expect("on a layer").0;
        assert_eq!((Some(on(&app, a)), on(&app, b)), (app.picked_layer, on(&app, a)));
        app.select(vec![a]);
        app.selection_to_layer(false);
        assert_ne!(on(&app, a), on(&app, b));
        app.undo();
        app.undo();
        assert_eq!(names(&app), start, "one step");
        app.copy_layer();
        assert_eq!(names(&app), start + 1);
        let (ids, i) = app.own_layers().expect("layers");
        app.place_layer(|_, _| Some(0));
        assert_eq!(app.own_layers().expect("layers").0[0], ids[i]);
        app.layer_to_group();
        assert_eq!(app.selection.len(), 1);
    }

    #[test]
    fn guides_on_the_page_come_once() {
        let mut app = App::headless();
        for (_, w) in PageGuides::ALL {
            app.add_page_guides(w);
            app.add_page_guides(w);
        }
        assert_eq!(app.page_guides().len(), 4 + 2 + 4 + 4 + 2);
        let thirds = PageGuides::Thirds.lines(Rect::new(0.0, 0.0, 30.0, 60.0));
        assert!(thirds.contains(&GuideLine::Vertical { x: 10.0 }) && thirds.contains(&GuideLine::Horizontal { y: 20.0 }));
    }

    #[test]
    fn a_pattern_comes_back_as_objects() {
        let mut app = App::headless();
        let id = rect(&mut app, Rect::new(10.0, 10.0, 50.0, 50.0));
        let mut dot = Shape::new(
            app.engine.new_shape_id(),
            ShapeKind::Rect { rect: Rect::new(1.0, 1.0, 3.0, 3.0), radius: 0.0, corners: None },
        );
        dot.fill = Fill::Solid(Color::BLACK);
        let fill = Fill::Pattern(Pattern::Vector {
            shapes: vec![dot],
            tile: tracedraw_core::geometry::Size::new(5.0, 5.0),
            placement: Default::default(),
        });
        app.run(Command::SetFill { shapes: vec![id], fill });
        app.select(vec![id]);
        app.pattern_to_objects();
        let b = app.selection_bounds().expect("new objects");
        assert!(app.selection != [id] && (b.width() - 2.0).abs() < 1e-6);
        assert!(Rect::new(10.0, 10.0, 50.0, 50.0).contains(b.center()));
    }

    #[test]
    fn what_crosses_the_edge_comes_in_on_the_other_side() {
        let mut app = App::headless();
        let p = app.page_rect();
        rect(&mut app, Rect::new(p.x0 - 5.0, p.y0 - 5.0, p.x0 + 5.0, p.y0 + 5.0));
        rect(&mut app, Rect::new(p.x0 + 20.0, p.y0 + 20.0, p.x0 + 30.0, p.y0 + 30.0));
        app.select(vec![]);
        assert_eq!(app.seamless_page(), 3, "a corner shows in the three others");
    }

    #[test]
    fn a_network_opens_up_and_keeps_its_place() {
        let b = |x: f64, y: f64| Rect::new(x, y, x + 10.0, y + 10.0);
        let boxes = [b(0.0, 0.0), b(1.0, 0.0), b(0.0, 1.0), b(200.0, 0.0)];
        let d = network(&boxes, &[(0, 1), (1, 2), (2, 3)], 20.0);
        let now: Vec<Rect> = boxes.iter().zip(&d).map(|(b, d)| *b + *d).collect();
        for i in 0..4 {
            for j in i + 1..4 {
                let o = now[i].intersect(now[j]);
                assert!(!(o.width() > 1e-6 && o.height() > 1e-6), "{i} on {j}");
            }
        }
        assert!(now[2].center().distance(now[3].center()) < 60.0);
        assert_eq!(network(&boxes[..1], &[], 20.0), [Vec2::ZERO]);
    }

    #[test]
    fn the_chart_lists_each_colour_once_and_bars_come_back() {
        let mut app = App::headless();
        let a = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        let b = rect(&mut app, Rect::new(20.0, 0.0, 30.0, 10.0));
        app.run(Command::SetFill { shapes: vec![a, b], fill: Fill::Solid(Color::rgb8(200, 10, 10)) });
        app.run(Command::SetStroke { shapes: vec![a, b], stroke: None });
        app.select(vec![a, b]);
        app.group_selection();
        assert_eq!(app.color_chart(), 1, "the group's own colours are not used");
        let before = app.shown_bars();
        app.toggle_bars();
        assert!(!app.show_toolbox && !app.show_dockers);
        app.toggle_bars();
        assert!(app.shown_bars() == before);
    }

    #[test]
    fn a_copy_is_saved_and_the_drawing_stays_open() {
        let mut app = App::headless();
        rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        let dir = std::env::temp_dir().join(format!("cddraw-copy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        for name in ["one.tdraw", "one.cdr"] {
            assert!(app.save_copy_to(dir.join(name)));
            assert!(std::fs::metadata(dir.join(name)).expect("written").len() > 100);
        }
        assert!(app.file.is_none() && app.engine.is_dirty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_cover_with_its_spine_and_a_file_for_each_layer() {
        let mut app = App::headless();
        app.dvd_cover();
        let r = app.page_rect();
        assert_eq!((r.width(), r.height(), app.page_guides().len()), (274.0, 184.0, 2));
        app.undo();
        assert!(app.page_guides().is_empty() && app.page_rect().width() != 274.0);
        rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        app.copy_layer();
        assert_eq!(app.layers_as_files(), 2);
        app.layers_as_files();
        assert_eq!(app.export_assets.assets.len(), 2, "listed once");
    }

    #[test]
    fn tiles_start_edge_to_edge() {
        let mut app = App::headless();
        let id = rect(&mut app, Rect::new(0.0, 0.0, 10.0, 10.0));
        app.select(vec![id]);
        let ctx = egui::Context::default();
        app.open_tiles(&ctx);
        app.open_tiles(&ctx);
        let s = app.doc().find_shape(id).expect("there");
        assert_eq!(s.effects.len(), 1, "once");
        assert!((s.visual_bounds().width() - 40.0).abs() < 1.0);
    }
}
