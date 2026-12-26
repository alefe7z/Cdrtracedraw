//! Help > Find Functions (Ctrl+Shift+P, or the field at the end of the
//! menu bar): a small box over the window that finds a menu command, a
//! panel or a tool by part of its name and runs it, or a setting of the
//! Options or of Document Setup by its label or its tip and opens its
//! page with the setting framed. The rows are grouped by kind, a typing
//! slip is forgiven, the English names are found in every language, and
//! the rows starred or chosen last come first in the empty box (#4574). The commands are those
//! of the menu bar, gathered by the same walk as Options > Customization
//! > Commands (`menus::commands`) when the box opens; a command runs as
//! its menu row would (`menus::run_command`). The settings are the
//! labels each options page shows (`options::settings_index`). See
//! `docs/behavior/command-search.md`. The drawings, objects, fonts,
//! colours and Help pages it finds too are in `search_content.rs`, and
//! the field of the title bar in `title_strip.rs`.

use crate::app::App;
use crate::i18n::tr;
use crate::theme::Tokens;
use crate::ui::btn_icons::IconUi;
use crate::ui::tips::RichTip;
use egui::{Key, Modifiers};

/// The menu row that opens the box: not listed in it.
pub const MENU_KEY: &str = "menu.help.search_commands";
/// The menu row that opens the search in the field shown: not listed.
pub const MENU_ALL: &str = "menu.help.search_all";
/// The most rows a group that a drawing, the fonts, the colours or the
/// Help fill shows for what is typed.
const CONTENT_ROWS: usize = 60;

/// The width of the box, points.
const WIDTH: f32 = 460.0;
/// The height of its list, points.
const LIST_H: f32 = 340.0;
/// The smallest box the corner can drag it to, points.
const MIN_W: f32 = 300.0;
const MIN_LIST_H: f32 = 90.0;

/// The box's width and list height: the size the user left it at with
/// the corner, else the usual one, kept inside the window. The list
/// always takes this height, so it never stays cut to the few rows of
/// an earlier search.
pub fn box_size(saved: Option<[f32; 2]>, screen: egui::Vec2) -> egui::Vec2 {
    let [w, h] = saved.unwrap_or([WIDTH, LIST_H]);
    let max_w = (screen.x - 24.0).max(MIN_W);
    // The box hangs 72 points from the top; the text box, the frame and
    // the corner take about 90 more.
    let max_h = (screen.y - 72.0 - 90.0).max(MIN_LIST_H);
    egui::vec2(
        if w.is_finite() { w } else { WIDTH }.clamp(MIN_W, max_w),
        if h.is_finite() { h } else { LIST_H }.clamp(MIN_LIST_H, max_h),
    )
}

/// What a row of the box does when chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// Run the menu command.
    Command,
    /// Open the options page (and tab of Options > Text) showing the
    /// setting, framed.
    Setting {
        page: crate::ui::options::OptionsPage,
        tab: usize,
    },
    /// Pick the tool (#4574).
    Tool(crate::tools::Tool),
    /// Open the panel, or bring it to the front (#4574).
    Panel(crate::app::DockerTab),
    /// Click a control of a bar, panel or dialog (`ctl.` ids) or a
    /// property bar button (`bar.` ids), when it is on screen.
    Control,
    /// Something of the drawing, the files, the fonts, the colours or
    /// the Help (`search_content.rs`).
    Content(super::search_content::Content),
}

/// The kinds the rows are grouped by, in the empty box's order (#4574).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Command,
    Panel,
    Tool,
    Setting,
    /// The controls of the bars, panels and dialogs (owner, 2026-12-15).
    Control,
    /// Open and recent drawings (this and the next: owner, 2026-12-26).
    File,
    /// Pages and layers of the drawing.
    Page,
    /// Objects, styles and symbols of the drawing.
    Object,
    Font,
    Color,
    Help,
}

impl Category {
    /// The kinds the empty box lists; the others show once something is
    /// typed.

    pub const ALL: [Category; 5] = [
        Category::Command,
        Category::Panel,
        Category::Tool,
        Category::Setting,
        Category::Control,
    ];

    /// The i18n key of the group's title.
    pub fn key(self) -> &'static str {
        match self {
            Category::Command => "command_search.cat_commands",
            Category::Panel => "command_search.cat_panels",
            Category::Tool => "command_search.cat_tools",
            Category::Setting => "command_search.cat_settings",
            Category::Control => "command_search.place_controls",
            Category::File => "search.cat_files",
            Category::Page => "search.cat_pages",
            Category::Object => "search.cat_objects",
            Category::Font => "search.cat_fonts",
            Category::Color => "search.cat_colors",
            Category::Help => "search.cat_help",
        }
    }
}

/// A menu command, a panel, a tool or a setting as the box lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Its i18n key, which runs it (a command) or names it (a setting,
    /// a tool).
    pub key: String,
    pub target: Target,
    pub category: Category,
    /// Its name and its menus ("Object > Align and Distribute"), in the
    /// interface language.
    pub name: String,
    pub place: String,
    /// The shortcut it runs with, if any.
    pub shortcut: String,
    /// A colour's patch, drawn before its name.
    pub swatch: Option<egui::Color32>,
    name_lc: String,
    /// Its English name, lower case, when the interface is in another
    /// language: typed in English, it is found too.
    en_lc: String,
    all_lc: String,
}

impl Found {
    pub fn new(key: &str, name: String, place: String, shortcut: String) -> Self {
        let name_lc = name.to_lowercase();
        let all_lc = format!(
            "{name_lc} {} {}",
            place.to_lowercase(),
            shortcut.to_lowercase()
        );
        Found {
            key: key.to_string(),
            target: Target::Command,
            category: Category::Command,
            name,
            place,
            shortcut,
            swatch: None,
            name_lc,
            en_lc: String::new(),
            all_lc,
        }
    }

    /// Its English name too, for an interface in another language.
    pub fn with_english(mut self, english: &str) -> Self {
        let en = english.trim().trim_end_matches("...").to_lowercase();
        if en != self.name_lc && !en.is_empty() {
            self.all_lc = format!("{} {en}", self.all_lc);
            self.en_lc = en;
        }
        self
    }

    /// More words it is found by, not shown.
    pub fn with_text(mut self, text: &str) -> Self {
        if !text.is_empty() {
            self.all_lc = format!("{} {}", self.all_lc, text.to_lowercase());
        }
        self
    }

    /// Whether it can be starred and listed as recent: what belongs to
    /// one drawing cannot, for its place in another is something else.
    fn keeps(&self) -> bool {
        !matches!(self.category, Category::Page | Category::Object)
            && !matches!(
                self.target,
                Target::Content(super::search_content::Content::Drawing(_))
            )
    }

    /// A setting: its label, the page it is on, and its tip, which the
    /// words typed may match too.
    pub fn setting(key: &str, name: String, place: String, tip: &str, target: Target) -> Self {
        let mut f = Found::new(key, name, place, String::new());
        f.all_lc = format!("{} {}", f.all_lc, tip.to_lowercase());
        f.target = target;
        f.category = Category::Setting;
        f
    }

    /// A tool of the toolbox, picked when chosen.
    pub fn tool(tool: crate::tools::Tool) -> Self {
        let key = format!("tool.{}", tool.id());
        let shortcut = tool.shortcut().unwrap_or_default().to_string();
        let mut f = Found::new(
            &key,
            tool.name(),
            tr("command_search.place_toolbox"),
            shortcut,
        );
        f.target = Target::Tool(tool);
        f.category = Category::Tool;
        f
    }

    /// A panel, opened (or brought to the front) when chosen.
    pub fn panel(tab: crate::app::DockerTab) -> Self {
        let place = format!(
            "{} > {}",
            tr("menu.window"),
            tr("menu.window.dockers").trim_end_matches("...")
        );
        let shortcut = tab.shortcut().to_string();
        let mut f = Found::new(tab.key(), tr(tab.key()), place, shortcut);
        f.target = Target::Panel(tab);
        f.category = Category::Panel;
        f
    }

    /// The row's own name, unique in the box, as the recent and starred
    /// lists keep it.
    pub fn id(&self) -> String {
        match self.target {
            Target::Command => self.key.clone(),
            Target::Setting { .. } => format!("setting:{}", self.key),
            Target::Tool(_) => format!("tool:{}", self.key),
            Target::Panel(_) => format!("panel:{}", self.key),
            Target::Control | Target::Content(_) => self.key.clone(),
        }
    }

    /// The setting `e` of the options pages, named in the interface
    /// language.
    fn of_setting(e: &crate::ui::options::SettingEntry) -> Self {
        let name = tr(&e.key);
        let name = name.trim().trim_end_matches([':', '\u{ff1a}']).trim();
        let tip = e.tip.as_deref().map(tr).unwrap_or_default();
        Found::setting(
            &e.key,
            name.to_string(),
            crate::ui::options::setting_place(e.page),
            &tip,
            Target::Setting {
                page: e.page,
                tab: e.tab,
            },
        )
    }

    /// The command `e` of the menu walk, named in the interface language.
    /// The rows of Window > Panels are panels.
    fn of(e: &crate::ui::menus::invoke::Entry) -> Self {
        let name = match crate::macros::command_name(&e.key) {
            Some((name, _)) => name,
            None => tr(&e.key),
        };
        let place = e
            .path
            .iter()
            .map(|k| tr(k).trim_end_matches("...").to_string())
            .collect::<Vec<_>>()
            .join(" > ");
        let shortcut = crate::ui::menus::invoke::shown_shortcut(&e.key, &e.shortcut);
        let mut f = Found::new(
            &e.key,
            name.trim_end_matches("...").to_string(),
            place,
            shortcut,
        );
        if e.path.iter().any(|k| k == "menu.window.dockers") {
            f.category = Category::Panel;
        }
        f
    }
}

/// The box's state.
#[derive(Debug, Default)]
pub struct CommandSearch {
    pub open: bool,
    pub query: String,
    /// The highlighted row, an index into the rows that can be chosen.
    pub selected: usize,
    /// The menu commands, then the settings, then the tools, gathered
    /// when the box opens.
    pub entries: Vec<Found>,
    /// The text box takes the keyboard on the next frame.
    focus: bool,
    /// The field it was opened from (the name its rectangle is kept
    /// under): the text is typed there and the list opens under it.
    at: Option<&'static str>,
    /// The rows last listed, and the text, starred and recent rows they
    /// were listed for.
    listed: Option<(String, Vec<String>, Vec<String>, Vec<Row>)>,
}

impl CommandSearch {
    /// Open the box empty; the commands are gathered when it is drawn.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.entries.clear();
        self.focus = true;
        self.at = None;
        self.listed = None;
    }

    /// Open it in the field whose rectangle is kept under `field`.
    pub fn open_at(&mut self, field: &'static str) {
        self.open();
        self.at = Some(field);
    }

    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.entries.clear();
        self.listed = None;
    }
}

/// Whether the letters of `q` (spaces aside) come in `text` in order.
fn in_order(q: &str, text: &str) -> bool {
    let mut letters = text.chars();
    q.chars()
        .filter(|c| !c.is_whitespace())
        .all(|c| letters.any(|t| t == c))
}

/// The edits (a letter added, left out, changed, or two swapped) that
/// turn `a` into `b`.
fn edits(a: &[char], b: &[char]) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[n][m]
}

/// Whether the typed word `w` is a slip of the name's word `t` or of its
/// start: one edit for a word of four letters or more, two from seven.
/// Shorter words must be typed right.
fn near(w: &str, t: &str) -> bool {
    let w: Vec<char> = w.chars().collect();
    if w.len() < 4 {
        return false;
    }
    let most = if w.len() >= 7 { 2 } else { 1 };
    let t: Vec<char> = t.chars().collect();
    if edits(&w, &t) <= most {
        return true;
    }
    t.len() > w.len() && edits(&w, &t[..w.len()]) <= most
}

/// The words of a name, split at anything not a letter or a digit.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}

/// How well `f` matches `q` (lower case, trimmed, not empty): 0 for a
/// name that begins with it, 1 for a name that holds it, 2 for a name
/// that holds each of its words, 3 for a slip of the whole name
/// ("elipse"), 4 for a name, menus and shortcut that together hold each
/// word, 5 for a name that holds its letters in order, 6 for words found
/// with a typing slip ("trasparency mode"); `None` when it does not
/// match. The English name counts as the name.
fn score(f: &Found, q: &str) -> Option<u8> {
    let names = [f.name_lc.as_str(), f.en_lc.as_str()];
    let names = || names.iter().filter(|n| !n.is_empty());
    if names().any(|n| n.starts_with(q)) {
        return Some(0);
    }
    if names().any(|n| n.contains(q)) {
        return Some(1);
    }
    let mut words_q = q.split_whitespace();
    if names().any(|n| words_q.clone().all(|w| n.contains(w))) {
        return Some(2);
    }
    if names().any(|n| near_whole(q, n)) {
        return Some(3);
    }
    if words_q.clone().all(|w| f.all_lc.contains(w)) {
        return Some(4);
    }
    if names().any(|n| in_order(q, n)) {
        return Some(5);
    }
    words_q
        .all(|w| f.all_lc.contains(w) || names().any(|n| words(n).any(|t| near(w, t))))
        .then_some(6)
}

/// Whether `q` is a slip of the whole name `name` (as [`near`], without
/// the name's start alone).
fn near_whole(q: &str, name: &str) -> bool {
    let q: Vec<char> = q.chars().collect();
    if q.len() < 4 {
        return false;
    }
    let most = if q.len() >= 7 { 2 } else { 1 };
    let n: Vec<char> = name.chars().collect();
    edits(&q, &n) <= most
}

/// The rows matching `query`, best first (among equals the commands,
/// then the tools, the panels and the settings, each in menu order), as
/// indices into `entries`: every row for an empty query.
pub fn ranked(entries: &[Found], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..entries.len()).collect();
    }
    let mut hits: Vec<(u8, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, f)| score(f, &q).map(|s| (s, i)))
        .collect();
    let kind = |i: usize| match entries[i].category {
        // A page of the Options dialog comes with the settings, after a
        // tool of the same name ("Ellipse").
        Category::Command if entries[i].key.starts_with(crate::ui::options::PAGE_COMMAND) => 3,
        Category::Command => 0,
        Category::Tool => 1,
        Category::Panel => 2,
        Category::Setting => 3,
        Category::Control => 4,
        Category::File => 5,
        Category::Page => 6,
        Category::Object => 7,
        Category::Font => 8,
        Category::Color => 9,
        Category::Help => 10,
    };
    hits.sort_by_key(|&(s, i)| (s, kind(i), i));
    hits.into_iter().map(|(_, i)| i).collect()
}

/// A line of the box's list: a group's title, or a row that can be
/// chosen (an index into the entries).
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Title(String),
    Item(usize),
}

/// How many rows the Recent group keeps.
pub const RECENT_MAX: usize = 8;

/// The list the box shows for `query` (#4574). Empty: the starred rows,
/// the rows chosen last, then every row grouped by kind. Typed: the
/// matches grouped by kind, the group with the best match first, each
/// group best first.
pub fn rows(entries: &[Found], query: &str, favorites: &[String], recent: &[String]) -> Vec<Row> {
    let mut out = Vec::new();
    let find = |id: &str| entries.iter().position(|f| f.id() == id);
    if query.trim().is_empty() {
        let fav: Vec<usize> = favorites.iter().filter_map(|id| find(id)).collect();
        if !fav.is_empty() {
            out.push(Row::Title(tr("command_search.favorites")));
            out.extend(fav.iter().map(|&i| Row::Item(i)));
        }
        let rec: Vec<usize> = recent
            .iter()
            .filter_map(|id| find(id))
            .filter(|i| !fav.contains(i))
            .take(RECENT_MAX)
            .collect();
        if !rec.is_empty() {
            out.push(Row::Title(tr("command_search.recent")));
            out.extend(rec.iter().map(|&i| Row::Item(i)));
        }
        for cat in Category::ALL {
            let mut first = true;
            for (i, f) in entries.iter().enumerate() {
                if f.category != cat {
                    continue;
                }
                if std::mem::take(&mut first) {
                    out.push(Row::Title(tr(cat.key())));
                }
                out.push(Row::Item(i));
            }
        }
        return out;
    }
    let hits = ranked(entries, query);
    let mut order: Vec<Category> = Vec::new();
    for &i in &hits {
        let c = entries[i].category;
        if !order.contains(&c) {
            order.push(c);
        }
    }
    for cat in order {
        out.push(Row::Title(tr(cat.key())));
        let most = if Category::ALL.contains(&cat) {
            usize::MAX
        } else {
            CONTENT_ROWS
        };
        out.extend(
            hits.iter()
                .filter(|&&i| entries[i].category == cat)
                .take(most)
                .map(|&i| Row::Item(i)),
        );
    }
    out
}

/// Put `id` first in the list of rows chosen last.
pub fn remember(recent: &mut Vec<String>, id: String) {
    recent.retain(|r| *r != id);
    recent.insert(0, id);
    recent.truncate(RECENT_MAX);
}

/// Star `id`, or take its star away.
pub fn toggle_favorite(favorites: &mut Vec<String>, id: String) {
    if favorites.contains(&id) {
        favorites.retain(|f| *f != id);
    } else {
        favorites.push(id);
    }
}

/// A five-pointed star centred on `c`, filled or drawn as an outline.
pub fn star(painter: &egui::Painter, c: egui::Pos2, r: f32, filled: bool, color: egui::Color32) {
    let pts: Vec<egui::Pos2> = (0..10)
        .map(|k| {
            let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
            let rr = if k % 2 == 0 { r } else { r * 0.45 };
            c + egui::vec2(a.cos(), a.sin()) * rr
        })
        .collect();
    if filled {
        // The star is a fan of triangles around its centre.
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(c, color);
        for p in &pts {
            mesh.colored_vertex(*p, color);
        }
        for k in 0..10u32 {
            mesh.add_triangle(0, 1 + k, 1 + (k + 1) % 10);
        }
        painter.add(mesh);
    } else {
        painter.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.0, color)));
    }
}

/// Every row of the box: the menu commands, the settings, then the
/// panels and the tools of the toolbox, with their English names.
fn gather(app: &mut App, ctx: &egui::Context) -> Vec<Found> {
    let english = crate::i18n::language() != "en";
    let en = |f: Found, key: &str| -> Found {
        match english.then(|| crate::i18n::english(key)).flatten() {
            Some(e) => f.with_english(&e),
            None => f,
        }
    };
    let entries = crate::ui::menus::commands(app, ctx);
    let mut found: Vec<Found> = entries
        .iter()
        .filter(|e| e.key != MENU_KEY && e.key != MENU_ALL)
        .map(|e| en(Found::of(e), &e.key))
        .collect();
    let settings = crate::ui::options::settings_index(app, ctx);
    found.extend(settings.iter().map(|e| {
        let f = Found::of_setting(e);
        let key = f.key.clone();
        en(f, &key)
    }));
    for tab in crate::app::DockerTab::ALL {
        let f = Found::panel(tab);
        let key = f.key.clone();
        found.push(en(f, &key));
    }
    for tool in crate::tools::Tool::ALL {
        if !tool.implemented() {
            continue;
        }
        let f = Found::tool(tool);
        let key = f.key.clone();
        found.push(en(f, &key));
    }
    for f in control_rows(app) {
        let key = f.key.strip_prefix(crate::ui::control_commands::PREFIX).unwrap_or(&f.key).to_string();
        found.push(en(f, &key));
    }
    found.extend(super::search_content::gather(app));
    found
}

/// Help > Search Everything: in the title bar's field, else in the menu
/// bar's, else in the box.
pub fn open_in_field(app: &mut App, ctx: &egui::Context) {
    let shown = |id: &str| ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id))).is_some();
    let title = super::title_strip::FIELD_RECT;
    if super::title_strip::on(app) && shown(title) {
        app.command_search.open_at(title);
    } else if app.settings.search_field && shown(FIELD_RECT) {
        app.command_search.open_at(FIELD_RECT);
    } else {
        app.command_search.open();
    }
}

/// Click the control `id` (a `ctl.` or `bar.` id) when it is next drawn.
pub fn run_control(ctx: &egui::Context, id: &str) {
    if id.starts_with(crate::ui::propbar::BAR_COMMAND) {
        crate::ui::propbar::fire_bar_command(id);
        ctx.request_repaint();
    } else {
        crate::ui::control_commands::fire(ctx, id);
    }
}

/// The rows of the controls of the bars, panels and dialogs, each a
/// command of its own (owner, 2026-12-15), and of the property bar's
/// buttons (#5040), with the user's shortcut for each.
fn control_rows(app: &App) -> Vec<Found> {
    let shortcut = |id: &str| {
        crate::shortcuts::keys_for(&app.settings.shortcuts, id, None)
            .into_iter()
            .next()
            .unwrap_or_default()
    };
    let place = tr("command_search.place_controls");
    let mut out: Vec<Found> = crate::ui::control_commands::known(&app.settings.control_commands)
        .into_iter()
        .map(|key| {
            let id = crate::ui::control_commands::id(&key);
            let mut f = Found::new(
                &id,
                crate::ui::control_commands::name(&key),
                place.clone(),
                shortcut(&id),
            );
            f.target = Target::Control;
            f.category = Category::Control;
            f
        })
        .collect();
    let bar = tr("options.property_bar_buttons");
    for (id, name) in crate::ui::propbar::seen_bar_commands() {
        let mut f = Found::new(&id, name, bar.clone(), shortcut(&id));
        f.target = Target::Control;
        f.category = Category::Control;
        out.push(f);
    }
    out
}

/// Where [`bar_field`] drew the field this frame (an `egui::Rect` in the
/// context's temporary data; the menu bar clears it before the menus are
/// drawn).
pub const FIELD_RECT: &str = "find_functions_field";

/// The Find Functions field at the end of the menu bar (#4574): it looks
/// like a search box and opens the box with a click. Drawn only when the
/// menu titles leave room for it.
pub fn bar_field(app: &mut App, ui: &mut egui::Ui) {
    const FIELD_W: f32 = 230.0;
    let kept = egui::Id::new(FIELD_RECT);
    ui.ctx().data_mut(|d| d.remove::<egui::Rect>(kept));
    if !app.settings.search_field || ui.available_width() < FIELD_W + 16.0 {
        return;
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add_space(6.0);
        let h = (ui.available_height() - 4.0).clamp(18.0, 24.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(FIELD_W, h), egui::Sense::click());
        let v = ui.visuals();
        let stroke = if resp.hovered() {
            v.widgets.hovered.bg_stroke
        } else {
            v.widgets.inactive.bg_stroke
        };
        let p = ui.painter();
        p.rect(
            rect,
            h / 2.0,
            v.extreme_bg_color,
            stroke,
            egui::StrokeKind::Inside,
        );
        let icon = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 13.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        );
        crate::ui::btn_icons::draw(p, icon, MENU_KEY, Tokens::text_dim());
        let keys = crate::shortcuts::keys_for(&app.settings.shortcuts, MENU_KEY, Some("Ctrl+Shift+P"))
            .into_iter()
            .next()
            .map(crate::shortcuts::shown)
            .unwrap_or_default();
        let right = p.text(
            egui::pos2(rect.right() - 9.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            &keys,
            egui::FontId::proportional(10.5),
            Tokens::text_dim(),
        );
        let room = (right.left() - icon.right() - 10.0).max(0.0);
        let galley = p.layout(
            tr("command_search.field"),
            egui::FontId::proportional(12.0),
            Tokens::text_dim(),
            room,
        );
        let galley_h = galley.rows.first().map_or(12.0, |r| r.height());
        p.with_clip_rect(rect.shrink(2.0)).galley(
            egui::pos2(icon.right() + 6.0, rect.center().y - galley_h / 2.0),
            galley,
            Tokens::text_dim(),
        );
        // Where the field is this frame: the part of the bar that moves
        // the window stops short of it (#5684).
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new(FIELD_RECT), rect));
        if resp
            .clone()
            .rich_tip(crate::ui::tips::pair(MENU_KEY, "command_search.field_tip"))
            .clicked()
        {
            app.command_search.open_at(FIELD_RECT);
        }
        resp.context_menu(|ui| {
            if ui.ibutton("command_search.hide_field").clicked() {
                app.settings.search_field = false;
                ui.close();
            }
        });
    });
}

/// The box, while it is open: the text box, the matching rows grouped by
/// kind and what the keys do. A command chosen runs on the next frame,
/// through the menus like a shortcut of the user's.
pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.command_search.open {
        return;
    }
    if app.command_search.entries.is_empty() {
        app.command_search.entries = gather(app, ctx);
    }
    let mut run: Option<Found> = None;
    let mut star_of: Option<String> = None;
    let favorites = app.settings.search_favorites.clone();
    let recent = app.settings.search_recent.clone();
    let size = box_size(app.settings.search_box_size, ctx.content_rect().size());
    let mut resized: Option<egui::Vec2> = None;
    let mut resize_done = false;
    // Opened from a field: the text goes in it and the list hangs under
    // it, their right ends in line.
    let field = app
        .command_search
        .at
        .and_then(|id| ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id))));
    let frame = egui::Frame::popup(&ctx.global_style());
    let area = egui::Modal::default_area(egui::Id::new("command_search"));
    let modal = egui::Modal::new(egui::Id::new("command_search"));
    let modal = match field {
        Some(f) => {
            let outer = size.x + frame.total_margin().sum().x;
            let left = (f.right() - outer).max(ctx.content_rect().left() + 2.0);
            modal
                .frame(frame)
                .area(
                    // Not the usual area of a dialog, which is anchored.
                    egui::Area::new(egui::Id::new("command_search_list"))
                        .kind(egui::UiKind::Modal)
                        .sense(egui::Sense::hover())
                        .order(egui::Order::Foreground)
                        .interactable(true)
                        .fixed_pos(egui::pos2(left, f.bottom() + 6.0)),
                )
                .backdrop_color(egui::Color32::TRANSPARENT)
        }
        None => modal
            .area(area.anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 72.0)))
            .backdrop_color(egui::Color32::from_black_alpha(40)),
    };
    let modal = modal
        .show(ctx, |ui| {
            let st = &mut app.command_search;
            ui.set_width(size.x);
            // Taken before the text box sees them: Enter would end its
            // editing, the arrows move its caret.
            let (down, up, enter) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                )
            });
            let edit = egui::TextEdit::singleline(&mut st.query);
            let edit = match field {
                Some(f) => {
                    // Over the field itself, which is outside the list's
                    // frame.
                    let clip = ui.clip_rect();
                    ui.set_clip_rect(ctx.viewport_rect());
                    super::title_strip::paint_field(ui, f, true);
                    let r = super::title_strip::text_rect(f);
                    let mut inner = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(r)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    let edit = inner.add_sized(
                        r.size(),
                        edit.font(egui::FontId::proportional(12.0))
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .vertical_align(egui::Align::Center),
                    );
                    ui.set_clip_rect(clip);
                    if st.query.is_empty() {
                        ui.label(
                            egui::RichText::new(tr("search.hint"))
                                .color(Tokens::text_dim())
                                .size(11.0),
                        );
                    }
                    edit
                }
                None => ui.add(
                    edit.hint_text(tr("search.hint"))
                        .desired_width(f32::INFINITY),
                ),
            };
            if std::mem::take(&mut st.focus) {
                edit.request_focus();
            }
            let edit = edit.rich_tip(tr("command_search.keys"));
            if edit.changed() {
                st.selected = 0;
            }
            // Listed again only when what it is made of changes: the
            // rows can be tens of thousands.
            let same = matches!(&st.listed, Some((q, f, r, _))
                if *q == st.query && *f == favorites && *r == recent);
            if !same {
                let list = rows(&st.entries, &st.query, &favorites, &recent);
                st.listed = Some((st.query.clone(), favorites.clone(), recent.clone(), list));
            }
            let list = st.listed.as_ref().map(|l| l.3.as_slice()).unwrap_or_default();
            // The rows that can be chosen, as places in the list.
            let items: Vec<usize> = list
                .iter()
                .enumerate()
                .filter(|(_, r)| matches!(r, Row::Item(_)))
                .map(|(n, _)| n)
                .collect();
            let last = items.len().saturating_sub(1);
            if down {
                st.selected = (st.selected + 1).min(last);
            }
            if up {
                st.selected = st.selected.saturating_sub(1);
            }
            st.selected = st.selected.min(last);
            let chosen_line = items.get(st.selected).copied();
            if enter {
                run = chosen_line
                    .and_then(|n| match list.get(n) {
                        Some(Row::Item(i)) => st.entries.get(*i).cloned(),
                        _ => None,
                    });
            }
            ui.add_space(4.0);
            if items.is_empty() {
                ui.label(
                    egui::RichText::new(tr("command_search.none"))
                        .color(Tokens::text_dim())
                        .size(11.0),
                );
            }
            let row_h = ui.spacing().interact_size.y + 14.0;
            // The list takes its own height: the box's area offers last
            // frame's size as its room, so a list that shrank to the one
            // or two rows of a narrow search stayed that small after.
            ui.set_min_height(size.y);
            egui::ScrollArea::vertical()
                .max_height(size.y)
                .auto_shrink([false, false])
                .show_rows(ui, row_h, list.len(), |ui, lines| {
                    for n in lines {
                        let (rect, resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), row_h),
                            egui::Sense::click(),
                        );
                        let i = match list.get(n) {
                            Some(Row::Item(i)) => *i,
                            Some(Row::Title(t)) => {
                                // A group's title: small capitals over a
                                // line, not chosen.
                                ui.painter().text(
                                    egui::pos2(rect.left() + 4.0, rect.bottom() - 5.0),
                                    egui::Align2::LEFT_BOTTOM,
                                    t.to_uppercase(),
                                    egui::FontId::proportional(10.5),
                                    Tokens::ACCENT,
                                );
                                ui.painter().hline(
                                    rect.x_range(),
                                    rect.bottom() - 1.0,
                                    egui::Stroke::new(1.0, Tokens::text_dim().gamma_multiply(0.4)),
                                );
                                continue;
                            }
                            None => continue,
                        };
                        let Some(f) = st.entries.get(i) else {
                            continue;
                        };
                        let chosen = chosen_line == Some(n);
                        if chosen || resp.hovered() {
                            ui.painter().rect_filled(rect, 3.0, Tokens::tool_hover());
                        }
                        if chosen && (up || down) {
                            resp.scroll_to_me(None);
                        }
                        let text = ui.visuals().text_color();
                        let mut left = rect.left() + 6.0;
                        if let Some(c) = f.swatch {
                            let side = row_h - 10.0;
                            let r = egui::Rect::from_min_size(
                                egui::pos2(left, rect.top() + 5.0),
                                egui::Vec2::splat(side),
                            );
                            let line = egui::Stroke::new(1.0, Tokens::text_dim());
                            ui.painter().rect(r, 2.0, c, line, egui::StrokeKind::Inside);
                            left = r.right() + 8.0;
                        }
                        // Long names and paths stop before the star.
                        let painter = ui.painter().with_clip_rect(
                            rect.with_max_x(rect.right() - 28.0).intersect(ui.clip_rect()),
                        );
                        painter.text(
                            egui::pos2(left, rect.top() + 3.0),
                            egui::Align2::LEFT_TOP,
                            &f.name,
                            egui::FontId::proportional(13.0),
                            text,
                        );
                        painter.text(
                            egui::pos2(left, rect.bottom() - 3.0),
                            egui::Align2::LEFT_BOTTOM,
                            &f.place,
                            egui::FontId::proportional(10.5),
                            Tokens::text_dim(),
                        );
                        // The star at the right end: a click stars the
                        // row or takes its star away.
                        if !f.keeps() {
                            if resp.clicked() {
                                run = Some(f.clone());
                            }
                            continue;
                        }
                        let id = f.id();
                        let starred = favorites.contains(&id);
                        let star_rect = egui::Rect::from_center_size(
                            egui::pos2(rect.right() - 14.0, rect.center().y),
                            egui::vec2(20.0, 20.0),
                        );
                        let star_resp = ui
                            .interact(star_rect, ui.id().with(("star", n)), egui::Sense::click())
                            .rich_tip(tr(if starred {
                                "command_search.unstar"
                            } else {
                                "command_search.star"
                            }));
                        if starred || star_resp.hovered() || chosen || resp.hovered() {
                            let c = if starred {
                                Tokens::ACCENT
                            } else {
                                Tokens::text_dim()
                            };
                            star(ui.painter(), star_rect.center(), 7.0, starred, c);
                        }
                        if !f.shortcut.is_empty() {
                            ui.painter().text(
                                egui::pos2(star_rect.left() - 4.0, rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                &f.shortcut,
                                egui::FontId::proportional(11.0),
                                Tokens::text_dim(),
                            );
                        }
                        if star_resp.clicked() {
                            star_of = Some(id);
                        } else if resp.clicked() {
                            run = Some(f.clone());
                        }
                    }
                });
            // The corner under the list: dragged, it makes the box
            // bigger or smaller and the size is kept; a double-click
            // gives back the usual size.
            let (strip, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 10.0), egui::Sense::hover());
            let grip_rect = egui::Rect::from_min_size(
                egui::pos2(strip.right() - 12.0, strip.top()),
                egui::vec2(12.0, 10.0),
            );
            let grip = ui
                .interact(grip_rect, ui.id().with("resize_box"), egui::Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::ResizeNwSe);
            let c = if grip.hovered() || grip.dragged() {
                ui.visuals().text_color()
            } else {
                Tokens::text_dim()
            };
            let corner = grip_rect.right_bottom();
            for k in [3.0, 6.5, 10.0] {
                ui.painter().line_segment(
                    [corner - egui::vec2(k, 0.0), corner - egui::vec2(0.0, k)],
                    egui::Stroke::new(1.0, c),
                );
            }
            if grip.dragged() {
                let d = grip.drag_delta();
                // The box stays centred, so it grows on both sides.
                resized = Some(size + egui::vec2(d.x * 2.0, d.y));
            }
            if grip.drag_stopped() {
                resize_done = true;
            }
            if grip.double_clicked() {
                resized = Some(egui::vec2(f32::NAN, f32::NAN));
                resize_done = true;
            }
        });
    if let Some(s) = resized {
        app.settings.search_box_size = if s.x.is_nan() {
            None
        } else {
            let s = box_size(Some([s.x, s.y]), ctx.content_rect().size());
            Some([s.x, s.y])
        };
        ctx.request_repaint();
    }
    if resize_done {
        app.settings.save();
    }
    if let Some(id) = star_of {
        toggle_favorite(&mut app.settings.search_favorites, id);
    }
    // A click in the field is one in the box, though outside its list.
    let in_field = field.is_some_and(|f| {
        ctx.input(|i| i.pointer.interact_pos().is_some_and(|p| f.contains(p)))
            && !ctx.input(|i| i.key_pressed(Key::Escape))
    });
    if modal.should_close() && !in_field {
        app.command_search.close();
    }
    if let Some(f) = run {
        app.command_search.close();
        if f.keeps() {
            remember(&mut app.settings.search_recent, f.id());
        }
        match f.target {
            Target::Command => app.pending_command = Some(f.key),
            Target::Setting { page, tab } => {
                crate::ui::options::open_at_setting(app, page, tab, &f.key);
            }
            Target::Tool(tool) => app.set_tool(tool),
            Target::Panel(tab) => app.open_docker(tab),
            Target::Control => run_control(ctx, &f.key),
            Target::Content(c) => super::search_content::run(app, &f.key, c),
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_keeps_its_size_and_fits_the_window() {
        let big = egui::vec2(1920.0, 1080.0);
        // Never saved: the usual size, whatever was searched before.
        assert_eq!(box_size(None, big), egui::vec2(WIDTH, LIST_H));
        // The size the user left with the corner is kept.
        assert_eq!(box_size(Some([600.0, 500.0]), big), egui::vec2(600.0, 500.0));
        // Too small is taken back to the smallest box.
        assert_eq!(box_size(Some([10.0, 5.0]), big), egui::vec2(MIN_W, MIN_LIST_H));
        // A small window gets the list as tall as it has room for.
        let small = egui::vec2(800.0, 450.0);
        assert_eq!(box_size(None, small).y, 450.0 - 72.0 - 90.0);
    }

    fn entry(key: &str, name: &str, place: &str, shortcut: &str) -> Found {
        Found::new(key, name.into(), place.into(), shortcut.into())
    }

    fn keys(entries: &[Found], q: &str) -> Vec<String> {
        ranked(entries, q)
            .into_iter()
            .map(|i| entries[i].key.clone())
            .collect()
    }

    /// Names that begin with the text come first, then names holding
    /// it, then names holding each word, then name, menus and shortcut
    /// together, then the letters in order; case does not count.
    #[test]
    fn matches_rank_from_the_start_of_the_name_to_letters_in_order() {
        let entries = vec![
            entry("a", "Align Top", "Object > Align and Distribute", ""),
            entry("b", "Convert to Curves", "Object", "Ctrl+Q"),
            entry("c", "Curves Fit", "Object", ""),
            entry("d", "Export", "File", "Ctrl+E"),
            entry("e", "Top Curves", "View", ""),
        ];
        assert_eq!(keys(&entries, ""), ["a", "b", "c", "d", "e"]);
        assert_eq!(keys(&entries, "  CURVES "), ["c", "b", "e"]);
        assert_eq!(keys(&entries, "curves top"), ["e"]);
        assert_eq!(keys(&entries, "object top"), ["a"]);
        assert_eq!(keys(&entries, "ctrl+e"), ["d"]);
        assert_eq!(keys(&entries, "cnvcrv"), ["b"]);
        assert!(keys(&entries, "zzz").is_empty());
        // Letters out of order do not match.
        assert!(keys(&entries, "tropxe").is_empty());
    }

    /// A typing slip is forgiven (one edit from four letters, two from
    /// seven), the English name is found in another language, and short
    /// words must be typed right (#4574).
    #[test]
    fn slips_and_english_names_are_found() {
        let entries = vec![
            entry("a", "Ellipse", "Toolbox", "F7"),
            Found::new("b", "Transparência".into(), "Objeto".into(), String::new())
                .with_english("Transparency"),
            entry("c", "Export", "File", "Ctrl+E"),
            entry("d", "Top", "View", ""),
        ];
        assert_eq!(keys(&entries, "elipse"), ["a"]);
        assert_eq!(keys(&entries, "exprot"), ["c"]);
        assert_eq!(keys(&entries, "trasparency"), ["b"]);
        assert_eq!(keys(&entries, "transparency"), ["b"], "the English name");
        assert_eq!(keys(&entries, "transpa"), ["b"]);
        assert!(keys(&entries, "tpo").is_empty(), "three letters: no slip");
        assert!(keys(&entries, "zzzz").is_empty());
        assert_eq!(edits(&['a', 'b'], &['b', 'a']), 1, "a swap is one edit");
    }

    /// The empty box lists the starred rows, then the rows chosen last,
    /// then every row by kind; typed, the matches are grouped by kind,
    /// the kind with the best match first (#4574).
    #[test]
    fn rows_are_grouped_starred_and_recent_first() {
        crate::i18n::set_language("en");
        let mut tool = entry("tool.ellipse", "Ellipse", "Toolbox", "F7");
        tool.target = Target::Tool(crate::tools::Tool::Ellipse);
        tool.category = Category::Tool;
        let mut panel = entry("docker.contour", "Contour", "Window > Panels", "");
        panel.category = Category::Panel;
        let entries = vec![
            entry("menu.edit.duplicate", "Duplicate", "Edit", "Ctrl+D"),
            entry("menu.arrange.ellipse_fit", "Fit to Ellipse", "Object", ""),
            panel,
            tool,
        ];
        let titles = |rows: &[Row]| -> Vec<String> {
            rows.iter()
                .filter_map(|r| match r {
                    Row::Title(t) => Some(t.clone()),
                    Row::Item(_) => None,
                })
                .collect()
        };
        let items = |rows: &[Row]| -> Vec<usize> {
            rows.iter()
                .filter_map(|r| match r {
                    Row::Item(i) => Some(*i),
                    Row::Title(_) => None,
                })
                .collect()
        };
        let empty = rows(&entries, "", &[], &[]);
        assert_eq!(titles(&empty), ["Commands", "Panels", "Tools"]);
        assert_eq!(items(&empty), [0, 1, 2, 3]);
        let fav = vec![entries[3].id()];
        let mut recent = Vec::new();
        remember(&mut recent, entries[0].id());
        remember(&mut recent, entries[3].id());
        assert_eq!(recent[0], "tool:tool.ellipse", "newest first");
        let with = rows(&entries, "", &fav, &recent);
        assert_eq!(titles(&with)[..2], ["Starred".to_string(), "Recent".to_string()]);
        assert_eq!(items(&with)[..2], [3, 0], "a starred row is not repeated in Recent");
        // The tool's name begins with "ell": Tools come first.
        let typed = rows(&entries, "ell", &[], &[]);
        assert_eq!(titles(&typed), ["Tools", "Commands"]);
        assert_eq!(items(&typed), [3, 1]);
        let mut favs = Vec::new();
        toggle_favorite(&mut favs, "x".into());
        assert_eq!(favs, ["x"]);
        toggle_favorite(&mut favs, "x".into());
        assert!(favs.is_empty());
        for n in 0..20 {
            remember(&mut recent, format!("r{n}"));
        }
        assert_eq!(recent.len(), RECENT_MAX);
    }

    /// The box lists the menu bar's commands in the interface language,
    /// not itself; a command chosen runs through the menus on the next
    /// frame, and Esc closes the box.
    #[test]
    fn the_box_lists_menu_commands_and_runs_the_one_chosen() {
        crate::i18n::set_language("en");
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        let frame = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 1000.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| crate::ui::root(app, ui));
            out.textures_delta.clear();
        };
        let key_event = |k: Key, pressed: bool, modifiers: Modifiers| egui::Event::Key {
            key: k,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        // A press and its release: a key pressed again without a release
        // between is a held key's repeat.
        let key = |k: Key, modifiers: Modifiers| {
            vec![
                key_event(k, true, modifiers),
                key_event(k, false, modifiers),
            ]
        };
        frame(&mut app, Vec::new());
        // Ctrl+Shift+P opens it, with the commands of every menu.
        frame(&mut app, key(Key::P, Modifiers::COMMAND | Modifiers::SHIFT));
        frame(&mut app, Vec::new());
        assert!(app.command_search.open, "Ctrl+Shift+P opens the box");
        let st = &app.command_search;
        assert!(st.entries.len() > 100, "{}", st.entries.len());
        assert!(st.entries.iter().all(|f| f.key != MENU_KEY));
        let dup = st
            .entries
            .iter()
            .find(|f| f.key == "menu.edit.duplicate")
            .expect("Edit > Duplicate");
        assert_eq!(dup.name, "Duplicate");
        assert_eq!(dup.place, "Edit");
        assert_eq!(dup.shortcut, "Ctrl+D");
        assert_eq!(
            ranked(&st.entries, "duplicate")
                .first()
                .map(|&i| st.entries[i].key.as_str()),
            Some("menu.edit.duplicate")
        );
        // The tools are listed too, and the panels of Window > Panels are
        // grouped as panels (#4574).
        assert!(st.entries.iter().any(|f| f.target
            == Target::Tool(crate::tools::Tool::Ellipse)
            && f.category == Category::Tool));
        assert!(st
            .entries
            .iter()
            .any(|f| f.category == Category::Panel && f.key == "docker.objects"));
        // Typed into the box, then Enter: Select All runs.
        let a = app
            .new_shape(tracedraw_core::ShapeKind::Rect {
                rect: tracedraw_core::Rect::new(0.0, 0.0, 10.0, 10.0),
                radius: 0.0,
                corners: None,
            })
            .expect("shape");
        app.select(Vec::new());
        frame(
            &mut app,
            vec![egui::Event::Text("select all objects".into())],
        );
        assert_eq!(app.command_search.query, "select all objects");
        frame(&mut app, key(Key::Enter, Modifiers::NONE));
        assert!(!app.command_search.open, "Enter closes the box");
        frame(&mut app, Vec::new());
        assert_eq!(app.selection, vec![a], "and runs the command");
        assert_eq!(
            app.settings.search_recent.first().map(String::as_str),
            Some("menu.edit.select_all_objects"),
            "kept as chosen last"
        );
        // A tool chosen is picked.
        frame(&mut app, key(Key::P, Modifiers::COMMAND | Modifiers::SHIFT));
        frame(&mut app, Vec::new());
        frame(&mut app, vec![egui::Event::Text("elipse".into())]);
        frame(&mut app, key(Key::Enter, Modifiers::NONE));
        assert_eq!(app.tool, crate::tools::Tool::Ellipse, "a slip, and the tool picked");
        // Esc closes it without running anything.
        frame(&mut app, key(Key::P, Modifiers::COMMAND | Modifiers::SHIFT));
        frame(&mut app, Vec::new());
        assert!(app.command_search.open);
        frame(&mut app, key(Key::Escape, Modifiers::NONE));
        assert!(!app.command_search.open, "Esc closes the box");
    }
}
