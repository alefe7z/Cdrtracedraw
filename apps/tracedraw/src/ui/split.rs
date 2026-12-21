use crate::{
    app::{App, DockerTab},
    cut_tools::{cut_piece, cuttable, replace_with},
    i18n::tr,
    tools::Tool,
};
use crate::ui::tips::RichTip as _;
use egui::{Color32, Ui};
use tracedraw_core::{
    geometry::{Affine, BezPath, Point, Shape as _, Vec2},
    shaping::{self, FillRule, Op},
    LayerId, PageId, Shape, ShapeId, ShapeKind,
};
pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "menu.split.mode",
        &[
            "menu.split.half",
            "menu.split.parallel",
            "menu.split.grid",
            "menu.split.radial",
            "menu.split.free",
            "menu.split.curve",
        ],
    ),
    (
        "menu.split.quick",
        &[
            "menu.split.left",
            "menu.split.right",
            "menu.split.up",
            "menu.split.down",
            "menu.split.vertical",
            "menu.split.horizontal",
            "menu.split.diag",
            "menu.split.back",
        ],
    ),
    (
        "menu.split.distribution",
        &[
            "menu.split.equal",
            "menu.split.area",
            "menu.split.step",
            "menu.split.percent",
            "menu.split.progress",
            "menu.split.symmetric",
            "menu.split.custom",
        ],
    ),
    (
        "menu.split.fields",
        &[
            "menu.split.count",
            "menu.split.rows",
            "menu.split.angle",
            "menu.split.offset",
            "menu.split.measure",
            "menu.split.kerf",
            "menu.split.gap",
            "menu.split.expression",
        ],
    ),
    (
        "menu.split.origin",
        &[
            "menu.split.fromleft",
            "menu.split.fromright",
            "menu.split.fromtop",
            "menu.split.frombottom",
        ],
    ),
    (
        "menu.split.result",
        &[
            "menu.split.all",
            "menu.split.invert",
            "menu.split.prev",
            "menu.split.next",
            "menu.split.toggle",
        ],
    ),
    (
        "menu.split.options",
        &["menu.split.snap", "menu.split.keep", "menu.split.live"],
    ),
    (
        "menu.split.execute",
        &[
            "menu.split.save",
            "menu.split.load",
            "menu.split.reset",
            "menu.split.apply",
            "menu.split.repeat",
        ],
    ),
    (
        "menu.split.lines",
        &[
            "menu.split.previous_line",
            "menu.split.next_line",
            "menu.split.lock_line",
            "menu.split.position",
            "menu.split.clear_lines",
            "menu.split.protect",
            "menu.split.clearance",
        ],
    ),
];
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Spec {
    positions: std::collections::BTreeMap<usize, f64>,
    locked: std::collections::BTreeSet<usize>,
    protect: bool,
    clearance: f64,
    mode: usize,
    dist: usize,
    n: usize,
    rows: usize,
    angle: f64,
    offset: f64,
    measure: f64,
    kerf: f64,
    gap: f64,
    expr: String,
    line: Option<(Point, Point)>,
    keep: bool,
    snap: bool,
    live: bool,
}
impl Default for Spec {
    fn default() -> Self {
        Self {
            positions: Default::default(),
            locked: Default::default(),
            protect: false,
            clearance: 0.,
            mode: 0,
            dist: 0,
            n: 4,
            rows: 2,
            angle: 90.,
            offset: 0.,
            measure: 25.,
            kerf: 0.,
            gap: 0.,
            expr: "20+40+60".into(),
            line: None,
            keep: false,
            snap: true,
            live: true,
        }
    }
}
type Target = (Shape, LayerId, usize);
type Key = (u64, u64, PageId, Vec<ShapeId>, Spec);
#[derive(Default)]
pub struct State {
    spec: Spec,

    last: Option<(Spec, std::collections::BTreeSet<usize>)>,
    focus: Option<usize>,
    start: Option<Point>,
    omitted: std::collections::BTreeSet<usize>,
    current: usize,
    line_index: usize,
    cache: Option<(Key, Vec<(Target, Vec<BezPath>)>)>,
    drag: Option<(Point, f64)>,
}
fn area(p: &BezPath) -> f64 {
    shaping::filled_area(p, FillRule::EvenOdd)
}
fn polygon(points: impl IntoIterator<Item = Point>) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.into_iter().enumerate() {
        if i == 0 {
            path.move_to(p)
        } else {
            path.line_to(p)
        }
    }
    path.close_path();
    path
}
fn axis(deg: f64) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec2::new(s, -c)
}
// Distances are measured from the projected starting edge, in page mm.
fn position(s: &Spec, i: usize, width: f64) -> f64 {
    s.positions
        .get(&i)
        .copied()
        .unwrap_or(width * (i + 1) as f64 / s.n as f64 + s.offset)
}
fn width(app: &App) -> Option<f64> {
    let b = app.selection_bounds()?;
    let v = axis(app.split.spec.angle);
    Some(v.x.abs() * b.width() + v.y.abs() * b.height())
}
fn manual(s: &Spec) -> bool {
    s.mode == 1 && s.dist == 0
}
fn crosses_hole(p: &BezPath, c: Point, v: Vec2, cuts: &[f64], margin: f64) -> bool {
    let loops: Vec<_> = shaping::contours(p)
        .into_iter()
        .filter(|a| a.len() > 2)
        .map(|a| {
            let pts: Vec<_> = a.into_iter().map(|[x, y]| Point::new(x, y)).collect();
            (polygon(pts.iter().copied()), pts)
        })
        .collect();
    loops.iter().enumerate().any(|(i, (_, pts))| {
        if loops
            .iter()
            .enumerate()
            .filter(|(j, (q, _))| *j != i && q.contains(pts[0]))
            .count()
            % 2
            == 0
        {
            return false;
        }
        let (lo, hi) = pts
            .iter()
            .map(|a| (*a - c).dot(v))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| {
                (l.min(x), h.max(x))
            });
        cuts.iter().any(|x| *x >= lo - margin && *x <= hi + margin)
    })
}
fn strips(p: &BezPath, s: &Spec, v: Vec2, n: usize) -> Vec<BezPath> {
    let b = p.bounding_box();
    let c = b.center();
    let h = (v.x.abs() * b.width() + v.y.abs() * b.height()) / 2.;
    let m = b.width() + b.height() + 1.;
    let t = Vec2::new(-v.y, v.x) * m;
    let strip =
        |l: f64, r: f64| polygon([c + v * l - t, c + v * r - t, c + v * r + t, c + v * l + t]);
    let mut cuts = vec![-m];
    if s.mode == 4 {
        let Some((a, _)) = s.line else { return vec![] };
        cuts.push((a - c).dot(v) + s.offset);
    } else if s.mode == 1 && s.dist == 6 {
        let mut x = -h;
        for part in s.expr.split('+').take(64) {
            let Ok(d) = part.trim().trim_end_matches("mm").parse::<f64>() else {
                return vec![];
            };
            if d <= 0. {
                return vec![];
            }
            x += d;
            cuts.push(x + s.offset);
        }
    } else {
        let dist = if s.mode == 1 { s.dist } else { 0 };
        let total = if dist == 1 { area(p) } else { 0. };
        let weight = |i: usize| if dist == 5 { i.min(n + 1 - i) } else { i };
        let sum = (1..=n).map(weight).sum::<usize>() as f64;
        for i in 1..n {
            let f = i as f64 / n as f64;
            let x = match dist {
                1 => {
                    let (mut l, mut r) = (-h, h);
                    for _ in 0..24 {
                        let mid = (l + r) / 2.;
                        if area(&shaping::overlay(p, &strip(-m, mid), Op::Intersect)) < total * f {
                            l = mid
                        } else {
                            r = mid
                        }
                    }
                    (l + r) / 2.
                }
                2 => -h + s.measure * i as f64,
                3 => -h + 2. * h * s.measure * i as f64 / 100.,
                4 | 5 => -h + 2. * h * (1..=i).map(weight).sum::<usize>() as f64 / sum,
                _ => h * (2. * f - 1.),
            };
            cuts.push(if manual(s) {
                position(s, i - 1, 2. * h) - h
            } else {
                x + s.offset
            });
        }
    }
    if s.protect && crosses_hole(p, c, v, &cuts[1..], s.clearance + s.kerf / 2.) {
        return vec![];
    }
    if cuts.len() > 64
        || cuts[1..]
            .iter()
            .any(|x| !x.is_finite() || x.abs() + s.kerf / 2. >= h)
    {
        return vec![];
    }
    cuts.push(m);
    if cuts.windows(2).any(|w| w[1] - w[0] <= s.kerf) {
        return vec![];
    }
    cuts.windows(2)
        .map(|w| {
            shaping::overlay(
                p,
                &strip(w[0] + s.kerf / 2., w[1] - s.kerf / 2.),
                Op::Intersect,
            )
        })
        .collect()
}
fn divide(p: &BezPath, s: &Spec, cutter: Option<(&BezPath, bool)>) -> Vec<BezPath> {
    let v = axis(s.angle);
    let mut out = match s.mode {
        2 => {
            if s.n * s.rows > 256 {
                return vec![];
            }
            let mut parts = vec![];
            let rows = strips(
                p,
                &Spec {
                    offset: 0.,
                    ..s.clone()
                },
                Vec2::new(-v.y, v.x),
                s.rows,
            );
            for a in strips(p, s, v, s.n) {
                for b in &rows {
                    parts.push(shaping::overlay(&a, b, Op::Intersect));
                }
            }
            parts
        }
        3 => {
            let b = p.bounding_box();
            let c = b.center();
            let r = 3. * (b.width() + b.height());
            let step = 360. / s.n as f64;
            (0..s.n)
                .map(|i| {
                    let a = s.angle + i as f64 * step;
                    let tip =
                        c + axis(a + step / 2.) * (s.kerf / (2. * (step / 2.).to_radians().sin()));
                    let mask = polygon([
                        tip,
                        tip + axis(a) * r,
                        tip + axis(a + step / 2.) * r,
                        tip + axis(a + step) * r,
                    ]);
                    shaping::overlay(p, &mask, Op::Intersect)
                })
                .collect()
        }
        4 => {
            let Some((a, b)) = s.line else { return vec![] };
            let d = b - a;
            if d.hypot() < 1e-6 {
                return vec![];
            }
            strips(p, s, Vec2::new(-d.y, d.x) / d.hypot(), 2)
        }
        5 => match cutter {
            Some((q, true)) => vec![
                shaping::overlay(p, q, Op::Intersect),
                shaping::overlay(p, q, Op::Trim),
            ],
            Some((q, false)) => shaping::slice_open(p, std::slice::from_ref(q)),
            None => vec![],
        },
        _ => strips(p, s, v, if s.mode == 0 { 2 } else { s.n }),
    };
    out.retain(|a| !a.is_empty() && area(a) > 1e-9);
    if out.len() < 2 {
        return vec![];
    }
    if s.gap > 0. {
        let center = p.bounding_box().center();
        let mid = (out.len() - 1) as f64 / 2.;
        for (i, path) in out.iter_mut().enumerate() {
            let delta = if matches!(s.mode, 0 | 1) {
                v * ((i as f64 - mid) * s.gap)
            } else {
                let d = path.bounding_box().center() - center;
                d * (s.gap / 2. / d.hypot().max(1e-9))
            };
            *path = Affine::translate(delta) * &*path;
        }
    }
    out
}
fn refresh(app: &mut App) {
    let key = (
        app.engine.instance(),
        app.engine.revision(),
        app.page,
        app.selection.clone(),
        app.split.spec.clone(),
    );
    if app.split.cache.as_ref().is_some_and(|c| c.0 == key) {
        return;
    }
    let mut targets = app.grid_cut_targets();
    let mut cutter = None;
    if key.4.mode == 5 {
        if let Some(id) = app.selection.last() {
            targets.retain(|t| t.0.id != *id);
            if let Ok((_, s)) = app.doc().shape(*id) {
                let closed = !matches!(s.kind, ShapeKind::Path { closed: false, .. });
                cutter = Some((
                    if closed {
                        crate::ops::shaping_area(s)
                    } else {
                        s.page_path()
                    },
                    closed,
                ));
            }
        }
    }
    targets.sort_by_key(|t| std::cmp::Reverse(t.2));
    let mut plan = vec![];
    for target in targets {
        if !cuttable(&target.0)
            || !app
                .doc()
                .layer(target.1)
                .is_ok_and(|l| l.visible && !l.locked)
        {
            continue;
        }
        let paths = divide(
            &crate::ops::shaping_area(&target.0),
            &key.4,
            cutter.as_ref().map(|(q, b)| (q, *b)),
        );
        if paths.is_empty() {
            plan.clear();
            break;
        }
        plan.push((target, paths));
    }
    app.split.cache = Some((key, plan));
}
fn apply(app: &mut App) {
    refresh(app);
    let Some((_, plan)) = &app.split.cache else {
        return;
    };
    if plan.is_empty() {
        app.status = tr("menu.split.invalid");
        return;
    }
    let mut cmds = vec![];
    let mut ids = vec![];
    for ((src, l, i), paths) in plan {
        let mut made = vec![];
        for (j, path) in paths.iter().enumerate() {
            if app.split.omitted.contains(&j) {
                continue;
            }
            let id = app.engine.new_shape_id();
            ids.push(id);
            made.push(cut_piece(id, path.clone(), src));
        }
        if made.is_empty() {
            app.status = tr("menu.split.none");
            return;
        }
        let keep = app.split.spec.keep;
        replace_with(&mut cmds, *l, *i + usize::from(keep), src.id, made);
        if keep {
            cmds.pop();
        }
    }
    if let Err(err) = app.engine.run_batch("Split objects", &cmds) {
        app.status = err.to_string();
        return;
    }
    app.split.last = Some((app.split.spec.clone(), app.split.omitted.clone()));
    app.split.cache = None;
    app.status = format!("{} · {}", tr("menu.split.done"), ids.len());
    app.select(ids);
}
fn count(app: &App) -> usize {
    app.split
        .cache
        .as_ref()
        .and_then(|c| c.1.iter().map(|t| t.1.len()).max())
        .unwrap_or(0)
}
fn open(app: &mut App) {
    if !app.docker_shown(DockerTab::SplitObjects) {
        app.open_docker(DockerTab::SplitObjects)
    }
}
fn parse(spec: &mut Spec) {
    let text = spec.expr.trim().replace(',', ".").replace(' ', "");
    let num = |v: &str| v.parse::<usize>().ok().filter(|v| (2..=64).contains(v));
    if let Some((a, b)) = text.split_once('x') {
        if let Some(n) = num(a) {
            spec.n = n;
            spec.mode = 1;
            spec.dist = 0;
            if let Some(rows) = num(b) {
                spec.rows = rows;
                spec.mode = 2;
            }
        }
    } else if let Some((a, b)) = text.split_once('/') {
        if let (Ok(a), Some(n)) = (a.parse::<f64>(), num(b)) {
            if a == 360. {
                spec.mode = 3;
                spec.n = n;
            }
        }
    } else {
        spec.mode = 1;
        spec.dist = 6;
        for (suffix, d) in [("%", 3), ("mm", 2)] {
            if let Some(value) = text
                .strip_suffix(suffix)
                .and_then(|x| x.parse::<f64>().ok())
                .filter(|x| x.is_finite() && *x > 0.)
            {
                spec.measure = value;
                spec.dist = d;
                if d == 3 {
                    spec.n = (100. / value).ceil().clamp(2., 64.) as usize
                }
            }
        }
        spec.expr = text;
    }
}
pub fn action(app: &mut App, key: &str) {
    let Some((g, i)) = GROUPS
        .iter()
        .enumerate()
        .find_map(|(g, (_, keys))| keys.iter().position(|k| *k == key).map(|i| (g, i)))
    else {
        return;
    };
    if g == 5 {
        refresh(app)
    }
    let n = count(app).max(1);
    let span = width(app);
    let st = &mut app.split;
    if matches!(g, 0 | 1 | 2 | 4) {
        st.omitted.clear();
        st.current = 0;
        st.start = None;
        st.drag = None;
    }
    let s = &mut st.spec;
    match g {
        0 => {
            s.mode = i;
            if i == 4 {
                s.line = None;
                app.set_tool(Tool::Pick);
            }
            open(app)
        }
        1 => {
            s.mode = 0;
            s.angle = [90., 90., 0., 0., 90., 0., 45., 135.][i];
            s.offset = 0.;
            if i < 4 {
                st.omitted.insert(1 - i % 2);
            }
            apply(app);
            app.split.omitted.clear();
        }
        2 => {
            s.mode = 1;
            s.dist = i;
            open(app)
        }
        3 => {
            match i {
                0 if !matches!(s.mode, 1..=3) => s.mode = 1,
                1 => s.mode = 2,
                2 if s.mode > 3 => s.mode = 0,
                3 if matches!(s.mode, 3 | 5) => s.mode = 0,
                4 => {
                    s.mode = 1;
                    if s.dist != 3 {
                        s.dist = 2
                    }
                }
                5 if s.mode == 5 => s.mode = 0,
                _ => {}
            }
            st.focus = Some(i);
            open(app)
        }
        4 => {
            s.angle = [90., -90., 0., 180.][i];
            if s.mode >= 3 {
                s.mode = 1
            }
            open(app)
        }
        5 => {
            match i {
                0 => st.omitted.clear(),
                1 => st.omitted = (0..n).filter(|j| !st.omitted.contains(j)).collect(),
                2 => st.current = (st.current + n - 1) % n,
                3 => st.current = (st.current + 1) % n,
                _ => {
                    st.current %= n;
                    if !st.omitted.remove(&st.current) {
                        st.omitted.insert(st.current);
                    }
                }
            }
            open(app)
        }
        8 => {
            if i == 5 {
                s.protect = !s.protect;
                if s.protect && matches!(s.mode, 3 | 5) {
                    s.mode = 1;
                }
            } else if i == 6 {
                st.focus = Some(9);
                if matches!(s.mode, 3 | 5) {
                    s.mode = 1;
                }
            } else {
                s.mode = 1;
                s.dist = 0;
                st.line_index %= s.n - 1;
                let j = st.line_index;
                match i {
                    0 => st.line_index = (j + s.n - 2) % (s.n - 1),
                    1 => st.line_index = (j + 1) % (s.n - 1),
                    2 => {
                        if !s.locked.remove(&j) {
                            if let Some(w) = span {
                                let x = position(s, j, w);
                                s.positions.insert(j, x);
                                s.locked.insert(j);
                            }
                        }
                    }
                    3 => st.focus = Some(8),
                    _ => s.positions.retain(|i, _| s.locked.contains(i)),
                }
            }
            open(app)
        }
        6 => match i {
            0 => s.snap = !s.snap,
            1 => s.keep = !s.keep,
            _ => s.live = !s.live,
        },
        _ => match i {
            0 => app.settings.split_preset = Some(Box::new(s.clone())),
            1 | 4 => {
                let saved = if i == 1 {
                    app.settings.split_preset.as_deref().cloned()
                } else {
                    st.last.as_ref().map(|x| x.0.clone())
                };
                if let Some(saved) = &saved {
                    if saved.mode > 5
                        || saved.dist > 6
                        || !(2..=64).contains(&saved.n)
                        || !(2..=64).contains(&saved.rows)
                    {
                        app.status = tr("menu.split.invalid");
                        return;
                    }
                    *s = saved.clone();
                    st.omitted.clear();
                    if i == 4 {
                        st.omitted = st.last.as_ref().unwrap().1.clone();
                        apply(app)
                    } else {
                        open(app)
                    }
                } else {
                    app.status = tr("menu.split.empty")
                }
            }
            2 => {
                *s = Spec::default();
                st.omitted.clear();
                st.start = None;
                st.drag = None;
                st.current = 0;
            }
            _ => apply(app),
        },
    }
}
fn color(i: usize) -> Color32 {
    [
        Color32::from_rgb(0, 180, 154),
        Color32::from_rgb(60, 151, 255),
        Color32::from_rgb(170, 104, 244),
        Color32::from_rgb(248, 139, 40),
    ][i % 4]
}
fn letter(i: usize) -> String {
    if i < 26 {
        ((65 + i) as u8 as char).to_string()
    } else {
        (i + 1).to_string()
    }
}
fn buttons(app: &mut App, ui: &mut Ui, g: usize) {
    ui.horizontal_wrapped(|ui| {
        for (i, &key) in GROUPS[g].1.iter().enumerate() {
            let s = &app.split.spec;
            if g == 8 && ((i < 5 && !manual(s)) || matches!(s.mode, 3 | 5)) {
                continue;
            }
            let mut selected = match g {
                0 => s.mode == i,
                2 => s.mode == 1 && s.dist == i,
                6 => [s.snap, s.keep, s.live][i],
                8 => match i {
                    2 => s.locked.contains(&app.split.line_index),
                    5 => s.protect,
                    _ => false,
                },
                _ => false,
            };
            let clicked = if g == 6 || (g == 8 && matches!(i, 2 | 5)) {
                ui.checkbox(&mut selected, tr(key)).rich_tip(tr(key)).clicked()
            } else {
                ui.selectable_label(selected, tr(key)).rich_tip(tr(key)).clicked()
            };
            if clicked {
                action(app, key)
            }
        }
    });
}
pub fn panel(app: &mut App, ui: &mut Ui) {
    use super::field::NumField;
    egui::ScrollArea::vertical().show(ui, |ui| {
        buttons(app, ui, 0);
        ui.collapsing(tr("menu.split.quick"), |ui| buttons(app, ui, 1))
            .header_response
            .rich_tip(tr("menu.split.quick"));
        ui.separator();
        if app.split.spec.mode == 1 {
            ui.label(tr("menu.split.distribution"));
            buttons(app, ui, 2);
        }
        if app.split.spec.mode == 4 {
            ui.label(tr("menu.split.pick"));
        }
        if app.split.spec.mode == 5 {
            ui.label(tr("menu.split.last"));
        }
        if app.split.spec.mode < 3 {
            ui.collapsing(tr("menu.split.origin"), |ui| buttons(app, ui, 4))
                .header_response
                .rich_tip(tr("menu.split.origin"));
        }
        let span = width(app);
        let focus = app.split.focus.take();
        let s = &mut app.split.spec;
        egui::Grid::new("split_values").show(ui, |ui| {
            macro_rules! field {
                ($i:expr,$field:ident,$range:expr,$unit:expr,$show:expr) => {
                    if $show || focus == Some($i) {
                        ui.label(tr(GROUPS[3].1[$i]));
                        ui.add(
                            NumField::new(&mut s.$field)
                                .range($range)
                                .suffix($unit)
                                .width(98.)
                                .focus(focus == Some($i)),
                        )
                        .rich_tip(tr(GROUPS[3].1[$i]));
                        ui.end_row();
                    }
                };
            }
            field!(0, n, 2..=64, "", matches!(s.mode, 1..=3));
            field!(1, rows, 2..=64, "", s.mode == 2);
            field!(2, angle, -360.0..=360.0, "°", s.mode < 4);
            field!(
                3,
                offset,
                -100000.0..=100000.0,
                " mm",
                !matches!(s.mode, 3 | 5)
            );
            field!(
                4,
                measure,
                0.001..=100000.0,
                if s.dist == 3 { " %" } else { " mm" },
                s.mode == 1 && matches!(s.dist, 2 | 3)
            );
            field!(5, kerf, 0.0..=10000.0, " mm", s.mode != 5);
            field!(6, gap, 0.0..=10000.0, " mm", true);
        });
        if manual(s) {
            app.split.line_index %= s.n - 1;
            let idx = app.split.line_index;
            if let Some(w) = span {
                let mut x = position(s, idx, w);
                ui.horizontal(|ui| {
                    ui.label(format!("{} {}", tr("menu.split.position"), idx + 1));
                    if ui
                        .add_enabled(
                            !s.locked.contains(&idx),
                            NumField::new(&mut x)
                                .range(0.0..=w)
                                .focus(focus == Some(8))
                                .suffix(" mm"),
                        )
                        .rich_tip(tr("menu.split.position"))
                        .changed()
                    {
                        s.positions.insert(idx, x);
                    }
                });
            }
        }
        if !matches!(s.mode, 3 | 5) && (s.protect || focus == Some(9)) {
            ui.horizontal(|ui| {
                ui.label(tr("menu.split.clearance"));
                ui.add(
                    NumField::new(&mut s.clearance)
                        .range(0.0..=10000.0)
                        .focus(focus == Some(9))
                        .suffix(" mm"),
                )
                .rich_tip(tr("menu.split.clearance"));
            });
        }
        let r = ui.add(
            egui::TextEdit::singleline(&mut s.expr)
                .hint_text("6x · 3x4 · 25% · 20+40+60 · 360/12")
                .desired_width(ui.available_width()),
        );
        let r = r.rich_tip(tr("menu.split.expression"));
        if focus == Some(7) {
            r.request_focus();
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            parse(s)
        }
        ui.separator();
        if manual(&app.split.spec) {
            ui.label(tr("menu.split.lines"));
        }
        buttons(app, ui, 8);
        buttons(app, ui, 6);
        refresh(app);
        let n = count(app);
        ui.separator();
        ui.label(tr("menu.split.result"));
        if n == 0 {
            ui.weak(tr(if app.split.spec.protect {
                "menu.split.conflict"
            } else {
                "menu.split.invalid"
            }));
        } else {
            ui.horizontal_wrapped(|ui| {
                for i in 0..n {
                    let on = !app.split.omitted.contains(&i);
                    let label = egui::RichText::new(letter(i)).color(color(i));
                    if ui
                        .add(
                            egui::Button::new(label)
                                .selected(on)
                                .frame(app.split.current == i || on),
                        )
                        .clicked()
                    {
                        app.split.current = i;
                        action(app, "menu.split.toggle");
                    }
                }
            });
            if let Some(p) = app
                .split
                .cache
                .as_ref()
                .and_then(|c| c.1.first()?.1.get(app.split.current % n))
            {
                ui.label(format!(
                    "{}   {:.3} × {:.3} mm\n{:.3} mm²   ·   {:.3} mm",
                    letter(app.split.current % n),
                    p.bounding_box().width(),
                    p.bounding_box().height(),
                    area(p),
                    shaping::path_length(p)
                ));
            }
            buttons(app, ui, 5);
        }
        ui.separator();
        let made = app.split.cache.as_ref().map_or(0, |c| {
            c.1.iter()
                .map(|t| {
                    (0..t.1.len())
                        .filter(|i| !app.split.omitted.contains(i))
                        .count()
                })
                .sum::<usize>()
        });
        if ui
            .add_enabled(
                made > 0,
                egui::Button::new(format!("{} ({made})", tr("menu.split.apply")))
                    .selected(true)
                    .min_size(egui::vec2(ui.available_width(), 28.)),
            )
            .rich_tip(tr("menu.split.apply"))
            .clicked()
        {
            apply(app)
        }
        ui.horizontal_wrapped(|ui| {
            for &key in &[
                "menu.split.reset",
                "menu.split.repeat",
                "menu.split.save",
                "menu.split.load",
            ] {
                if ui.button(tr(key)).rich_tip(tr(key)).clicked() {
                    action(app, key)
                }
            }
        });
    });
}
fn active(app: &App) -> bool {
    app.docker_shown(DockerTab::SplitObjects)
        && app.drawing_shown()
        && app.pixel_edit.is_none()
        && app.symmetry_edit.is_none()
}
fn handle(app: &App) -> Option<Point> {
    let s = &app.split.spec;
    if !s.live || s.mode > 2 {
        return None;
    }
    let delta = if manual(s) {
        let w = width(app)?;
        position(s, app.split.line_index % (s.n - 1), w) - w / 2.
    } else {
        s.offset
    };
    Some(app.selection_bounds()?.center() + axis(s.angle) * delta)
}
pub fn input(app: &mut App, r: &egui::Response) -> bool {
    if !active(app) || app.tool != Tool::Pick || !matches!(app.dialog, super::dialogs::Dialog::None)
    {
        app.split.drag = None;
        return false;
    }
    let Some(pos) = r.ctx.pointer_hover_pos() else {
        return false;
    };
    let p = app.view.to_page(pos);
    if r.hovered() && app.split.spec.mode == 4 && app.split.spec.line.is_none() {
        r.ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if r.ctx.input(|i| i.pointer.primary_clicked()) {
            let p = if app.split.spec.snap {
                app.snap_point(p)
            } else {
                p
            };
            if let Some(a) = app.split.start.take() {
                app.split.spec.line = Some((a, p));
            } else {
                app.split.start = Some(p)
            }
        }
        return true;
    }
    if r.hovered()
        && handle(app).is_some_and(|h| app.view.to_screen(h).distance(pos) < 7.)
        && r.ctx.input(|i| i.pointer.primary_pressed())
    {
        let s = &app.split.spec;
        let i = app.split.line_index % (s.n - 1);
        if manual(s) && s.locked.contains(&i) {
            return true;
        }
        let x = if manual(s) {
            position(s, i, width(app).unwrap_or_default())
        } else {
            s.offset
        };
        app.split.drag = Some((p, x));
    }
    if let Some((a, offset)) = app.split.drag {
        if !r.ctx.input(|i| i.pointer.primary_down()) {
            app.split.drag = None;
        } else {
            let p = if app.split.spec.snap {
                app.snap_point(p)
            } else {
                p
            };
            let s = &mut app.split.spec;
            let x = offset + (p - a).dot(axis(s.angle));
            if manual(s) {
                s.positions.insert(app.split.line_index % (s.n - 1), x);
            } else {
                s.offset = x;
            }
        }
        return true;
    }
    false
}
pub fn paint(app: &mut App, p: &egui::Painter) {
    if !active(app) || !app.split.spec.live {
        return;
    }
    refresh(app);
    if let Some((_, plan)) = &app.split.cache {
        for (_, parts) in plan {
            for (i, part) in parts.iter().enumerate() {
                let col = if app.split.omitted.contains(&i) {
                    Color32::GRAY
                } else {
                    color(i)
                };
                for (mut pts, closed) in crate::canvas::flatten(part, &app.view) {
                    if closed && !pts.is_empty() {
                        pts.push(pts[0])
                    }
                    p.add(egui::Shape::line(pts, (1.8, col)));
                }
                let pt = app.view.to_screen(part.bounding_box().center());
                p.circle_filled(pt, 10., col);
                p.text(
                    pt,
                    egui::Align2::CENTER_CENTER,
                    letter(i),
                    egui::FontId::proportional(12.),
                    Color32::BLACK,
                );
            }
        }
    }
    let s = &app.split.spec;
    if manual(s) && app.selection.len() == 1 {
        if let (Some(w), Some(b)) = (width(app), app.selection_bounds()) {
            let v = axis(s.angle);
            let t = Vec2::new(-v.y, v.x);
            let step = w * app.view.zoom64() / s.n as f64;
            for i in 0..s.n - 1 {
                let d = position(s, i, w);
                let pt = app.view.to_screen(
                    b.center() + v * (d - w / 2.) + t * (b.height().min(b.width()) * 0.28),
                );
                if step > 65. || i == app.split.line_index {
                    let label = format!("{d:.2} mm");
                    let rect = egui::Rect::from_center_size(pt, egui::vec2(76., 18.));
                    p.rect_filled(rect, 2., Color32::from_gray(35));
                    p.text(
                        pt,
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(11.),
                        if s.locked.contains(&i) {
                            Color32::YELLOW
                        } else {
                            Color32::WHITE
                        },
                    );
                }
            }
        }
    }
    if let Some(h) = handle(app).or(app.split.start) {
        p.circle(
            app.view.to_screen(h),
            5.,
            Color32::WHITE,
            (1.5, Color32::BLUE),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    fn plate() -> BezPath {
        Rect::new(0., 0., 240., 100.).to_path(0.01)
    }
    #[test]
    fn layouts_preserve_area_and_holes() {
        let p = shaping::overlay(
            &plate(),
            &Rect::new(5., 10., 15., 20.).to_path(0.01),
            Op::Trim,
        );
        for (mode, n) in [(0, 2), (1, 4), (2, 8), (3, 4), (4, 2)] {
            let s = Spec {
                mode,
                line: Some((Point::new(0., 0.), Point::new(240., 100.))),
                ..Spec::default()
            };
            let pieces = divide(&p, &s, None);
            assert_eq!(pieces.len(), n);
            assert!(
                (pieces.iter().map(area).sum::<f64>() - 23900.).abs() < 0.1,
                "mode {mode}"
            );
        }
        let v = divide(
            &p,
            &Spec {
                mode: 1,
                dist: 1,
                ..Spec::default()
            },
            None,
        );
        assert_eq!(v.len(), 4);
        assert!(v.iter().all(|q| (area(q) - 5975.).abs() < 0.1));
    }
    #[test]
    fn positions_and_hole_clearance() {
        let p = shaping::overlay(
            &plate(),
            &Rect::new(63., 10., 70., 20.).to_path(0.01),
            Op::Trim,
        );
        let mut s = Spec {
            mode: 1,
            protect: true,
            clearance: 4.,
            ..Spec::default()
        };
        assert!(divide(&p, &s, None).is_empty());
        s.positions.insert(0, 50.);
        let parts = divide(&p, &s, None);
        assert_eq!(parts.len(), 4);
        assert!((parts[0].bounding_box().width() - 50.).abs() < 0.001);
    }
    #[test]
    fn curve_and_kerf() {
        let mut s = Spec {
            mode: 5,
            ..Spec::default()
        };
        let q = Rect::new(10., 10., 30., 30.).to_path(0.01);
        assert_eq!(divide(&plate(), &s, Some((&q, true))).len(), 2);
        let mut line = BezPath::new();
        line.move_to((50., -10.));
        line.line_to((50., 110.));
        assert_eq!(divide(&plate(), &s, Some((&line, false))).len(), 2);
        s.mode = 0;
        s.kerf = 2.;
        let v = divide(&plate(), &s, None);
        assert_eq!(v.len(), 2);
        assert!((area(&v[0]) - 11900.).abs() < 0.01);
        s.kerf = 250.;
        assert!(divide(&plate(), &s, None).is_empty());
    }
    #[test]
    fn expressions() {
        for (text, n) in [
            ("6x", 6),
            ("3x4", 12),
            ("25%", 4),
            ("20+40+60", 4),
            ("360/12", 12),
            ("30mm", 4),
        ] {
            let mut s = Spec {
                expr: text.into(),
                ..Spec::default()
            };
            parse(&mut s);
            assert_eq!(divide(&plate(), &s, None).len(), n, "{text}");
        }
    }
    #[test]
    fn quick_cut_undo_and_preserve() {
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0., 0., 240., 100.),
                radius: 0.,
                corners: None,
            })
            .unwrap();
        app.select(vec![id]);
        action(&mut app, "menu.split.right");
        assert_eq!(app.selection.len(), 1);
        assert!((app.selection_bounds().unwrap().x0 - 120.).abs() < 0.001);
        app.undo();
        assert!(app.doc().shape(id).is_ok());
        app.select(vec![id]);
        action(&mut app, "menu.split.keep");
        action(&mut app, "menu.split.vertical");
        assert_eq!(app.selection.len(), 2);
        assert!(app.doc().shape(id).is_ok());
        app.undo();
        assert_eq!(app.doc().pages[0].layers[0].shapes.len(), 1);
    }
}
