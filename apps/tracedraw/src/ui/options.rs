//! Tools > Options (the application options and the Customization, Tools,
//! Global and Workspaces dialogs) and Layout > Document Options: a white
//! page list on the left, the page on
//! the right, the help button at the bottom left, OK and Cancel at the
//! bottom right. Cancel puts back what the dialog changed.

use crate::app::{App, Units};
use crate::i18n::{tr, trf};
use crate::settings::{AutoCenter, NodeShape, NodeSize, Startup};
use crate::theme::Tokens;
use crate::ui::btn_icons::IconUi as _;
use crate::ui::tips::RichTip as _;
use crate::ui::chrome;
use crate::ui::options_pages::{
    heading, note, off_button, off_check, off_combo, off_radio, sep, slider, tabbed,
};
use egui::{Context, Ui};
use tracedraw_core::{Color, Command, Fill};

/// Which category of Tools > Options a page belongs to: the six buttons
/// at the top right of the dialog, in their order there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsSet {
    Document,
    App,
    Customization,
    Tools,
    Global,
    Workspaces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OptionsPage {
    // CD Draw.
    #[default]
    General,
    TabletMode,
    Display,
    Edit,
    NodesAndHandles,
    ClipFrame,
    BitmapTracing,
    Snapping,
    Save,
    Text,
    PenSettings,
    Warnings,
    Macros,
    Plugins,
    // Customization.
    Appearance,
    CommandBars,
    Commands,
    ColorPalette,
    // Tools.
    Pick,
    Eraser,
    ZoomPan,
    Curves,
    SmartDrawing,
    Rectangle,
    Ellipse,
    GraphPaper,
    Spiral,
    Table,
    Dimension,
    AngularDimension,
    Connector,
    MeshFill,
    // Global.
    GlobalGeneral,
    Printing,
    FileLocations,
    FileFormats,
    GlobalColor,
    // Workspaces.
    Workspace,
    // Document (also Layout > Document Options).
    DocumentGeneral,
    PageSize,
    Layout,
    Background,
    Guidelines,
    Grid,
    Rulers,
    DocumentSave,
}

impl OptionsSet {
    /// The six categories in the order of their buttons.
    pub const ALL: [OptionsSet; 6] = [
        OptionsSet::Document,
        OptionsSet::App,
        OptionsSet::Customization,
        OptionsSet::Tools,
        OptionsSet::Global,
        OptionsSet::Workspaces,
    ];

    pub fn pages(self) -> &'static [OptionsPage] {
        use OptionsPage::*;
        match self {
            OptionsSet::App => &[
                General,
                TabletMode,
                Display,
                Edit,
                NodesAndHandles,
                ClipFrame,
                BitmapTracing,
                Snapping,
                Save,
                Text,
                PenSettings,
                Warnings,
                Macros,
                Plugins,
            ],
            OptionsSet::Customization => &[Appearance, CommandBars, Commands, ColorPalette],
            OptionsSet::Tools => &[
                Pick,
                Eraser,
                ZoomPan,
                Curves,
                SmartDrawing,
                Rectangle,
                Ellipse,
                GraphPaper,
                Spiral,
                Table,
                Dimension,
                AngularDimension,
                Connector,
                MeshFill,
            ],
            OptionsSet::Global => &[
                GlobalGeneral,
                Printing,
                FileLocations,
                FileFormats,
                GlobalColor,
            ],
            OptionsSet::Workspaces => &[Workspace],
            OptionsSet::Document => &[
                DocumentGeneral,
                PageSize,
                Layout,
                Background,
                Guidelines,
                Grid,
                Rulers,
                DocumentSave,
            ],
        }
    }

    /// The category's name, at the top left of the dialog and as its
    /// button's tip.
    pub fn title(self) -> String {
        match self {
            OptionsSet::App => "CD Draw".into(),
            OptionsSet::Customization => tr("opt.set.customization"),
            OptionsSet::Tools => tr("opt.set.tools"),
            OptionsSet::Global => tr("opt.set.global"),
            OptionsSet::Workspaces => tr("opt.set.workspaces"),
            OptionsSet::Document => tr("opt.set.document"),
        }
    }
}


/// The start of the command key of each page of the Options dialog: a
/// shortcut, a bar button or the command search opens the dialog right
/// on that page (owner, 2026-12-20).
pub const PAGE_COMMAND: &str = "menu.options_page.";

impl OptionsSet {
    /// The Tools > Options row of the category (its i18n key).
    pub fn menu_key(self) -> &'static str {
        match self {
            OptionsSet::App => "menu.tools.options_app",
            OptionsSet::Customization => "menu.tools.options_customization",
            OptionsSet::Tools => "menu.tools.options_tools",
            OptionsSet::Global => "menu.tools.options_global",
            OptionsSet::Workspaces => "menu.tools.options_workspaces",
            OptionsSet::Document => "menu.layout.document_options",
        }
    }
}

/// Every page of the dialog, category by category.
pub fn all_pages() -> impl Iterator<Item = OptionsPage> {
    OptionsSet::ALL
        .into_iter()
        .flat_map(|s| s.pages().iter().copied().filter(move |p| p.set() == s))
}

/// The page a command key of [`PAGE_COMMAND`] opens.
pub fn page_of_command(key: &str) -> Option<OptionsPage> {
    key.strip_prefix(PAGE_COMMAND)?;
    all_pages().find(|p| p.command_key() == key)
}

/// The name of a page's command: the page's name in the list.
pub fn page_command_name(key: &str) -> Option<String> {
    page_of_command(key).map(|p| tr(p.key()).trim_end_matches("...").to_string())
}

/// The commands of the pages, as the menu walk lists its commands: under
/// Tools > Options and the page's category.
pub fn page_commands() -> Vec<crate::ui::menus::invoke::Entry> {
    all_pages()
        .map(|p| crate::ui::menus::invoke::Entry {
            key: p.command_key(),
            shortcut: String::new(),
            path: vec![
                "menu.tools".to_string(),
                "menu.tools.options".to_string(),
                p.set().menu_key().to_string(),
            ],
        })
        .collect()
}

/// Open the dialog on the page of `key`; false when the key names no
/// page or the page needs a drawing and none is open.
pub fn run_page_command(app: &mut App, key: &str) -> bool {
    let Some(page) = page_of_command(key) else {
        return false;
    };
    if page.set() == OptionsSet::Document && !app.has_document() {
        return false;
    }
    app.open_options_page(page);
    true
}

impl OptionsPage {
    /// The page's command key: [`PAGE_COMMAND`] and the page's name in
    /// snake case (`menu.options_page.commands`).
    pub fn command_key(self) -> String {
        let mut out = String::from(PAGE_COMMAND);
        for (i, c) in format!("{self:?}").chars().enumerate() {
            if c.is_ascii_uppercase() {
                if i > 0 {
                    out.push('_');
                }
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c);
            }
        }
        out
    }

    pub fn set(self) -> OptionsSet {
        OptionsSet::ALL
            .into_iter()
            .find(|s| s.pages().contains(&self))
            .unwrap_or(OptionsSet::App)
    }

    /// The page's name in the list (its i18n key).
    pub fn key(self) -> &'static str {
        use OptionsPage::*;
        match self {
            General | GlobalGeneral | DocumentGeneral => "options.general",
            TabletMode => "opt.page.tablet_mode",
            Display => "options.display",
            Edit => "options.edit",
            NodesAndHandles => "opt.page.nodes",
            ClipFrame => "options.clip_frame",
            BitmapTracing => "opt.page.tracing",
            Snapping => "opt.page.snapping",
            Save | DocumentSave => "options.save",
            Text => "options.text",
            PenSettings => "opt.page.pen",
            Warnings => "options.warnings",
            Macros => "opt.page.macros",
            Plugins => "opt.page.plugins",
            Appearance => "options.appearance",
            CommandBars => "opt.page.command_bars",
            Commands => "options.commands",
            ColorPalette => "options.color_palette",
            Pick => "tool.pick",
            Eraser => "tool.eraser",
            ZoomPan => "opt.page.zoom_pan",
            Curves => "opt.page.curves",
            SmartDrawing => "opt.page.smart_drawing",
            Rectangle => "tool.rectangle",
            Ellipse => "tool.ellipse",
            GraphPaper => "tool.graph_paper",
            Spiral => "tool.spiral",
            Table => "tool.table",
            Dimension => "opt.page.dimension",
            AngularDimension => "tool.angular_dimension",
            Connector => "opt.page.connector",
            MeshFill => "tool.mesh_fill",
            Printing => "opt.page.printing",
            FileLocations => "opt.page.file_locations",
            FileFormats => "opt.page.file_formats",
            GlobalColor => "opt.page.color",
            Workspace => "options.workspace",
            PageSize => "options.page_size",
            Layout => "options.layout",
            Background => "options.background",
            Guidelines => "options.guidelines",
            Grid => "options.grid",
            Rulers => "options.rulers",
        }
    }

    /// The tool whose picture the Tools list shows before the page's name.
    pub fn tool(self) -> Option<crate::tools::Tool> {
        use crate::tools::Tool as T;
        use OptionsPage::*;
        Some(match self {
            Pick => T::Pick,
            Eraser => T::Eraser,
            ZoomPan => T::Zoom,
            Curves => T::Freehand,
            SmartDrawing => T::ShapeRecognition,
            Rectangle => T::Rectangle,
            Ellipse => T::Ellipse,
            GraphPaper => T::GraphPaper,
            Spiral => T::Spiral,
            Table => T::Table,
            Dimension => T::ParallelDimension,
            AngularDimension => T::AngularDimension,
            Connector => T::Connector,
            MeshFill => T::MeshFill,
            _ => return None,
        })
    }
}

/// What the options dialogs may change, kept when one opens so that
/// Cancel can put it back. Document changes are commands, undone back to
/// the depth the history had.
pub struct OptionsSnapshot {
    settings: crate::settings::Settings,
    language: String,
    units: Units,
    nudge_mm: f64,
    duplicate_offset: tracedraw_core::geometry::Vec2,
    show_rulers: bool,
    show_grid: bool,
    show_guides: bool,
    show_baseline_grid: bool,
    show_pixel_grid: bool,
    show_page_border: bool,
    show_status_bar: bool,
    show_standard_toolbar: bool,
    show_property_bar: bool,
    show_toolbox: bool,
    show_text_toolbar: bool,
    show_zoom_toolbar: bool,
    show_transform_toolbar: bool,
    show_dockers: bool,
    docker_tab: crate::app::DockerTab,
    toolbox_last: Vec<crate::tools::Tool>,
    proof_colors: bool,
    snap: crate::snap::SnapSettings,
    polygon_points: u32,
    star_sharpness: f64,
    rect_corners: tracedraw_core::Corners,
    corners_together: bool,
    ellipse_arc: Option<tracedraw_core::EllipseArc>,
    spiral_revolutions: u32,
    spiral_logarithmic: bool,
    graph_rows: u32,
    graph_cols: u32,
    table_rows: u32,
    table_cols: u32,
    eraser_width: f64,
    eraser_square: bool,
    mesh_rows: u32,
    mesh_cols: u32,
    dimension_style: crate::dimensions::DimensionStyle,
    text_font: String,
    text_size_pt: f64,
    text_hyphenation: bool,
    show_non_printing: bool,
    workspace: crate::app::Workspace,
    undo_depth: usize,
}

impl OptionsSnapshot {
    pub fn take(app: &App) -> Self {
        OptionsSnapshot {
            settings: app.settings.clone(),
            language: crate::i18n::language(),
            units: app.units,
            nudge_mm: app.nudge_mm,
            duplicate_offset: app.duplicate_offset,
            show_rulers: app.show_rulers,
            show_grid: app.show_grid,
            show_guides: app.show_guides,
            show_baseline_grid: app.show_baseline_grid,
            show_pixel_grid: app.show_pixel_grid,
            show_page_border: app.show_page_border,
            show_status_bar: app.show_status_bar,
            show_standard_toolbar: app.show_standard_toolbar,
            show_property_bar: app.show_property_bar,
            show_toolbox: app.show_toolbox,
            show_text_toolbar: app.show_text_toolbar,
            show_zoom_toolbar: app.show_zoom_toolbar,
            show_transform_toolbar: app.show_transform_toolbar,
            show_dockers: app.show_dockers,
            docker_tab: app.docker_tab,
            toolbox_last: app.toolbox_last.clone(),
            proof_colors: app.proof_colors,
            snap: app.snap,
            polygon_points: app.polygon_points,
            star_sharpness: app.star_sharpness,
            rect_corners: app.rect_corners,
            corners_together: app.corners_together,
            ellipse_arc: app.ellipse_arc,
            spiral_revolutions: app.spiral_revolutions,
            spiral_logarithmic: app.spiral_logarithmic,
            graph_rows: app.graph_rows,
            graph_cols: app.graph_cols,
            table_rows: app.table_rows,
            table_cols: app.table_cols,
            eraser_width: app.eraser_width,
            eraser_square: app.eraser_square,
            mesh_rows: app.mesh_rows,
            mesh_cols: app.mesh_cols,
            dimension_style: app.dimension_style.clone(),
            text_font: app.text_font.clone(),
            text_size_pt: app.text_size_pt,
            text_hyphenation: app.text_hyphenation,
            show_non_printing: app.show_non_printing,
            workspace: app.workspace,
            undo_depth: undo_depth(app),
        }
    }

    /// Put everything back (Cancel).
    pub fn restore(self, app: &mut App) {
        if app.has_document() {
            while undo_depth(app) > self.undo_depth {
                if app.engine.undo().is_err() {
                    break;
                }
            }
        }
        crate::i18n::set_language(&self.language);
        crate::i18n::set_terms(&self.settings.interface_terms);
        app.settings = self.settings;
        // The workspace first: choosing one sets the bars, which the
        // snapshot then puts back as they were.
        if app.workspace != self.workspace {
            app.set_workspace(self.workspace);
        }
        app.units = self.units;
        app.nudge_mm = self.nudge_mm;
        app.duplicate_offset = self.duplicate_offset;
        app.show_rulers = self.show_rulers;
        app.show_grid = self.show_grid;
        app.show_guides = self.show_guides;
        app.show_baseline_grid = self.show_baseline_grid;
        app.show_pixel_grid = self.show_pixel_grid;
        app.show_page_border = self.show_page_border;
        app.show_status_bar = self.show_status_bar;
        app.show_standard_toolbar = self.show_standard_toolbar;
        app.show_property_bar = self.show_property_bar;
        app.show_toolbox = self.show_toolbox;
        app.show_text_toolbar = self.show_text_toolbar;
        app.show_zoom_toolbar = self.show_zoom_toolbar;
        app.show_transform_toolbar = self.show_transform_toolbar;
        app.proof_colors = self.proof_colors;
        app.snap = self.snap;
        app.polygon_points = self.polygon_points;
        app.star_sharpness = self.star_sharpness;
        app.rect_corners = self.rect_corners;
        app.corners_together = self.corners_together;
        app.ellipse_arc = self.ellipse_arc;
        app.spiral_revolutions = self.spiral_revolutions;
        app.spiral_logarithmic = self.spiral_logarithmic;
        app.graph_rows = self.graph_rows;
        app.graph_cols = self.graph_cols;
        app.table_rows = self.table_rows;
        app.table_cols = self.table_cols;
        app.eraser_width = self.eraser_width;
        app.eraser_square = self.eraser_square;
        app.mesh_rows = self.mesh_rows;
        app.mesh_cols = self.mesh_cols;
        app.dimension_style = self.dimension_style;
        app.text_font = self.text_font;
        app.text_size_pt = self.text_size_pt;
        app.text_hyphenation = self.text_hyphenation;
        app.show_non_printing = self.show_non_printing;
        app.show_dockers = self.show_dockers;
        app.docker_tab = self.docker_tab;
        app.toolbox_last = self.toolbox_last;
        app.apply_runtime_settings();
    }
}

fn undo_depth(app: &App) -> usize {
    app.engine.history_labels().0.len()
}

/// The dialog's size at 100 % interface size (borders and title bar in).
pub const SIZE: egui::Vec2 = egui::vec2(802.0, 676.0);
/// The page list's width.
const PAGE_LIST_W: f32 = 180.0;
/// Rows of the page list.
const LIST_ROW: f32 = 25.0;

/// Draw Tools > Options: the title "Options", the category's name at the
/// top left and its six buttons at the top right, the page list on the
/// left (with Save as Default under it for the document, Import for the
/// workspaces), the page on the right, the help button at the bottom left,
/// OK and Cancel at the bottom right. Cancel puts back what it changed.
pub fn options_dialog(app: &mut App, ctx: &Context, close: &mut bool) {
    if app.options_snapshot.is_none() {
        app.options_snapshot = Some(Box::new(OptionsSnapshot::take(app)));
    }
    let set = app.options_page.set();
    let mut ok = false;
    let mut cancel = false;
    let x_closed = chrome::dialog(ctx, "options_dialog", &tr("opt.title"), SIZE, |ui| {
        let body = ui.max_rect();
        let left = body.left() + 1.0 + 10.0;
        let right = body.left() + SIZE.x - 10.0;
        let top = body.top();
        header(
            app,
            ui,
            set,
            egui::Rect::from_x_y_ranges(left..=right, top..=top + 36.0),
        );
        let bottom = body.top() + SIZE.y - chrome::TITLE_BAR - 44.0;
        let list = egui::Rect::from_x_y_ranges(left..=left + PAGE_LIST_W, top + 38.0..=bottom);
        let page = egui::Rect::from_x_y_ranges(list.right() + 7.0..=right, list.y_range());
        list_column(app, ui, list, set);
        ui.scope_builder(egui::UiBuilder::new().max_rect(page), |ui| {
            frame_box(ui, page);
            let inner = page.shrink2(egui::vec2(12.0, 10.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                // Both ways, so a page wider than the dialog scrolls
                // instead of widening it.
                egui::ScrollArea::both()
                    .id_salt(("options_page", app.options_page.key(), set.title()))
                    .auto_shrink([false, false])
                    .max_height(inner.height())
                    .show(ui, |ui| {
                        ui.set_max_width(inner.width() - 14.0);
                        ui.spacing_mut().item_spacing.y = 6.0;
                        draw_page(app, ui);
                    });
            });
        });
        let row = egui::Rect::from_x_y_ranges(left..=right, bottom + 10.0..=bottom + 34.0);
        if ui
            .put(
                egui::Rect::from_min_size(row.min, egui::vec2(24.0, 24.0)),
                egui::Button::new("?"),
            )
            .on_hover_text(tr("dialog.help"))
            .clicked()
        {
            app.open_help(crate::help::options_topic(app.options_page));
        }
        let cancel_r = egui::Rect::from_min_size(
            egui::pos2(row.right() - 80.0, row.top()),
            egui::vec2(80.0, 24.0),
        );
        let ok_r = cancel_r.translate(egui::vec2(-86.0, 0.0));
        use crate::ui::tips::RichTip;
        if accent_button(ui, ok_r, &tr("dialog.ok"))
            .rich_tip(crate::ui::tips::pair("dialog.ok", "dialog.ok_desc"))
            .clicked()
        {
            ok = true;
        }
        if ui
            .put(cancel_r, egui::Button::new(tr("dialog.cancel")))
            .rich_tip(crate::ui::tips::pair("dialog.cancel", "dialog.cancel_desc"))
            .clicked()
        {
            cancel = true;
        }
    });
    if ok {
        app.options_snapshot = None;
        app.apply_runtime_settings();
        app.save_settings();
        *close = true;
    } else if cancel || x_closed {
        if let Some(s) = app.options_snapshot.take() {
            s.restore(app);
        }
        *close = true;
    }
}

/// A push button filled with the accent colour (the default button).
pub(crate) fn accent_button(ui: &mut Ui, rect: egui::Rect, text: &str) -> egui::Response {
    ui.put(
        rect,
        egui::Button::new(egui::RichText::new(text).color(egui::Color32::WHITE))
            .fill(Tokens::ACCENT),
    )
}

/// The frame of the page list and of the page.
fn frame_box(ui: &Ui, rect: egui::Rect) {
    ui.painter().rect(
        rect,
        0.0,
        Tokens::field(),
        egui::Stroke::new(1.0, Tokens::control_border()),
        egui::StrokeKind::Inside,
    );
}

/// The category's name at the left and its six buttons at the right.
fn header(app: &mut App, ui: &mut Ui, set: OptionsSet, rect: egui::Rect) {
    ui.painter().text(
        rect.left_center(),
        egui::Align2::LEFT_CENTER,
        set.title(),
        crate::theme::bold(13.0),
        Tokens::text(),
    );
    let side = 26.0;
    let gap = 6.0;
    // The search field between the name and the six buttons.
    let icons_left = rect.right() - 6.0 * (side + gap) + gap;
    let field = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 150.0, rect.center().y - 12.0),
        egui::pos2(icons_left - 16.0, rect.center().y + 12.0),
    );
    if field.width() > 120.0 {
        search_box(app, ui, field);
    }
    for (i, s) in OptionsSet::ALL.iter().enumerate() {
        let x = rect.right() - (6 - i) as f32 * (side + gap) + gap;
        let r = egui::Rect::from_center_size(
            egui::pos2(x + side / 2.0, rect.center().y),
            egui::vec2(side, side),
        );
        let resp = ui
            .interact(r, egui::Id::new(("options_set", i)), egui::Sense::click())
            .on_hover_text(s.title());
        let on = *s == set;
        if on {
            ui.painter().rect_filled(r, 3.0, Tokens::ACCENT);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, 3.0, Tokens::hovered_row());
        }
        let color = if on {
            egui::Color32::WHITE
        } else {
            Tokens::icon()
        };
        set_icon(ui.painter(), r.shrink(5.0), *s, color);
        if resp.clicked() && !on {
            app.options_page = s.pages()[0];
        }
    }
}

/// Options > search: a field with a magnifier; what is typed lists the
/// settings whose names hold it (any page, any category), each with the
/// place it is on, and a click opens that page.
fn search_box(app: &mut App, ui: &mut Ui, field: egui::Rect) {
    let id = egui::Id::new("options_search");
    let mut query: String = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    ui.painter().rect_filled(field, 2.0, Tokens::field());
    ui.painter().rect_stroke(
        field,
        2.0,
        egui::Stroke::new(1.0, Tokens::control_border()),
        egui::StrokeKind::Inside,
    );
    let c = egui::pos2(field.left() + 12.0, field.center().y - 1.0);
    let ink = egui::Stroke::new(1.4, Tokens::text_dim());
    ui.painter().circle_stroke(c, 4.5, ink);
    ui.painter()
        .line_segment([c + egui::vec2(3.3, 3.3), c + egui::vec2(7.0, 7.0)], ink);
    let edit = egui::Rect::from_min_max(
        egui::pos2(field.left() + 24.0, field.top() + 1.0),
        egui::pos2(field.right() - 4.0, field.bottom() - 1.0),
    );
    let resp = ui.put(
        edit,
        egui::TextEdit::singleline(&mut query)
            .id(id.with("edit"))
            .frame(egui::Frame::NONE)
            .hint_text(tr("options.search_settings"))
            .font(egui::FontId::proportional(12.0))
            .vertical_align(egui::Align::Center),
    );
    if resp.has_focus() && !query.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        query.clear();
    }
    let q = crate::i18n::fold_for_search(query.trim());
    let mut picked = None;
    if !q.is_empty() {
        let found = search_settings(app, ui.ctx(), &q);
        egui::Area::new(id.with("results"))
            .order(egui::Order::Foreground)
            .fixed_pos(field.left_bottom() + egui::vec2(0.0, 2.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(field.width() - 12.0);
                    if found.is_empty() {
                        ui.label(
                            egui::RichText::new(tr("options.search_none")).color(Tokens::text_dim()),
                        );
                    }
                    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        for (page, text) in &found {
                            let place = format!("{} > {}", page.set().title(), tr(page.key()));
                            let (r, row) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 34.0),
                                egui::Sense::click(),
                            );
                            if row.hovered() {
                                ui.painter().rect_filled(r, 0.0, Tokens::hovered_row());
                            }
                            ui.painter().with_clip_rect(r).text(
                                r.left_top() + egui::vec2(6.0, 3.0),
                                egui::Align2::LEFT_TOP,
                                text,
                                egui::FontId::proportional(12.0),
                                Tokens::text(),
                            );
                            ui.painter().with_clip_rect(r).text(
                                r.left_top() + egui::vec2(6.0, 18.0),
                                egui::Align2::LEFT_TOP,
                                place,
                                egui::FontId::proportional(11.0),
                                Tokens::text_dim(),
                            );
                            if row.clicked() {
                                picked = Some(*page);
                            }
                        }
                    });
                });
            });
    }
    if let Some(page) = picked {
        app.options_page = page;
        query.clear();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, query));
}

/// The settings whose names hold `q` (folded, see
/// [`crate::i18n::fold_for_search`]): each page's name, then the texts
/// each page shows, first matches first, at most 40.
fn search_settings(app: &mut App, ctx: &Context, q: &str) -> Vec<(OptionsPage, String)> {
    let index = settings_texts(app, ctx);
    let mut out: Vec<(OptionsPage, String)> = Vec::new();
    for (page, _) in index.iter() {
        let title = tr(page.key());
        if crate::i18n::fold_for_search(&title).contains(q) {
            out.push((*page, title));
        }
    }
    for (page, texts) in index.iter() {
        for t in texts {
            if crate::i18n::fold_for_search(t).contains(q)
                && !out.iter().any(|(p, s)| p == page && s == t)
            {
                out.push((*page, t.clone()));
            }
        }
    }
    out.truncate(40);
    out
}

type SettingsTexts = std::sync::Arc<Vec<(OptionsPage, Vec<String>)>>;

/// Every Options page's texts as it draws them (its headings, labels,
/// boxes and buttons), read once per language by drawing each page off
/// the screen, then kept. Commands is left out: its rows are the menu
/// commands.
fn settings_texts(app: &mut App, main: &Context) -> SettingsTexts {
    let id = egui::Id::new(("options_search_index", crate::i18n::language()));
    if let Some(index) = main.data(|d| d.get_temp::<SettingsTexts>(id)) {
        return index;
    }
    let ctx = Context::default();
    ctx.set_fonts(main.fonts(|f| f.definitions().clone()));
    ctx.set_style_of(egui::Theme::Dark, main.style_of(egui::Theme::Dark).as_ref().clone());
    ctx.set_style_of(egui::Theme::Light, main.style_of(egui::Theme::Light).as_ref().clone());
    ctx.set_theme(main.theme());
    let (page_before, capture) = (app.options_page, app.shortcut_editor.capture.clone());
    let mut index = Vec::new();
    for set in OptionsSet::ALL {
        for &page in set.pages() {
            if page == OptionsPage::Commands {
                continue;
            }
            app.options_page = page;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 20000.0),
                )),
                ..Default::default()
            };
            let mut texts: Vec<String> = Vec::new();
            for _ in 0..2 {
                let mut out = ctx.run_ui(input.clone(), |ui| {
                    ui.set_max_width(640.0);
                    draw_page(app, ui);
                });
                out.textures_delta.clear();
                texts.clear();
                for clipped in &out.shapes {
                    collect_texts(&clipped.shape, &mut texts);
                }
            }
            let mut seen = std::collections::HashSet::new();
            texts.retain(|t| t.chars().any(|c| c.is_alphabetic()) && seen.insert(t.clone()));
            index.push((page, texts));
        }
    }
    app.options_page = page_before;
    app.shortcut_editor.capture = capture;
    let index: SettingsTexts = std::sync::Arc::new(index);
    main.data_mut(|d| d.insert_temp(id, index.clone()));
    index
}

fn collect_texts(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(t) => {
            let text = t.galley.text().trim().trim_end_matches(':').trim();
            if !text.is_empty() {
                out.push(text.to_string());
            }
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| collect_texts(s, out)),
        _ => {}
    }
}

/// The pictures of the six categories: a page, the program's mark, three
/// sliders, the pointer, a bulb and a screen.
fn set_icon(p: &egui::Painter, r: egui::Rect, set: OptionsSet, color: egui::Color32) {
    let st = egui::Stroke::new(1.3, color);
    let c = r.center();
    let w = r.width();
    match set {
        OptionsSet::Document => {
            let page = egui::Rect::from_center_size(c, egui::vec2(w * 0.62, w * 0.86));
            p.rect_stroke(page, 1.0, st, egui::StrokeKind::Inside);
        }
        OptionsSet::App => {
            // A drop and a pen nib in a rounded square.
            p.rect_stroke(r.shrink(0.5), 3.0, st, egui::StrokeKind::Inside);
            p.circle_stroke(c + egui::vec2(-1.5, 1.5), w * 0.2, st);
            p.line_segment(
                [
                    c + egui::vec2(0.5, -0.5),
                    c + egui::vec2(w * 0.32, -w * 0.32),
                ],
                st,
            );
        }
        OptionsSet::Customization => {
            for (i, k) in [0.3f32, 0.7, 0.45].iter().enumerate() {
                let y = r.top() + w * (0.22 + i as f32 * 0.28);
                p.line_segment([egui::pos2(r.left(), y), egui::pos2(r.right(), y)], st);
                let x = r.left() + w * k;
                p.rect_filled(
                    egui::Rect::from_center_size(egui::pos2(x, y), egui::vec2(3.0, 5.0)),
                    0.5,
                    color,
                );
            }
        }
        OptionsSet::Tools => crate::ui::icons::draw(p, r, crate::tools::Tool::Pick, color),
        OptionsSet::Global => {
            let bulb = c + egui::vec2(0.0, -w * 0.12);
            p.circle_filled(bulb, w * 0.32, color);
            p.rect_filled(
                egui::Rect::from_center_size(
                    c + egui::vec2(0.0, w * 0.36),
                    egui::vec2(w * 0.3, w * 0.16),
                ),
                1.0,
                color,
            );
        }
        OptionsSet::Workspaces => {
            let screen = egui::Rect::from_min_max(
                r.min + egui::vec2(0.0, w * 0.08),
                egui::pos2(r.right(), r.top() + w * 0.72),
            );
            p.rect_stroke(screen, 1.0, st, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(c.x, screen.bottom()),
                    egui::pos2(c.x, r.bottom() - 1.0),
                ],
                st,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - w * 0.25, r.bottom() - 1.0),
                    egui::pos2(c.x + w * 0.25, r.bottom() - 1.0),
                ],
                st,
            );
        }
    }
}

/// The column at the left: the pages of the category (the workspaces for
/// Workspaces), with Save as Default under the document's pages and
/// Import under the workspaces.
fn list_column(app: &mut App, ui: &mut Ui, rect: egui::Rect, set: OptionsSet) {
    let below = matches!(set, OptionsSet::Document | OptionsSet::Workspaces);
    let list = if below {
        egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.bottom() - 30.0))
    } else {
        rect
    };
    frame_box(ui, list);
    if set == OptionsSet::Workspaces {
        crate::ui::options_pages::workspace_list(app, ui, list);
    } else {
        for (i, p) in set.pages().iter().enumerate() {
            let row = egui::Rect::from_min_size(
                list.min + egui::vec2(2.0, 3.0 + i as f32 * LIST_ROW),
                egui::vec2(list.width() - 4.0, LIST_ROW - 1.0),
            );
            let selected = app.options_page == *p;
            if list_row(
                ui,
                row,
                &tr(p.key()),
                p.tool(),
                selected,
                ("options_list", i),
            )
            .clicked()
            {
                app.options_page = *p;
            }
        }
    }
    if below {
        let b = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 24.0), rect.max);
        if set == OptionsSet::Document {
            let enabled = app.has_document();
            if ui
                .put(
                    b,
                    egui::Button::new(tr("opt.save_as_default")).sense(if enabled {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    }),
                )
                .clicked()
            {
                app.settings.document_defaults = crate::settings::DocumentDefaults::of(app.doc());
                app.status = tr("status.settings_saved");
            }
        } else if ui.put(b, egui::Button::new(tr("opt.import"))).clicked() {
            let parts = app.settings.workspace_parts;
            app.import_workspace_dialog(parts, false);
        }
    }
}

/// One row of the list at the left: the grey bar when picked or under the
/// pointer, a tool's picture when it has one, the name.
pub(crate) fn list_row(
    ui: &mut Ui,
    row: egui::Rect,
    text: &str,
    tool: Option<crate::tools::Tool>,
    selected: bool,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Response {
    let resp = ui.interact(row, egui::Id::new(id), egui::Sense::click());
    if selected {
        ui.painter().rect_filled(row, 0.0, Tokens::control_fill());
    } else if resp.hovered() {
        ui.painter().rect_filled(row, 0.0, Tokens::hovered_row());
    }
    let mut x = row.left() + 6.0;
    if let Some(t) = tool {
        let r = egui::Rect::from_center_size(
            egui::pos2(x + 8.0, row.center().y),
            egui::vec2(16.0, 16.0),
        );
        crate::ui::icons::draw(
            ui.painter(),
            r,
            t,
            crate::ui::icons::tool_color(t, Tokens::icon()),
        );
        x += 22.0;
    }
    ui.painter().text(
        egui::pos2(x, row.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(12.5),
        Tokens::text(),
    );
    resp
}

fn draw_page(app: &mut App, ui: &mut Ui) {
    use crate::ui::options_pages as pg;
    use OptionsPage::*;
    // A command waits for its keys only while its page is shown.
    if !matches!(app.options_page, Commands) {
        app.shortcut_editor.capture = None;
    }
    match app.options_page {
        General => general_page(app, ui),
        TabletMode => pg::tablet_mode_page(app, ui),
        Display => display_page(app, ui),
        Edit => edit_page(app, ui),
        NodesAndHandles => nodes_page(app, ui),
        ClipFrame => clip_frame_page(app, ui),
        BitmapTracing => crate::ui::options_global::bitmap_tracing_page(app, ui),
        Snapping => snapping_page(app, ui),
        Save => save_page(app, ui),
        Text => text_page(app, ui),
        PenSettings => pg::pen_page(app, ui),
        Warnings => crate::ui::options_global::warnings_page(app, ui),
        Macros => pg::macros_page(app, ui),
        Plugins => pg::plugins_page(app, ui),
        Appearance => appearance_page(app, ui),
        Commands => commands_page(app, ui),
        CommandBars => command_bars_page(app, ui),
        ColorPalette => color_palette_page(app, ui),
        Pick => pick_page(app, ui),
        Eraser => eraser_page(app, ui),
        ZoomPan => zoom_pan_page(app, ui),
        Curves => curves_page(app, ui),
        SmartDrawing => pg::smart_drawing_page(app, ui),
        Rectangle => rectangle_page(app, ui),
        Ellipse => ellipse_page(app, ui),
        GraphPaper => graph_paper_page(app, ui),
        Spiral => spiral_page(app, ui),
        Table => table_page(app, ui),
        Dimension => pg::dimension_page(app, ui, false),
        AngularDimension => pg::dimension_page(app, ui, true),
        Connector => pg::connector_page(app, ui),
        MeshFill => pg::mesh_fill_page(app, ui),
        GlobalGeneral => global_general_page(app, ui),
        Printing => crate::ui::options_global::printing_page(app, ui),
        FileLocations => file_locations_page(app, ui),
        FileFormats => crate::ui::options_global::file_formats_page(app, ui),
        GlobalColor => pg::global_color_page(app, ui),
        Workspace => workspace_page(app, ui),
        DocumentGeneral => document_general_page(app, ui),
        PageSize => crate::ui::dialogs::page_size_page(app, ui),
        Layout => layout_page(app, ui),
        Background => background_page(app, ui),
        Guidelines => crate::ui::layout_options::guidelines_page(app, ui),
        Grid => crate::ui::layout_options::grid_page(app, ui),
        Rulers => crate::ui::layout_options::rulers_page(app, ui),
        DocumentSave => pg::document_save_page(app, ui),
    }
}

/// A label right-aligned in a grid's first column.
pub(crate) fn row_label(ui: &mut Ui, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // A drag on the label slides the number field of its row (#3044).
        let resp = ui.add(egui::Label::new(text).sense(egui::Sense::DRAG));
        crate::ui::field::label_slides(ui, &resp);
    });
}

pub(crate) fn grid(id: &str) -> egui::Grid {
    egui::Grid::new(id).num_columns(2).spacing([8.0, 8.0])
}

pub(crate) fn combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    options: &[T],
    label: impl Fn(T) -> String,
    width: f32,
) -> bool {
    let mut changed = false;
    crate::ui::keynav::ComboBox::from_id_salt(id)
        .selected_text(label(*value))
        .width(width)
        .show_ui(ui, |ui| {
            for o in options {
                if ui.selectable_label(*value == *o, label(*o)).clicked() {
                    *value = *o;
                    changed = true;
                }
            }
        });
    changed
}

fn rgb_button(ui: &mut Ui, rgb: &mut [u8; 3]) -> bool {
    let resp = ui.color_edit_button_srgb(rgb);
    // A frame, so a white colour shows on the white page.
    ui.painter().rect_stroke(
        resp.rect,
        0.0,
        egui::Stroke::new(1.0, Tokens::control_border()),
        egui::StrokeKind::Inside,
    );
    resp.changed()
}

// ----- CD Draw options -------------------------------------------------

fn general_page(app: &mut App, ui: &mut Ui) {
    heading(ui, &tr("opt.getting_started"));
    grid("startup").show(ui, |ui| {
        row_label(ui, &trf("opt.on_startup", &[("app", "CD Draw")]));
        let mut s = app.settings.startup;
        if combo(ui, "startup", &mut s, &Startup::ALL, |v| tr(v.key()), 150.0) {
            app.settings.startup = s;
            app.settings.show_welcome_on_start = s == Startup::WelcomeScreen;
        }
        ui.end_row();
    });
    ui.checkbox(
        &mut app.settings.show_new_document_dialog,
        tr("opt.show_new_document_dialog"),
    );
    ui.checkbox(&mut app.settings.show_splash, tr("options.show_splash"));
    // The recent documents as large thumbnails (TraceDraw 0.61, #5496).
    ui.checkbox(&mut app.settings.recent_as_tiles, tr("options.recent_as_tiles"))
        .rich_tip(crate::ui::tips::pair("options.recent_as_tiles", "options.recent_as_tiles_tip"));
    sep(ui);
    heading(ui, &tr("opt.undo_levels"));
    grid("undo_grid").show(ui, |ui| {
        row_label(ui, &tr("opt.undo_regular"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.settings.undo_levels).range(1..=99_999),
        );
        ui.end_row();
    });
}

fn display_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(&mut app.proof_colors, tr("opt.proof_colors"));
    sep(ui);
    heading(ui, &tr("options.other_controls"));
    ui.columns(2, |c| {
        off_check(&mut c[0], false, &tr("opt.interruptible_refresh"));
        off_check(&mut c[0], false, &tr("opt.manual_refresh"));
        off_check(&mut c[0], true, &tr("opt.auto_panning"));
        c[0].checkbox(&mut app.settings.show_tooltips, tr("opt.show_tooltips"));
        off_check(&mut c[1], true, &tr("opt.antialiased_bitmaps"));
        c[1].checkbox(
            &mut app.settings.hide_bbox_curve_tools,
            tr("opt.hide_bbox_curve_tools"),
        );
        off_check(&mut c[1], false, &tr("opt.highlight_selected_outline"));
    });
    // Wireframe without the steps of blends, contours and extrusions (#6180).
    ui.checkbox(&mut app.settings.simple_wireframe, tr("options.simple_wireframe"))
        .rich_tip(crate::ui::tips::pair("options.simple_wireframe", "options.simple_wireframe_tip"));
    ui.checkbox(&mut app.settings.transparency_slider, tr("options.transparency_slider"))
        .rich_tip(crate::ui::tips::pair("options.transparency_slider", "options.transparency_slider_tip"));
    sep(ui);
    heading(ui, &tr("options.full_screen_preview"));
    off_radio(ui, false, &tr("opt.use_normal_view"));
    off_radio(ui, true, &tr("opt.use_enhanced_view"));
    ui.checkbox(
        &mut app.settings.preview_page_border,
        tr("options.show_page_border"),
    );
    // The middle button moves the drawing in Full-Screen Preview (#6273).
    ui.checkbox(&mut app.settings.preview_middle_pan, tr("options.preview_middle_pan"))
        .rich_tip(crate::ui::tips::pair("options.preview_middle_pan", "options.preview_middle_pan_tip"));
    sep(ui);
    heading(ui, &tr("opt.navigation"));
    grid("display_wheel").show(ui, |ui| {
        row_label(ui, &tr("opt.wheel_default_action"));
        let mut zoom = app.settings.wheel_zooms;
        combo(
            ui,
            "wheel",
            &mut zoom,
            &[true, false],
            |v| {
                tr(if v {
                    "opt.wheel_zoom"
                } else {
                    "opt.wheel_scroll"
                })
            },
            110.0,
        );
        app.settings.wheel_zooms = zoom;
        ui.end_row();
        // The zoom of a wheel notch and of Zoom In / Zoom Out, the same
        // settings as Tools > Zoom/Pan.
        row_label(ui, &tr("opt.zoom_rate"));
        wheel_zoom_rate(app, ui);
        ui.end_row();
        row_label(ui, &tr("opt.alternate_zoom_rate"));
        key_zoom_rate(app, ui);
        ui.end_row();
    });
}

/// How much a wheel notch zooms, typed in percent (1 to 100), with a
/// button back to the first value.
fn wheel_zoom_rate(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [70.0, 22.0],
            crate::ui::field::NumField::new(&mut app.settings.wheel_zoom_step)
                .range(1.0..=100.0)
                .max_decimals(1)
                .speed(0.5)
                .suffix(" %"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.wheel_zoom_step",
            "options.wheel_zoom_step_tip",
        ));
        if ui.button(tr("options.reset")).clicked() {
            app.settings.wheel_zoom_step = crate::settings::DEFAULT_WHEEL_ZOOM_STEP;
        }
    });
}

/// Zoom In and Zoom Out (Ctrl++, Ctrl+-) by a fixed percent when ticked,
/// typed in percent (1 to 100), with a button back to the first value.
fn key_zoom_rate(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut app.settings.key_zoom_fixed, "")
            .rich_tip(crate::ui::tips::pair(
                "options.key_zoom_fixed",
                "options.key_zoom_fixed_tip",
            ));
        let on = app.settings.key_zoom_fixed;
        ui.add_enabled(
            on,
            crate::ui::field::NumField::new(&mut app.settings.key_zoom_step)
                .range(1.0..=100.0)
                .max_decimals(1)
                .speed(0.5)
                .suffix(" %")
                .width(70.0),
        );
        if ui.add_enabled(on, egui::Button::new(tr("options.reset"))).clicked() {
            app.settings.key_zoom_step = crate::settings::DEFAULT_KEY_ZOOM_STEP;
        }
    });
}

/// Two rulers drawn at the calibrated resolution, 100 mm and 4 inches
/// long, to hold a real ruler against.
fn calibration_rulers(ui: &mut Ui, ppi: f32) {
    let per_mm = ppi / 25.4;
    let pad = 8.0;
    // Room at the right end for the unit's name.
    let width = 100.0 * per_mm + pad + 30.0;
    for metric in [true, false] {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect(
            rect,
            0.0,
            crate::theme::Tokens::field(),
            egui::Stroke::new(1.0, crate::theme::Tokens::control_border()),
            egui::StrokeKind::Inside,
        );
        let x0 = rect.left() + pad;
        let top = rect.top() + 1.0;
        let font = egui::FontId::proportional(10.0);
        let (count, step, label_every, unit) = if metric {
            (100, per_mm, 10, "mm")
        } else {
            // Eighths of an inch.
            (32, ppi / 8.0, 8, "in")
        };
        for i in 0..=count {
            let x = (x0 + i as f32 * step).round() + 0.5;
            let long = i % label_every == 0;
            let mid = if metric { i % 5 == 0 } else { i % 4 == 0 };
            let h = if long {
                14.0
            } else if mid {
                9.0
            } else {
                5.0
            };
            p.line_segment(
                [egui::pos2(x, top), egui::pos2(x, top + h)],
                egui::Stroke::new(1.0, Tokens::text()),
            );
            if long {
                let n = if metric { i } else { i / 8 };
                p.text(
                    egui::pos2(x, top + 16.0),
                    egui::Align2::CENTER_TOP,
                    n.to_string(),
                    font.clone(),
                    Tokens::text(),
                );
            }
        }
        p.text(
            egui::pos2(rect.right() - 4.0, rect.bottom() - 3.0),
            egui::Align2::RIGHT_BOTTOM,
            unit,
            font,
            Tokens::text_dim(),
        );
        ui.add_space(4.0);
    }
}

fn edit_page(app: &mut App, ui: &mut Ui) {
    grid("edit").show(ui, |ui| {
        row_label(ui, &tr("opt.constrain_angle"));
        ui.horizontal(|ui| {
            ui.add_sized(
                [64.0, 22.0],
                egui::DragValue::new(&mut app.settings.constrain_angle)
                    .range(0.1..=90.0)
                    .max_decimals(1)
                    .speed(0.5),
            );
            ui.label(tr("options.degrees"));
        });
        ui.end_row();
        row_label(ui, &tr("opt.drawing_precision"));
        ui.horizontal(|ui| {
            ui.add_sized(
                [64.0, 22.0],
                egui::DragValue::new(&mut app.settings.precision).range(0..=10),
            );
            ui.label(tr("options.decimal_places"));
        });
        ui.end_row();
        // Trim: the object picked last cuts the ones picked before it
        // (#3898).
        ui.label("");
        ui.checkbox(&mut app.settings.trim_last_cuts, tr("options.trim_last_cuts"))
            .rich_tip(crate::ui::tips::pair(
                "options.trim_last_cuts",
                "options.trim_last_cuts_tip",
            ));
        ui.end_row();
        // A rectangle's or ellipse's contour, broken apart, stays
        // rectangles or ellipses (#6331).
        ui.label("");
        ui.checkbox(
            &mut app.settings.contour_keep_shapes,
            tr("options.contour_keep_shapes"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.contour_keep_shapes",
            "options.contour_keep_shapes_tip",
        ));
        ui.end_row();
        // Bitmap effect dialogs open with the settings given last time
        // with OK (#6104).
        ui.label("");
        ui.checkbox(
            &mut app.settings.fx_remember_last,
            tr("options.fx_remember_last"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.fx_remember_last",
            "options.fx_remember_last_tip",
        ));
        ui.end_row();
        // Area Fill with Live: each area an object of its own, the lines
        // left ungrouped (#5064).
        ui.label("");
        ui.checkbox(
            &mut app.settings.live_fills_as_objects,
            tr("options.live_fills_as_objects"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.live_fills_as_objects",
            "options.live_fills_as_objects_tip",
        ));
        ui.end_row();
        // Fit Text to Path groups the text with its path (#4826).
        ui.label("");
        ui.checkbox(
            &mut app.settings.group_text_on_path,
            tr("options.group_text_on_path"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.group_text_on_path",
            "options.group_text_on_path_tip",
        ));
        ui.end_row();
        // The OpenType button beside selected characters (#5127).
        ui.label("");
        ui.checkbox(
            &mut app.settings.opentype_near_selection,
            tr("options.opentype_near_selection"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.opentype_near_selection",
            "options.opentype_near_selection_tip",
        ));
        ui.end_row();
        ui.label("");
        ui.add_enabled(
            app.settings.opentype_near_selection,
            egui::Checkbox::new(
                &mut app.settings.opentype_previews,
                tr("options.opentype_previews"),
            ),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.opentype_previews",
            "options.opentype_previews_tip",
        ));
        ui.end_row();
        // The target arrow while picking the object to copy from (#5174).
        ui.label("");
        ui.checkbox(
            &mut app.settings.copy_target_pointer,
            tr("options.copy_target_pointer"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.copy_target_pointer",
            "options.copy_target_pointer_tip",
        ));
        ui.end_row();
        // A shorter property bar (#4868).
        ui.label("");
        ui.checkbox(
            &mut app.settings.lean_property_bar,
            tr("options.lean_property_bar"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.lean_property_bar",
            "options.lean_property_bar_tip",
        ));
        ui.end_row();
        // Text fields first on the bar with text picked (#5536).
        ui.label("");
        ui.checkbox(
            &mut app.settings.text_fields_first,
            tr("options.text_fields_first"),
        )
        .rich_tip(crate::ui::tips::pair(
            "options.text_fields_first",
            "options.text_fields_first_tip",
        ));
        ui.end_row();
        // Pattern Along Path works as the stretched, scattered and tiled
        // brushes too (#5233).
        ui.label("");
        ui.checkbox(&mut app.settings.pattern_brush, tr("options.pattern_brush"))
            .rich_tip(crate::ui::tips::pair(
                "options.pattern_brush",
                "options.pattern_brush_tip",
            ));
        ui.end_row();
        // Convert to Curves takes a Grid's and a Transform's copies too
        // (#5373).
        ui.label("");
        ui.checkbox(&mut app.settings.curves_with_copies, tr("options.curves_with_copies"))
            .rich_tip(crate::ui::tips::pair(
                "options.curves_with_copies",
                "options.curves_with_copies_tip",
            ));
        ui.end_row();
    });
    off_check(ui, true, &tr("opt.double_click_edit_bitmaps"));
    sep(ui);
    heading(ui, &tr("opt.inactive_visibility"));
    ui.horizontal(|ui| {
        let mut v = app.settings.focus_visibility as f32;
        if slider(
            ui,
            egui::Slider::new(&mut v, 0.0..=100.0)
                .suffix(" %")
                .integer(),
        )
        .changed()
        {
            app.settings.focus_visibility = v.round() as u8;
        }
        if ui.button(tr("options.reset")).clicked() {
            app.settings.focus_visibility = 20;
        }
    });
    note(ui, &tr("options.focus_inactive_hint"));
    ui.add_space(4.0);
    ui.checkbox(
        &mut app.settings.focus_double_click,
        tr("opt.focus_double_click"),
    );
    // TraceDraw 0.61's new options, off at first: contour steps that stay
    // rectangles and ellipses (#6331), effect windows with the last
    // values (#6104), arrow keys in the Objects panel (#6239) and row and
    // column arrows on any table (#6359).
    sep(ui);
    ui.checkbox(&mut app.settings.contour_keep_shapes, tr("options.contour_keep_shapes"))
        .rich_tip(crate::ui::tips::pair("options.contour_keep_shapes", "options.contour_keep_shapes_tip"));
    ui.checkbox(&mut app.settings.fx_remember_last, tr("options.fx_remember_last"))
        .rich_tip(crate::ui::tips::pair("options.fx_remember_last", "options.fx_remember_last_tip"));
    ui.checkbox(&mut app.settings.objects_arrow_keys, tr("options.objects_arrow_keys"))
        .rich_tip(crate::ui::tips::pair("options.objects_arrow_keys", "options.objects_arrow_keys_tip"));
    ui.checkbox(&mut app.settings.table_arrows_any, tr("options.table_arrows_any"))
        .rich_tip(crate::ui::tips::pair("options.table_arrows_any", "options.table_arrows_any_tip"));
    // TraceDraw 0.61.1 to 0.63's new options, off at first too.
    ui.checkbox(&mut app.settings.effects_scale_with_object, tr("options.effects_scale_with_object"))
        .rich_tip(crate::ui::tips::pair("options.effects_scale_with_object", "options.effects_scale_with_object_tip"));
    ui.checkbox(&mut app.settings.mirror_from_origin, tr("options.mirror_from_origin"))
        .rich_tip(crate::ui::tips::pair("options.mirror_from_origin", "options.mirror_from_origin_tip"));
    ui.checkbox(&mut app.settings.guide_rotate_shift_free, tr("options.guide_rotate_shift_free"))
        .rich_tip(crate::ui::tips::pair("options.guide_rotate_shift_free", "options.guide_rotate_shift_free_tip"));
    ui.checkbox(&mut app.settings.layer_menu_delete_empty, tr("options.layer_menu_delete_empty"))
        .rich_tip(crate::ui::tips::pair("options.layer_menu_delete_empty", "options.layer_menu_delete_empty_tip"));
    ui.checkbox(&mut app.settings.bitmap_size_in_mb, tr("options.bitmap_size_in_mb"))
        .rich_tip(crate::ui::tips::pair("options.bitmap_size_in_mb", "options.bitmap_size_in_mb_tip"));
    ui.checkbox(&mut app.settings.macros_remember_collapsed, tr("options.macros_remember_collapsed"))
        .rich_tip(crate::ui::tips::pair("options.macros_remember_collapsed", "options.macros_remember_collapsed_tip"));
    ui.checkbox(&mut app.settings.page_copy_next_number, tr("options.page_copy_next_number"))
        .rich_tip(crate::ui::tips::pair("options.page_copy_next_number", "options.page_copy_next_number_tip"));
}

fn shape_label(s: NodeShape) -> String {
    match s {
        NodeShape::Square => "\u{25FB}".into(),
        NodeShape::Circle => "\u{25CB}".into(),
        NodeShape::Diamond => "\u{2666}".into(),
    }
}

fn nodes_page(app: &mut App, ui: &mut Ui) {
    let n = &mut app.settings.nodes;
    grid("node_size").show(ui, |ui| {
        row_label(ui, &tr("opt.node_size"));
        combo(
            ui,
            "node_size",
            &mut n.size,
            &NodeSize::ALL,
            |v| tr(v.key()),
            90.0,
        );
        ui.end_row();
    });
    sep(ui);
    heading(ui, &tr("opt.node_shape"));
    grid("node_shapes").show(ui, |ui| {
        row_label(ui, &tr("opt.node_cusp"));
        combo(ui, "cusp", &mut n.cusp, &NodeShape::ALL, shape_label, 40.0);
        ui.end_row();
        row_label(ui, &tr("opt.node_smooth"));
        combo(
            ui,
            "smooth",
            &mut n.smooth,
            &NodeShape::ALL,
            shape_label,
            40.0,
        );
        ui.end_row();
        row_label(ui, &tr("opt.node_symmetrical"));
        combo(
            ui,
            "symmetrical",
            &mut n.symmetrical,
            &NodeShape::ALL,
            shape_label,
            40.0,
        );
        ui.end_row();
        ui.label("");
        if ui.button(tr("options.reset")).clicked() {
            let d = crate::settings::NodePrefs::default();
            n.cusp = d.cusp;
            n.smooth = d.smooth;
            n.symmetrical = d.symmetrical;
        }
        ui.end_row();
    });
    ui.checkbox(&mut n.show_direction, tr("opt.show_curve_direction"));
    ui.checkbox(&mut app.settings.node_tracking, tr("opt.node_tracking"));
    // The Shape tool's corner rings (#635, #884): a ring inside each
    // corner of the curve being edited, dragged to round it.
    let n = &mut app.settings.nodes;
    ui.checkbox(&mut n.corner_widgets, tr("options.corner_widgets"))
        .on_hover_text(tr("options.corner_widgets_tip"));
    ui.add_enabled_ui(n.corner_widgets, |ui| {
        ui.indent("corner_rings", |ui| {
            ui.checkbox(&mut n.corner_one_at_a_time, tr("options.corner_one_at_a_time"))
                .on_hover_text(tr("options.corner_one_at_a_time_tip"));
            ui.checkbox(&mut n.corners_follow_edits, tr("options.corners_follow_edits"))
                .on_hover_text(tr("options.corners_follow_edits_tip"));
        });
    });
    ui.horizontal(|ui| {
        ui.label(tr("options.node_pick_distance"));
        ui.add(
            egui::DragValue::new(&mut n.pick_distance)
                .range(2.0..=20.0)
                .speed(0.2)
                .max_decimals(0)
                .suffix(" px"),
        )
        .on_hover_text(tr("options.node_pick_distance_tip"));
    });
    sep(ui);
    heading(ui, &tr("options.colors"));
    // The scheme is Custom as soon as a colour is not the default one;
    // choosing Default puts both back.
    let d = crate::settings::NodePrefs::default();
    let mut custom = n.main_rgb != d.main_rgb || n.secondary_rgb != d.secondary_rgb;
    let custom_id = ui.id().with("node_scheme_custom");
    custom |= ui.data(|m| m.get_temp(custom_id)).unwrap_or(false);
    grid("node_colors").show(ui, |ui| {
        row_label(ui, &tr("opt.color_scheme"));
        let before = custom;
        combo(
            ui,
            "node_scheme",
            &mut custom,
            &[false, true],
            |v| {
                tr(if v {
                    "opt.scheme_custom"
                } else {
                    "opt.scheme_default"
                })
            },
            150.0,
        );
        if before && !custom {
            n.main_rgb = d.main_rgb;
            n.secondary_rgb = d.secondary_rgb;
        }
        ui.end_row();
        row_label(ui, &tr("opt.main_color"));
        ui.add_enabled_ui(custom, |ui| {
            ui.horizontal(|ui| {
                rgb_button(ui, &mut n.main_rgb);
                if ui.button(tr("options.reset")).clicked() {
                    n.main_rgb = d.main_rgb;
                }
            });
        });
        ui.end_row();
        row_label(ui, &tr("opt.secondary_color"));
        ui.add_enabled_ui(custom, |ui| {
            ui.horizontal(|ui| {
                rgb_button(ui, &mut n.secondary_rgb);
                if ui.button(tr("options.reset")).clicked() {
                    n.secondary_rgb = d.secondary_rgb;
                }
            });
        });
        ui.end_row();
    });
    ui.data_mut(|m| m.insert_temp(custom_id, custom));
    ui.checkbox(&mut n.unselected_filled, tr("opt.show_highlight"));
    off_check(ui, false, &tr("opt.node_types_colors"));
}

fn clip_frame_page(app: &mut App, ui: &mut Ui) {
    let p = &mut app.settings.clip_frame;
    ui.horizontal(|ui| {
        ui.label(tr("opt.clip_drag_into"));
        off_combo(ui, "clip_drag", &tr("opt.clip_frame_with_content"), 170.0);
    });
    ui.indent("clip_drag_choices", |ui| {
        ui.add_space(4.0);
        off_radio(ui, true, &tr("opt.clip_ignore_frame"));
        off_radio(ui, false, &tr("opt.clip_add_to_frame"));
        off_radio(ui, false, &tr("opt.clip_replace_contents"));
    });
    sep(ui);
    ui.label(tr("opt.auto_center"));
    for (v, key) in [
        (AutoCenter::WhenOutside, "opt.auto_center_outside"),
        (AutoCenter::Always, "opt.auto_center_always"),
        (AutoCenter::Never, "opt.auto_center_never"),
    ] {
        ui.radio_value(&mut p.auto_center, v, tr(key));
    }
    note(ui, &tr("opt.auto_center_note"));
    sep(ui);
    ui.checkbox(&mut p.empty_lines, tr("opt.empty_frame_lines"));
    off_radio(ui, true, &tr("opt.empty_lines_always"));
    off_radio(ui, false, &tr("opt.empty_lines_screen"));
    sep(ui);
    note(ui, &tr("opt.clip_note"));
    sep(ui);
    // Extract Contents leaves the plain shape (#6564).
    ui.checkbox(&mut app.settings.extract_frees_frame, tr("options.extract_frees_frame"))
        .rich_tip(crate::ui::tips::pair("options.extract_frees_frame", "options.extract_frees_frame_tip"));
}

fn snapping_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(&mut app.snap.objects, tr("opt.snap_to_objects"));
    off_check(ui, true, &tr("opt.snap_to_self"));
    ui.checkbox(&mut app.snap.page, tr("opt.snap_to_page"));
    ui.horizontal(|ui| {
        ui.label(tr("opt.snapping_radius"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.settings.snap.threshold_px).range(1.0..=100.0),
        );
        ui.label(tr("options.pixels"));
    });
    ui.checkbox(&mut app.settings.snap.show_marks, tr("opt.show_snap_marks"));
    ui.add_enabled(
        app.settings.snap.show_marks,
        egui::Checkbox::new(
            &mut app.settings.snap.screen_tips,
            tr("opt.snap_screen_tip"),
        ),
    );
    sep(ui);
    heading(ui, &tr("opt.snap_modes"));
    let modes = &mut app.settings.snap.modes;
    egui::Frame::new()
        .fill(Tokens::field())
        .stroke(egui::Stroke::new(1.0, Tokens::control_border()))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical()
                .id_salt("snap_modes_list")
                .max_height(150.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for m in crate::snap_points::SnapMode::ALL {
                        ui.horizontal(|ui| {
                            let mut on = modes.get(m);
                            if ui.checkbox(&mut on, "").changed() {
                                modes.set(m, on);
                            }
                            let (r, _) = ui
                                .allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                            crate::canvas::draw_snap_glyph(
                                ui.painter(),
                                r.center(),
                                m,
                                Tokens::icon(),
                            );
                            ui.label(tr(m.key()));
                        });
                    }
                });
        });
    ui.horizontal(|ui| {
        if ui.button(tr("opt.select_all")).clicked() {
            *modes = crate::snap_points::SnapModes::default();
        }
        if ui.button(tr("opt.deselect_all")).clicked() {
            *modes = crate::snap_points::SnapModes::none();
        }
    });
}

/// A length typed in the document's units, kept in millimetres.
fn length_field(ui: &mut Ui, units: Units, mm: &mut f64, max_mm: f64) {
    let mut v = units.world_from_mm(*mm);
    let resp = ui.add_sized(
        [80.0, 22.0],
        crate::ui::field::NumField::new(&mut v)
            .range(0.0..=units.world_from_mm(max_mm))
            .max_decimals(3)
            .speed(0.1),
    );
    if resp.changed() && v.is_finite() {
        *mm = units.world_to_mm(v).clamp(0.0, max_mm);
    }
    ui.label(units.short());
}

/// The colour and line style of a kind of guide.
fn guide_look(
    ui: &mut Ui,
    id: &str,
    color: &mut [u8; 3],
    style: &mut crate::live_guides::GuideStyle,
) {
    grid(id).show(ui, |ui| {
        row_label(ui, &tr("options.guide_color"));
        crate::ui::tips::tip_over(
            ui,
            crate::ui::tips::pair("options.guide_color", "options.guide_color_tip"),
            |ui| {
                rgb_button(ui, color);
            },
        );

        ui.end_row();
        row_label(ui, &tr("options.guide_style"));
        crate::ui::tips::tip_over(
            ui,
            crate::ui::tips::pair("options.guide_style", "options.guide_style_tip"),
            |ui| {
                combo(
                    ui,
                    &format!("{id}_style"),
                    style,
                    &crate::live_guides::GuideStyle::ALL,
                    |v| tr(v.key()),
                    140.0,
                );
            },
        );

        ui.end_row();
    });
}

/// Options > Alignment Guides: what lines up with what while objects are
/// moved, drawn or resized.
pub(crate) fn alignment_guides_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(
        &mut app.snap.alignment_guides,
        tr("options.alignment_guides_on"),
    );
    let units = app.units;
    let on = app.snap.alignment_guides;
    let a = &mut app.settings.snap.align;
    ui.add_enabled_ui(on, |ui| {
        chrome::section(ui, &tr("options.align_moving"));
        ui.indent("align_moving", |ui| {
            ui.radio_value(
                &mut a.each_object,
                false,
                tr("options.align_selection_as_one"),
            );
            ui.radio_value(&mut a.each_object, true, tr("options.align_each_object"));
        });
        chrome::section(ui, &tr("options.align_what"));
        ui.indent("align_what", |ui| {
            ui.checkbox(&mut a.edges, tr("options.align_edges"));
            ui.checkbox(&mut a.centers, tr("options.align_centers"));
            ui.checkbox(&mut a.page, tr("options.align_page"));
            ui.checkbox(&mut a.equal_spacing, tr("options.align_equal_spacing"));
            ui.checkbox(&mut a.equal_size, tr("options.align_equal_size"));
        });
        chrome::section(ui, &tr("options.align_margins"));
        ui.indent("align_margins", |ui| {
            ui.checkbox(&mut a.margins, tr("options.align_margins_on"));
            ui.add_enabled_ui(a.margins, |ui| {
                grid("align_margin_values").show(ui, |ui| {
                    row_label(ui, &tr("options.align_offset"));
                    ui.horizontal(|ui| length_field(ui, units, &mut a.offset_mm, 1000.0));
                    ui.end_row();
                    row_label(ui, &tr("options.align_inset"));
                    ui.horizontal(|ui| length_field(ui, units, &mut a.inset_mm, 1000.0));
                    ui.end_row();
                });
            });
        });
        chrome::section(ui, &tr("options.guide_look"));
        guide_look(ui, "align_look", &mut a.color, &mut a.style);
        if ui.button(tr("options.reset")).clicked() {
            *a = crate::live_guides::AlignOptions::default();
        }
    });
}

/// The angles offered as check boxes on the Dynamic Guides page.
const DYNAMIC_PRESETS: [f64; 12] = [
    0.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0, 105.0, 120.0, 135.0, 150.0, 165.0,
];

/// Options > Dynamic Guides: the angles of the guides from acquired snap
/// points, their tip and ticks.
pub(crate) fn dynamic_guides_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(
        &mut app.snap.dynamic_guides,
        tr("options.dynamic_guides_on"),
    );
    let units = app.units;
    let on = app.snap.dynamic_guides;
    let d = &mut app.settings.snap.dynamic;
    ui.add_enabled_ui(on, |ui| {
        chrome::section(ui, &tr("options.dynamic_angles"));
        ui.indent("dyn_angles", |ui| {
            let mut angles = d.clean_angles();
            egui::Grid::new("dyn_angle_grid")
                .num_columns(4)
                .show(ui, |ui| {
                    for (i, a) in DYNAMIC_PRESETS.iter().enumerate() {
                        let mut has = angles.iter().any(|b| (b - a).abs() < 1e-6);
                        if ui.checkbox(&mut has, format!("{a:.0}\u{00B0}")).changed() {
                            if has {
                                angles.push(*a);
                            } else {
                                angles.retain(|b| (b - a).abs() >= 1e-6);
                            }
                        }
                        if i % 4 == 3 {
                            ui.end_row();
                        }
                    }
                });
            // Other angles, each with a button that takes it away.
            let others: Vec<f64> = angles
                .iter()
                .copied()
                .filter(|a| !DYNAMIC_PRESETS.iter().any(|b| (b - a).abs() < 1e-6))
                .collect();
            if !others.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for a in others {
                        if ui
                            .button(format!("{a:.1}\u{00B0} \u{00D7}"))
                            .on_hover_text(tr("options.dynamic_remove_angle"))
                            .clicked()
                        {
                            angles.retain(|b| (b - a).abs() >= 1e-6);
                        }
                    }
                });
            }
            ui.horizontal(|ui| {
                let id = egui::Id::new("dyn_new_angle");
                let mut v: f64 = ui.data_mut(|m| *m.get_temp_mut_or(id, 22.5));
                ui.add_sized(
                    [70.0, 22.0],
                    egui::DragValue::new(&mut v)
                        .range(0.0..=179.9)
                        .max_decimals(1),
                );
                ui.label(tr("options.degrees"));
                if ui.button(tr("options.dynamic_add_angle")).clicked() && v.is_finite() {
                    angles.push(v);
                }
                ui.data_mut(|m| m.insert_temp(id, v));
            });
            angles.sort_by(|a, b| a.total_cmp(b));
            if angles != d.angles {
                d.angles = angles;
            }
        });
        chrome::section(ui, &tr("options.dynamic_display"));
        ui.indent("dyn_display", |ui| {
            ui.checkbox(&mut d.tooltip, tr("options.dynamic_tooltip"));
            ui.checkbox(&mut d.ticks, tr("options.dynamic_ticks"));
            ui.add_enabled_ui(d.ticks, |ui| {
                grid("dyn_ticks").show(ui, |ui| {
                    row_label(ui, &tr("options.dynamic_tick_spacing"));
                    ui.horizontal(|ui| length_field(ui, units, &mut d.tick_mm, 10_000.0));
                    ui.end_row();
                });
                ui.checkbox(&mut d.snap_ticks, tr("options.dynamic_snap_ticks"));
            });
        });
        chrome::section(ui, &tr("options.guide_look"));
        guide_look(ui, "dyn_look", &mut d.color, &mut d.style);
        if ui.button(tr("options.reset")).clicked() {
            *d = crate::live_guides::DynamicOptions::default();
        }
    });
}

/// A read-only path with a Browse button that picks a folder (desktop).
/// The system's folder window runs beside the interface and its answer
/// comes back under `key` on a later frame (#1399), as for the other
/// places that ask for a folder.
fn path_field(
    ui: &mut Ui,
    dir: &mut Option<std::path::PathBuf>,
    fallback: String,
    place: crate::files::FolderUse,
    key: &'static str,
) {
    if let Some(p) = crate::files::take_picked(key) {
        *dir = Some(p);
    }
    let text = dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or(fallback);
    let action = place.action();
    ui.horizontal(|ui| {
        ui.add_enabled(
            false,
            egui::TextEdit::singleline(&mut text.clone()).desired_width(320.0),
        );
        let can = matches!(action, crate::files::FolderAction::PickFolder(_));
        if ui
            .add_enabled(can, egui::Button::new(tr("options.browse")))
            .clicked()
        {
            if let crate::files::FolderAction::PickFolder(token) = action {
                crate::files::pick_folder_into(token, None, key);
            }
        }
    });
}

fn save_page(app: &mut App, ui: &mut Ui) {
    let b = &mut app.settings.backup;
    heading(ui, &tr("opt.backup"));
    ui.checkbox(&mut b.before_save, tr("opt.backup_before_save"));
    ui.add_enabled_ui(b.before_save, |ui| {
        let mut choose = b.before_save_dir.is_some();
        ui.horizontal_top(|ui| {
            ui.label(tr("opt.backup_to"));
            ui.vertical(|ui| {
                ui.radio_value(&mut choose, false, tr("opt.same_folder"));
                ui.radio_value(&mut choose, true, tr("opt.choose_location"));
            });
        });
        if choose && b.before_save_dir.is_none() {
            b.before_save_dir = Some(std::env::temp_dir());
        } else if !choose {
            b.before_save_dir = None;
        }
        ui.add_enabled_ui(choose, |ui| {
            path_field(
                ui,
                &mut b.before_save_dir,
                std::env::temp_dir().display().to_string(),
                crate::files::FolderUse::BackupFolder,
                "options-before-save-folder",
            );
        });
    });
    sep(ui);
    heading(ui, &tr("opt.auto_backup"));
    ui.horizontal(|ui| {
        ui.checkbox(&mut b.auto, tr("opt.backup_every"));
        ui.add_enabled_ui(b.auto, |ui| {
            combo(
                ui,
                "backup_minutes",
                &mut b.minutes,
                &[1, 2, 5, 10, 15, 20, 30, 45, 60],
                |m| m.to_string(),
                60.0,
            );
        });
        ui.label(tr("options.minutes"));
    });
    ui.add_enabled_ui(b.auto, |ui| {
        let mut choose = b.auto_dir.is_some();
        ui.horizontal_top(|ui| {
            ui.label(tr("opt.backup_to"));
            ui.vertical(|ui| {
                ui.radio_value(&mut choose, false, tr("opt.user_temp_folder"));
                ui.radio_value(&mut choose, true, tr("opt.choose_location"));
            });
        });
        let fallback = crate::app::App::auto_backup_dir_default()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        if choose && b.auto_dir.is_none() {
            b.auto_dir = crate::app::App::auto_backup_dir_default();
        } else if !choose {
            b.auto_dir = None;
        }
        ui.add_enabled_ui(choose, |ui| {
            path_field(
                ui,
                &mut b.auto_dir,
                fallback,
                crate::files::FolderUse::AutoBackupFolder,
                "options-auto-backup-folder",
            )
        });
    });
    sep(ui);
    heading(ui, &tr("opt.save_older_versions"));
    off_check(ui, true, &tr("opt.ask_when_saving"));
    off_radio(ui, true, &tr("opt.keep_appearance"));
    off_radio(ui, false, &tr("opt.keep_editable"));
}

fn text_page(app: &mut App, ui: &mut Ui) {
    let labels = [
        tr("options.display"),
        tr("opt.paragraph_text"),
        tr("opt.fonts"),
        tr("opt.spelling"),
        tr("opt.quick_correct"),
    ];
    tabbed(ui, "text", &labels, |ui, tab| match tab {
        0 => {
            off_check(ui, true, &tr("opt.show_handles_editing"));
            off_check(ui, false, &tr("opt.auto_keyboard"));
            off_check(ui, false, &tr("opt.find_font_language"));
            ui.add_space(8.0);
            grid("text_display").show(ui, |ui| {
                row_label(ui, &tr("opt.keyboard_text_increment"));
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [64.0, 22.0],
                        egui::DragValue::new(&mut app.settings.text_increment_pt)
                            .range(0.1..=100.0)
                            .max_decimals(1),
                    );
                    ui.label(tr("options.points"));
                });
                ui.end_row();
                row_label(ui, &tr("opt.default_text_units"));
                off_combo(ui, "text_units", &tr("options.points"), 100.0);
                ui.end_row();
            });
        }
        1 => {
            ui.checkbox(
                &mut app.settings.show_text_frames,
                tr("menu.text.show_text_frames"),
            );
            // A frame made from a shape shows the shape (#6381).
            ui.checkbox(&mut app.settings.frame_follows_shape, tr("options.frame_follows_shape"))
                .rich_tip(crate::ui::tips::pair("options.frame_follows_shape", "options.frame_follows_shape_tip"));
            ui.checkbox(&mut app.text_hyphenation, tr("menu.text.use_hyphenation"));
            ui.checkbox(
                &mut app.show_non_printing,
                tr("menu.text.show_non_printing"),
            );
        }
        2 => {
            grid("text_fonts").show(ui, |ui| {
                row_label(ui, &tr("options.default_font"));
                crate::ui::font_list::text_font_list(app, ui, "options_default_font", 220.0);
                ui.end_row();
                row_label(ui, &tr("options.default_size"));
                ui.add(
                    egui::DragValue::new(&mut app.text_size_pt)
                        .range(1.0..=999.0)
                        .suffix(" pt"),
                );
                ui.end_row();
            });
        }
        3 => {
            off_check(ui, true, &tr("opt.spell_as_you_type"));
            off_check(ui, false, &tr("opt.spell_uppercase"));
        }
        _ => {
            let a = &mut app.settings.autocorrect;
            ui.checkbox(&mut a.enabled, tr("autocorrect.enabled"));
            ui.add_enabled_ui(a.enabled, |ui| {
                ui.checkbox(&mut a.capitalize_sentences, tr("autocorrect.capitalize"));
                ui.checkbox(
                    &mut a.fix_two_initial_capitals,
                    tr("autocorrect.two_capitals"),
                );
                ui.checkbox(&mut a.typographic_quotes, tr("autocorrect.quotes"));
            });
        }
    });
    ui.checkbox(&mut app.settings.alt_arrows_scroll_typing, tr("options.alt_arrows_scroll_typing"))
        .rich_tip(crate::ui::tips::pair("options.alt_arrows_scroll_typing", "options.alt_arrows_scroll_typing_tip"));
}

// ----- Customization -----------------------------------------------------

/// The interface sizes the Appearance slider offers, in percent.
const UI_SIZE_RANGE: std::ops::RangeInclusive<f32> = 75.0..=250.0;

fn appearance_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(&mut app.settings.center_dialogs, tr("opt.center_dialogs"));
    heading(ui, &tr("opt.size"));
    // The size takes effect when the slider is let go or the field is
    // left, so the page does not grow under the pointer.
    let pending = ui.id().with("ui_size_pending");
    // With the sharp interface on, the size shown is the one the window
    // is drawn at: whole screen pixels per point give only some sizes
    // (100 % and 200 % on a monitor the system does not scale), and the
    // field said 150 % while the window was drawn at 100 % (#5551).
    let native = ui.ctx().native_pixels_per_point();
    let sharp = app.settings.sharp_ui;
    let current = shown_ui_size(app.settings.ui_size, sharp, native);
    let mut pct: f32 = ui.data(|d| d.get_temp(pending)).unwrap_or(current);
    let mut reset = false;
    let busy = ui
        .horizontal(|ui| {
            let slider = ui
                .scope(|ui| {
                    ui.spacing_mut().slider_width = 140.0;
                    let w = &mut ui.visuals_mut().widgets;
                    w.inactive.bg_fill = crate::theme::Tokens::slider_rail();
                    w.inactive.fg_stroke = egui::Stroke::new(1.0, Tokens::control_border());
                    ui.visuals_mut().selection.bg_fill = Tokens::ACCENT;
                    ui.add(
                        egui::Slider::new(&mut pct, UI_SIZE_RANGE)
                            .step_by(5.0)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                })
                .inner;
            let field = ui.add_sized(
                [52.0, 22.0],
                egui::DragValue::new(&mut pct)
                    .range(UI_SIZE_RANGE)
                    .speed(1.0)
                    .max_decimals(0)
                    .suffix(" %"),
            );
            reset = ui.button(tr("opt.reset_to_default")).clicked();
            slider.dragged() || field.dragged() || field.has_focus()
        })
        .inner;
    if reset {
        app.settings.ui_size = 0.0;
        ui.data_mut(|d| d.remove::<f32>(pending));
    } else if busy {
        ui.data_mut(|d| d.insert_temp(pending, pct));
    } else {
        ui.data_mut(|d| d.remove::<f32>(pending));
        if (pct - current).abs() > 0.5 {
            app.settings.ui_size = shown_ui_size(pct.round() / 100.0, sharp, native) / 100.0;
        }
    }
    note(ui, &tr("opt.ui_scale_hint"));
    let sys = crate::system_prefs::get();
    ui.checkbox(
        &mut app.settings.follow_text_size,
        crate::i18n::trf(
            "options.follow_text_size",
            &[("n", &format!("{:.0}", sys.text_scale * 100.0))],
        ),
    );
    sep(ui);
    heading(ui, &tr("opt.color"));
    grid("appearance_color").show(ui, |ui| {
        row_label(ui, &tr("options.theme"));
        let current = crate::theme::Theme::from_id(&app.settings.theme);
        egui::ComboBox::from_id_salt("ui_theme")
            .selected_text(tr(current.key()))
            .width(130.0)
            .show_ui(ui, |ui| {
                for t in crate::theme::Theme::ALL {
                    if ui.selectable_label(t == current, tr(t.key())).clicked() {
                        app.settings.theme = t.id().to_string();
                    }
                }
            });
        ui.end_row();
        row_label(ui, &tr("opt.window_border"));
        ui.add_enabled_ui(false, |ui| {
            let mut c = [0u8, 0, 0];
            rgb_button(ui, &mut c);
        });
        ui.end_row();
        row_label(ui, &tr("opt.desktop"));
        ui.horizontal(|ui| {
            rgb_button(ui, &mut app.settings.desktop_rgb);
            if ui.button(tr("options.reset")).clicked() {
                app.settings.desktop_rgb = [255, 255, 255];
            }
        });
        ui.end_row();
    });
    let on = sys.high_contrast.is_some();
    ui.checkbox(
        &mut app.settings.follow_high_contrast,
        tr(if on {
            "options.follow_high_contrast_on"
        } else {
            "options.follow_high_contrast"
        }),
    );
    ui.checkbox(&mut app.settings.ui_shadows, tr("options.ui_shadows"))
        .on_hover_text(tr("options.ui_shadows_tip"));
    ui.checkbox(&mut app.settings.colored_icons, tr("options.colored_icons"))
        .on_hover_text(tr("options.colored_icons_tip"));
}

fn color_palette_page(app: &mut App, ui: &mut Ui) {
    let p = &mut app.settings.palette;
    ui.checkbox(&mut p.auto_update_document, tr("opt.palette_auto_update"));
    ui.checkbox(&mut p.show_document, tr("options.palette_show_document"));
    heading(ui, &tr("opt.palette_options"));
    ui.horizontal(|ui| {
        ui.label(tr("opt.palette_max_rows"));
        ui.add_enabled_ui(false, |ui| {
            let mut rows = 1u32;
            ui.add_sized([50.0, 22.0], egui::DragValue::new(&mut rows));
        });
    });
    heading(ui, &tr("opt.color_swatches"));
    off_check(ui, false, &tr("opt.wide_borders"));
    off_check(ui, false, &tr("opt.large_swatches"));
    ui.checkbox(&mut p.show_no_color, tr("opt.palette_no_color"));
    heading(ui, &tr("opt.right_button"));
    ui.radio_value(
        &mut p.right_click_outline,
        false,
        tr("opt.palette_context_menu"),
    );
    ui.radio_value(
        &mut p.right_click_outline,
        true,
        tr("opt.palette_set_outline"),
    );
    ui.add_space(6.0);
    note(ui, &tr("opt.palette_hold_hint"));
}

/// Options > Customization > Commands: the menu commands found, the
/// search text, the command waiting for its keys and what the last
/// shortcut set took over.
#[derive(Debug, Clone, Default)]
pub struct ShortcutEditor {
    pub entries: Vec<crate::ui::menus::invoke::Entry>,
    pub filter: String,
    pub capture: Option<String>,
    pub note: Option<String>,
    /// The list shows one menu (its title key), the toolbox
    /// ([`TOOLBOX`]) or everything (`None`).
    pub category: Option<String>,
    /// The command picked in the list (a menu key or a tool id).
    pub selected: Option<String>,
    /// The tab beside the list: General (false) or Shortcut Keys (true).
    pub keys_tab: bool,
    /// Reset all shortcuts was pressed: the question is shown.
    pub confirm_reset_all: bool,
    /// The list scrolls to the command picked once, next frame (a bar's
    /// button clicked while the Customization pages are open).
    pub scroll_to_selected: bool,
    /// Keys pressed for a command that another command already has: the
    /// command, the keys and the names of the commands that have them,
    /// waiting for Assign Anyway or Cancel (#4974).
    pub pending: Option<(String, String, String)>,
}

/// The Commands page's category for the toolbox's tools.
pub const TOOLBOX: &str = "toolbox";
/// The commands category of the loaded VBA macros.
pub const MACROS: &str = "macros";

/// The commands category of the property bar's buttons (#5040).
pub const PROPERTY_BAR: &str = "property_bar_buttons";

/// The commands category of the controls of the bars, panels and
/// dialogs (`ui::control_commands`, owner 2026-12-15).
pub const CONTROLS: &str = "controls";

/// The user's shortcut for `id` (a menu key or a tool id).
fn user_shortcut(app: &App, id: &str) -> Option<String> {
    app.settings
        .shortcuts
        .iter()
        .find(|(k, _)| k == id)
        .map(|(_, v)| v.clone())
}

/// Give the menu command `id` the shortcut `text`. Another command of the
/// user's with it loses it; commands and tools that have it built in are
/// named in the note, since the shortcut now runs this command.
pub(crate) fn set_menu_shortcut(app: &mut App, id: &str, text: &str) {
    use crate::shortcuts::same;
    let mut others: Vec<String> = Vec::new();
    for (k, v) in &app.settings.shortcuts {
        if k != id && same(v, text) {
            others.push(menu_or_tool_name(app, k));
        }
    }
    app.settings
        .shortcuts
        .retain(|(k, v)| k == id || !same(v, text));
    for e in &app.shortcut_editor.entries {
        if e.key != id && same(&e.shortcut, text) && user_shortcut(app, &e.key).is_none() {
            others.push(command_label(e));
        }
    }
    for t in crate::tools::Tool::ALL {
        if user_shortcut(app, t.id()).is_none() && t.shortcut().is_some_and(|s| same(s, text)) {
            others.push(t.name());
        }
    }
    app.settings.shortcuts.retain(|(k, _)| k != id);
    app.settings
        .shortcuts
        .push((id.to_string(), text.to_string()));
    others.dedup();
    app.shortcut_editor.note = (!others.is_empty()).then(|| {
        trf(
            "options.shortcut_taken",
            &[("keys", text), ("others", &others.join(", "))],
        )
    });
}

/// "File > Export...": the menus a command sits in and its name.
fn command_label(e: &crate::ui::menus::invoke::Entry) -> String {
    let mut parts: Vec<String> = e.path.iter().map(|k| tr(k)).collect();
    parts.push(match crate::macros::command_name(&e.key) {
        Some((name, _)) => name,
        None => tr(&e.key),
    });
    parts
        .iter()
        .map(|p| p.trim_end_matches("...").to_string())
        .collect::<Vec<_>>()
        .join(" > ")
}

fn menu_or_tool_name(app: &App, id: &str) -> String {
    if id.starts_with(crate::ui::propbar::BAR_COMMAND) {
        return crate::ui::propbar::bar_command_name(id);
    }
    if id.starts_with(crate::ui::control_commands::PREFIX) {
        return crate::ui::control_commands::name(id);
    }
    if let Some(e) = app.shortcut_editor.entries.iter().find(|e| e.key == id) {
        return command_label(e);
    }
    crate::tools::Tool::ALL
        .iter()
        .find(|t| t.id() == id)
        .map(|t| t.name())
        .unwrap_or_else(|| id.to_string())
}

/// One row of the command list: a menu command or a toolbox tool.
#[derive(Debug, Clone)]
struct CommandItem {
    id: String,
    name: String,
    /// "File > Export" for a menu command, the toolbox for a tool.
    place: String,
    built_in: String,
    tool: Option<crate::tools::Tool>,
}

/// The rows of `category`, filtered by `filter` (lower case).
fn command_items(app: &App, category: Option<&str>, filter: &str) -> Vec<CommandItem> {
    let mut out = Vec::new();
    if category.is_none_or(|c| c != TOOLBOX) {
        for e in &app.shortcut_editor.entries {
            let top = e.path.first().map(String::as_str);
            let is_macro = e.key.starts_with("menu.macro.");
            match category {
                Some(MACROS) if !is_macro => continue,
                Some(c) if c != MACROS && top != Some(c) => continue,
                _ => {}
            }
            let label = command_label(e);
            let name = match crate::macros::command_name(&e.key) {
                Some((name, _)) => name,
                None => tr(&e.key).trim_end_matches("...").to_string(),
            };
            out.push(CommandItem {
                id: e.key.clone(),
                name,
                place: label,
                built_in: e.shortcut.clone(),
                tool: None,
            });
        }
    }
    if category.is_none_or(|c| c == CONTROLS) {
        let place = tr("command_search.place_controls");
        for key in crate::ui::control_commands::known(&app.settings.control_commands) {
            out.push(CommandItem {
                id: crate::ui::control_commands::id(&key),
                name: crate::ui::control_commands::name(&key),
                place: place.clone(),
                built_in: String::new(),
                tool: None,
            });
        }
    }
    if category.is_none_or(|c| c == PROPERTY_BAR) {
        for (id, name) in crate::ui::propbar::seen_bar_commands() {
            out.push(CommandItem {
                id,
                name,
                place: tr("options.property_bar_buttons"),
                built_in: String::new(),
                tool: None,
            });
        }
    }
    if category.is_none_or(|c| c == TOOLBOX) {
        for t in crate::tools::Tool::ALL {
            out.push(CommandItem {
                id: t.id().to_string(),
                name: t.name(),
                place: tr("menu.window.toolbar_toolbox"),
                built_in: t.shortcut().unwrap_or("").to_string(),
                tool: Some(t),
            });
        }
    }
    if !filter.is_empty() {
        out.retain(|c| {
            c.name.to_lowercase().contains(filter) || c.place.to_lowercase().contains(filter)
        });
    }
    out
}

const LIST_W: f32 = 240.0;
const LIST_H: f32 = 330.0;
const ROW_H: f32 = 24.0;

/// The tool shortcut table that holds with `tool` (#3243 #5343): 1 Node
/// editing (the Shape tool), 2 Text editing (the Text tool), 3 Effects
/// (the interactive effect tools), 0 none (the main table alone).
pub fn shortcut_table_of(tool: crate::tools::Tool) -> u8 {
    use crate::tools::Tool;
    match tool {
        Tool::Shape => 1,
        Tool::Text => 2,
        Tool::DropShadow
        | Tool::InnerShadow
        | Tool::Contour
        | Tool::Blend
        | Tool::Distort
        | Tool::Envelope
        | Tool::Extrude
        | Tool::BlockShadow
        | Tool::Transparency
        | Tool::UniformTransparency => 3,
        _ => 0,
    }
}

/// Options > Customization > Commands: a category and a search above the
/// list of commands (with their pictures); beside it the picked
/// command's General and Shortcut Keys tabs.
fn commands_page(app: &mut App, ui: &mut Ui) {
    if app.shortcut_editor.entries.is_empty() {
        let ctx = ui.ctx().clone();
        app.shortcut_editor.entries = crate::ui::menus::commands(app, &ctx);
    }
    let category_name = |c: Option<&str>| match c {
        None => tr("options.all_commands"),
        Some(TOOLBOX) => tr("menu.window.toolbar_toolbox"),
        Some(PROPERTY_BAR) => tr("options.property_bar_buttons"),
        Some(CONTROLS) => tr("command_search.place_controls"),
        Some(MACROS) => tr("options.macros_category"),
        Some(k) => tr(k),
    };
    ui.horizontal(|ui| {
        let current = app.shortcut_editor.category.clone();
        egui::ComboBox::from_id_salt("command_category")
            .selected_text(category_name(current.as_deref()))
            .width(LIST_W - 8.0)
            .show_ui(ui, |ui| {
                let mut pick = current.clone();
                ui.selectable_value(&mut pick, None, category_name(None));
                for k in crate::ui::menus::menu_titles() {
                    ui.selectable_value(&mut pick, Some(k.to_string()), category_name(Some(k)));
                }
                ui.selectable_value(
                    &mut pick,
                    Some(TOOLBOX.to_string()),
                    category_name(Some(TOOLBOX)),
                );
                ui.selectable_value(
                    &mut pick,
                    Some(MACROS.to_string()),
                    category_name(Some(MACROS)),
                );
                ui.selectable_value(
                    &mut pick,
                    Some(PROPERTY_BAR.to_string()),
                    category_name(Some(PROPERTY_BAR)),
                );
                ui.selectable_value(
                    &mut pick,
                    Some(CONTROLS.to_string()),
                    category_name(Some(CONTROLS)),
                );
                app.shortcut_editor.category = pick;
            });
        ui.add_space(12.0);
        ui.label(tr("options.find_command"));
        ui.add(egui::TextEdit::singleline(&mut app.shortcut_editor.filter).desired_width(180.0));
    });
    ui.add_space(4.0);
    // A direct pick replaces both searches, including a pending key press.
    if app.shortcut_editor.scroll_to_selected {
        ui.ctx()
            .data_mut(|d| d.remove::<(bool, String)>(egui::Id::new("options_find_shortcut")));
    }
    find_by_shortcut(app, ui);
    ui.add_space(4.0);
    let filter = app.shortcut_editor.filter.trim().to_lowercase();
    let items = command_items(app, app.shortcut_editor.category.as_deref(), &filter);
    let reveal = std::mem::take(&mut app.shortcut_editor.scroll_to_selected);
    let selected = app
        .shortcut_editor
        .selected
        .as_ref()
        .and_then(|id| items.iter().position(|c| &c.id == id));
    if selected.is_none() {
        // An unassignable control must never point at the first unrelated row.
        app.shortcut_editor.selected = if reveal {
            None
        } else {
            items.first().map(|c| c.id.clone())
        };
    }
    ui.horizontal_top(|ui| {
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, Tokens::control_border()))
            .fill(crate::theme::Tokens::field())
            .show(ui, |ui| {
                ui.set_width(LIST_W);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut list = egui::ScrollArea::vertical();
                    if let Some(i) = selected.filter(|_| reveal) {
                        let offset = (i as f32 + 0.5) * ROW_H - LIST_H / 2.0;
                        list = list.vertical_scroll_offset(
                            offset.clamp(0.0, (items.len() as f32 * ROW_H - LIST_H).max(0.0)),
                        );
                    }
                    list.id_salt("command_list")
                        .auto_shrink([false, false])
                        .max_height(LIST_H)
                        .min_scrolled_height(LIST_H)
                        .show_rows(ui, ROW_H, items.len(), |ui, rows| {
                            for i in rows {
                                if let Some(c) = items.get(i) {
                                    command_list_row(app, ui, c);
                                }
                            }
                        });
                });
            });
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width());
            let selected = app
                .shortcut_editor
                .selected
                .as_ref()
                .and_then(|s| items.iter().find(|c| &c.id == s))
                .cloned();
            ui.horizontal(|ui| {
                let keys = &mut app.shortcut_editor.keys_tab;
                ui.selectable_value(keys, false, tr("options.general"));
                ui.selectable_value(keys, true, tr("options.shortcut_keys"));
            });
            ui.separator();
            match selected {
                None => {
                    ui.label(
                        egui::RichText::new(tr("options.no_command")).color(Tokens::text_dim()),
                    );
                }
                Some(c) if !app.shortcut_editor.keys_tab => command_general(app, ui, &c),
                Some(c) => command_keys(app, ui, &c),
            }
        });
    });
    ui.add_space(6.0);
    shortcut_files(app, ui);
}

/// Export the shortcut keys (a `.cdkeys` file CD Draw reads back, or a
/// list to read as text or PDF, of the user's own keys or of all) and
/// import a `.cdkeys` file in place of the user's keys.
fn shortcut_files(app: &mut App, ui: &mut Ui) {
    use crate::shortcuts_file::{self as sf, ShortcutFile};
    let only_id = egui::Id::new("options_export_only_mine");
    let mut only_mine: bool = ui.ctx().data(|d| d.get_temp(only_id)).unwrap_or(true);
    ui.horizontal(|ui| {
        ui.menu_button(tr("options.export_shortcuts"), |ui| {
            if ui.button(tr("options.export_shortcuts_cdkeys")).clicked() {
                ui.close();
                crate::files::Dialog::new()
                    .add_filter(tr("options.shortcuts_file"), &[sf::EXTENSION])
                    .set_file_name(format!("{}.{}", tr("options.shortcuts_file_name"), sf::EXTENSION))
                    .set_title(tr("options.export_shortcuts"))
                    .save_file(app, |app, path| {
                        let text = ShortcutFile::of(&app.settings).to_text();
                        app.shortcut_editor.note = Some(match crate::files::write(&path, text) {
                            Ok(()) => trf(
                                "options.shortcuts_exported",
                                &[("path", &path.display().to_string())],
                            ),
                            Err(e) => e.to_string(),
                        });
                    });
            }
            for (key, ext, pdf) in [
                ("options.export_shortcuts_txt", "txt", false),
                ("options.export_shortcuts_pdf", "pdf", true),
            ] {
                if ui.button(tr(key)).clicked() {
                    ui.close();
                    crate::files::Dialog::new()
                        .add_filter(ext.to_uppercase(), &[ext])
                        .set_file_name(format!("{}.{ext}", tr("options.shortcuts_file_name")))
                        .set_title(tr("options.export_shortcuts"))
                        .save_file(app, move |app, path| {
                            let lines = shortcut_report(app, only_mine);
                            let bytes = if pdf {
                                sf::report_pdf(&lines)
                            } else {
                                sf::report_text(&lines).into_bytes()
                            };
                            app.shortcut_editor.note =
                                Some(match crate::files::write(&path, bytes) {
                                    Ok(()) => trf(
                                        "options.shortcuts_exported",
                                        &[("path", &path.display().to_string())],
                                    ),
                                    Err(e) => e.to_string(),
                                });
                        });
                }
            }
        })
        .response
        .rich_tip(tr("options.export_shortcuts_tip"));
        ui.checkbox(&mut only_mine, tr("options.export_only_mine"))
            .rich_tip(tr("options.export_only_mine_tip"));
        ui.add_space(8.0);
        if ui
            .button(tr("options.import_shortcuts"))
            .rich_tip(tr("options.import_shortcuts_tip"))
            .clicked()
        {
            crate::files::Dialog::new()
                .add_filter(tr("options.shortcuts_file"), &[sf::EXTENSION, "json"])
                .set_title(tr("options.import_shortcuts"))
                .pick_file(app, |app, path| {
                    let read = crate::files::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|t| ShortcutFile::parse(&t));
                    app.shortcut_editor.note = Some(match read {
                        Ok(f) => {
                            let n = f.count();
                            f.apply(&mut app.settings);
                            app.shortcut_editor.capture = None;
                            app.shortcut_editor.pending = None;
                            trf("options.shortcuts_imported", &[("n", &n.to_string())])
                        }
                        Err(e) => trf("options.shortcuts_import_failed", &[("error", &e)]),
                    });
                });
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(only_id, only_mine));
}

/// The list of the shortcut keys to read: every command with keys, or
/// only those the user set (`only_mine`), keys first.
fn shortcut_report(app: &App, only_mine: bool) -> Vec<String> {
    use crate::shortcuts_file::Row;
    let rows: Vec<Row> = command_items(app, None, "")
        .into_iter()
        .filter_map(|c| {
            let mine = user_shortcut(app, &c.id).is_some_and(|k| !k.is_empty());
            let keys = current_keys(app, &c).join(", ");
            (!keys.is_empty() && (mine || !only_mine)).then(|| Row {
                keys,
                name: c.name.clone(),
                place: c.place.clone(),
                mine,
            })
        })
        .collect();
    let title = if only_mine {
        tr("options.shortcuts_report_mine")
    } else {
        tr("options.shortcuts_report_all")
    };
    let mut lines = crate::shortcuts_file::report_lines(
        &format!("CD Draw: {title}"),
        &tr("options.shortcuts_report_mine_note"),
        &rows,
    );
    if rows.is_empty() {
        lines.push(tr("options.shortcuts_report_none"));
    }
    lines
}

/// Find a shortcut: press keys and see every command (menus, tools,
/// macros) they run, each a click away on the Shortcut Keys tab.
fn find_by_shortcut(app: &mut App, ui: &mut Ui) {
    let id = egui::Id::new("options_find_shortcut");
    let (mut listening, mut keys): (bool, String) =
        ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    if listening {
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !crate::shortcuts::is_modifier(*key) => Some((*key, *modifiers)),
                _ => None,
            })
        });
        if let Some((key, mods)) = pressed {
            listening = false;
            if !(key == egui::Key::Escape && mods.is_none()) {
                keys = crate::shortcuts::format(mods, key);
            }
            // The press is the search's, not the dialog's (Escape) nor a
            // command's.
            ui.input_mut(|i| i.consume_key(mods, key));
        }
    }
    ui.horizontal(|ui| {
        ui.add_sized(
            [LIST_W, 22.0],
            egui::Label::new(egui::RichText::new(tr("options.click_tool")).small()).truncate(),
        )
        .on_hover_text(tr("options.click_tool"));
        ui.label(tr("options.find_shortcut"));
        let text = if listening {
            tr("options.press_keys")
        } else if keys.is_empty() {
            tr("options.find_shortcut_click")
        } else {
            keys.clone()
        };
        let button = ui
            .add_sized([150.0, 22.0], egui::Button::new(text).selected(listening))
            .on_hover_text(tr("options.find_shortcut_tip"));
        if button.clicked() {
            listening = !listening;
            if listening {
                app.shortcut_editor.capture = None;
                ui.ctx().memory_mut(|m| m.stop_text_input());
            }
            button.surrender_focus();
        }
        if !keys.is_empty() && !listening && ui.small_button("×").clicked() {
            keys.clear();
        }
    });
    if !keys.is_empty() && !listening {
        let users: Vec<CommandItem> = command_items(app, None, "")
            .into_iter()
            .filter(|c| {
                current_keys(app, c).iter().any(|k| {
                    k.split(", ")
                        .any(|one| crate::shortcuts::same(one.trim(), &keys))
                })
            })
            .collect();
        ui.horizontal(|ui| {
            ui.add_space(LIST_W + 12.0);
            ui.vertical(|ui| {
                if users.is_empty() {
                    ui.label(
                        egui::RichText::new(trf("options.find_shortcut_free", &[("keys", &keys)]))
                            .color(Tokens::text_dim()),
                    );
                }
                for c in &users {
                    let line = format!("{keys}:  {}   ({})", c.name, c.place);
                    if ui
                        .link(line)
                        .on_hover_text(tr("options.find_shortcut_open"))
                        .clicked()
                    {
                        select_command(app, &c.id);
                    }
                }
            });
        });
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, (listening, keys)));
}

/// One row of the list: the command's picture and name.
fn command_list_row(app: &mut App, ui: &mut Ui, c: &CommandItem) {
    let (row, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ROW_H),
        egui::Sense::click(),
    );
    let on = app.shortcut_editor.selected.as_deref() == Some(c.id.as_str());
    if on {
        #[cfg(test)]
        if ui.is_rect_visible(row) {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::new("visible_command"), c.id.clone()));
        }
        ui.painter()
            .rect_filled(row, 0.0, crate::theme::Tokens::selected_row());
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(row, 0.0, crate::theme::Tokens::hovered_row());
    }
    let icon = egui::Rect::from_center_size(
        egui::pos2(row.left() + 14.0, row.center().y),
        egui::vec2(16.0, 16.0),
    );
    match c.tool {
        Some(t) => crate::ui::icons::draw(ui.painter(), icon, t, Tokens::icon()),
        None => {
            crate::ui::menus::draw_menu_picture(ui.painter(), icon, &c.id, Tokens::icon());
        }
    }
    let galley = ui.painter().layout_no_wrap(
        c.name.clone(),
        egui::FontId::proportional(13.0),
        Tokens::text(),
    );
    ui.painter().with_clip_rect(row).galley(
        egui::pos2(row.left() + 30.0, row.center().y - galley.size().y / 2.0),
        galley,
        Tokens::text(),
    );
    let resp = resp.on_hover_text(&c.place);
    if resp.clicked() {
        app.shortcut_editor.selected = Some(c.id.clone());
        app.shortcut_editor.capture = None;
        app.shortcut_editor.note = None;
    }
}

/// General: the command's name, where it is and its keys.
fn command_general(app: &App, ui: &mut Ui, c: &CommandItem) {
    grid("command_general").show(ui, |ui| {
        row_label(ui, &tr("options.command_name"));
        ui.add(egui::Label::new(egui::RichText::new(&c.name).strong()).wrap());
        ui.end_row();
        row_label(ui, &tr("options.available_on"));
        ui.add(egui::Label::new(&c.place).wrap());
        ui.end_row();
        row_label(ui, &format!("{}:", tr("options.shortcut_keys")));
        let keys = current_keys(app, c);
        ui.label(if keys.is_empty() {
            "-".to_string()
        } else {
            keys.join(", ")
        });
        ui.end_row();
    });
}

/// The keys that run `c` now: the user's, else the built-in ones. The
/// user's may be empty: the command's shortcut was removed.
fn current_keys(app: &App, c: &CommandItem) -> Vec<String> {
    match user_shortcut(app, &c.id) {
        Some(k) if k.is_empty() => Vec::new(),
        Some(k) => vec![k],
        None if !c.built_in.is_empty() => vec![c.built_in.clone()],
        None => Vec::new(),
    }
}

/// Shortcut Keys: the key waiting for a press, the current keys with
/// Delete, and Reset All.
fn command_keys(app: &mut App, ui: &mut Ui, c: &CommandItem) {
    // Plain Space as a shortcut (D#5056, off at first): it then runs
    // its command instead of switching to the Pick tool.
    ui.checkbox(&mut app.settings.space_shortcut, tr("options.space_shortcut"))
        .rich_tip(crate::ui::tips::pair(
            "options.space_shortcut",
            "options.space_shortcut_tip",
        ));
    ui.label(tr("options.new_shortcut"));
    let capturing = app.shortcut_editor.capture.as_deref() == Some(c.id.as_str());
    let text = if capturing {
        tr("options.press_keys")
    } else {
        tr("options.set_shortcut")
    };
    let button = ui
        .add_sized([200.0, 24.0], egui::Button::new(text).selected(capturing))
        .on_hover_text(tr("options.set_shortcut_hint"));
    if button.clicked() {
        app.shortcut_editor.capture = (!capturing).then(|| c.id.clone());
        app.shortcut_editor.note = None;
        app.shortcut_editor.pending = None;
        // The keys pressed next are the shortcut, not typing or a press
        // of this button.
        ui.ctx().memory_mut(|m| m.stop_text_input());
        button.surrender_focus();
    }
    ui.add_space(6.0);
    ui.label(tr("options.current_shortcuts"));
    let custom = user_shortcut(app, &c.id);
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0, Tokens::control_border()))
        .fill(crate::theme::Tokens::field())
        .inner_margin(4)
        .show(ui, |ui| {
            ui.set_width(260.0);
            ui.set_min_height(70.0);
            match &custom {
                // Removed: no keys.
                Some(k) if k.is_empty() => {}
                Some(k) => {
                    ui.label(k);
                }
                None if !c.built_in.is_empty() => {
                    ui.label(format!("{}  ({})", c.built_in, tr("options.built_in")));
                }
                None => {}
            }
        });
    let has_keys = !current_keys(app, c).is_empty();
    ui.horizontal(|ui| {
        if ui
            .add_enabled(has_keys, egui::Button::new(tr("options.delete")))
            .on_hover_text(tr("options.clear_shortcut"))
            .clicked()
        {
            remove_shortcut(app, c);
        }
        // The commands of the category shown; with every command shown,
        // the same as resetting all, so it asks first.
        if ui.button(tr("options.reset_shortcuts")).clicked() {
            match app.shortcut_editor.category.clone() {
                Some(category) => reset_category_shortcuts(app, &category),
                None => app.shortcut_editor.confirm_reset_all = true,
            }
        }
    });
    if ui.button(tr("options.reset_all_shortcuts")).clicked() {
        app.shortcut_editor.confirm_reset_all = true;
    }
    if app.shortcut_editor.confirm_reset_all {
        ui.label(tr("options.reset_all_shortcuts_question"));
        ui.horizontal(|ui| {
            if ui.button(tr("dialog.reset")).clicked() {
                app.settings.shortcuts.clear();
                app.shortcut_editor.note = None;
                app.shortcut_editor.capture = None;
                app.shortcut_editor.confirm_reset_all = false;
            }
            if ui.button(tr("dialog.cancel")).clicked() {
                app.shortcut_editor.confirm_reset_all = false;
            }
        });
    }
    // Keys another command has wait for an answer (#4974).
    if let Some((id, keys, others)) = app.shortcut_editor.pending.clone() {
        let label = crate::shortcuts::display(keys.clone());
        ui.label(
            egui::RichText::new(trf(
                "options.shortcut_in_use",
                &[("keys", &label), ("others", &others)],
            ))
            .color(Tokens::ACCENT),
        );
        ui.horizontal(|ui| {
            if ui
                .ibutton("options.assign_anyway")
                .rich_tip(tr("options.assign_anyway_tip"))
                .clicked()
            {
                app.shortcut_editor.pending = None;
                set_menu_shortcut(app, &id, &keys);
            }
            if ui
                .button(tr("dialog.cancel"))
                .rich_tip(crate::ui::tips::keyed("dialog.cancel"))
                .clicked()
            {
                app.shortcut_editor.pending = None;
            }
        });
    }
    // What the last shortcut set took over.
    if let Some(note) = &app.shortcut_editor.note {
        ui.label(egui::RichText::new(note).color(Tokens::ACCENT));
    }
}

/// Leave `c` without a shortcut: the user's goes, and a built-in one is
/// overridden by an empty shortcut, so its keys no longer run it.
fn remove_shortcut(app: &mut App, c: &CommandItem) {
    app.settings.shortcuts.retain(|(k, _)| k != &c.id);
    if !c.built_in.is_empty() {
        app.settings.shortcuts.push((c.id.clone(), String::new()));
    }
    app.shortcut_editor.note = None;
}

/// Reset to defaults on the Commands page: the shortcuts of the commands
/// in `category` (a menu's title key, the toolbox or the macros) only.
fn reset_category_shortcuts(app: &mut App, category: &str) {
    let ids: Vec<String> = command_items(app, Some(category), "")
        .into_iter()
        .map(|c| c.id)
        .collect();
    app.settings.shortcuts.retain(|(k, _)| !ids.contains(k));
    app.shortcut_editor.note = None;
    app.shortcut_editor.capture = None;
}

fn command_bars_page(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(tr("opt.global_button_size"));
        let mut size = app.settings.button_size;
        if combo(
            ui,
            "global_button_size",
            &mut size,
            &crate::settings::ButtonSize::ALL,
            |v| tr(v.key()),
            90.0,
        ) {
            app.settings.button_size = size;
        }
    });
    ui.add_space(6.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(185.0);
            egui::Frame::new()
                .stroke(egui::Stroke::new(1.0, Tokens::control_border()))
                .fill(crate::theme::Tokens::field())
                .inner_margin(4)
                .show(ui, |ui| {
                    ui.set_width(175.0);
                    ui.set_min_height(300.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    // The menu bar is always there.
                    ui.add_enabled(
                        false,
                        egui::Checkbox::new(&mut true, tr("menu.window.toolbar_menu_bar")),
                    );
                    let palette = &mut app.settings.palette.show_palette;
                    for (flag, key) in [
                        (&mut app.show_status_bar, "menu.window.toolbar_status_bar"),
                        (
                            &mut app.show_standard_toolbar,
                            "menu.window.toolbar_standard",
                        ),
                        (&mut app.show_zoom_toolbar, "menu.window.toolbar_zoom"),
                        (
                            &mut app.show_property_bar,
                            "menu.window.toolbar_property_bar",
                        ),
                        (&mut app.show_toolbox, "menu.window.toolbar_toolbox"),
                        (&mut app.show_text_toolbar, "menu.window.toolbar_text"),
                        (
                            &mut app.show_transform_toolbar,
                            "menu.window.toolbar_transform",
                        ),
                        (palette, "bars.palette"),
                        (
                            &mut app.settings.title_search,
                            crate::ui::title_strip::MENU_KEY,
                        ),
                        (&mut app.settings.search_field, "menu.window.search_field"),
                    ] {
                        ui.checkbox(flag, tr(key));
                    }
                });
            ui.horizontal(|ui| {
                off_button(ui, &tr("opt.new"));
                if ui
                    .add(egui::Button::new(tr("options.reset")).min_size(egui::vec2(96.0, 22.0)))
                    .clicked()
                {
                    app.reset_command_bars();
                }
            });
        });
        ui.add_space(14.0);
        ui.vertical(|ui| {
            heading(ui, &tr("opt.button_properties"));
            grid("button_props").show(ui, |ui| {
                row_label(ui, &tr("opt.button_size"));
                let mut size = app
                    .settings
                    .toolbox_button_size
                    .unwrap_or(app.settings.button_size);
                if combo(
                    ui,
                    "toolbox_button_size",
                    &mut size,
                    &crate::settings::ButtonSize::ALL,
                    |v| tr(v.key()),
                    100.0,
                ) {
                    app.settings.toolbox_button_size = Some(size);
                }
                ui.end_row();
                row_label(ui, &tr("opt.button_style"));
                off_combo(ui, "button_style", &tr("opt.style_default"), 130.0);
                ui.end_row();
            });
            heading(ui, &tr("opt.toolbar_properties"));
            off_check(ui, true, &tr("opt.title_when_floating"));
            ui.checkbox(&mut app.settings.bars.locked, tr("opt.lock_toolbars"));
            ui.checkbox(
                &mut app.settings.show_outline_flyout,
                tr("options.show_outline_flyout"),
            );
            heading(ui, &tr("opt.menu_bar_mode"));
            off_radio(ui, true, &tr("opt.menu_mode_normal"));
            off_radio(ui, false, &tr("opt.menu_mode_file"));
        });
    });
}

// ----- Tools -------------------------------------------------------------

fn pick_page(app: &mut App, ui: &mut Ui) {
    ui.checkbox(
        &mut app.settings.crosshair_cursor,
        tr("opt.crosshair_cursor"),
    );
    ui.checkbox(
        &mut app.settings.treat_all_filled,
        tr("opt.treat_all_filled"),
    );
    ui.checkbox(
        &mut app.settings.text_on_letters,
        tr("options.text_on_letters"),
    )
    .rich_tip(crate::ui::tips::keyed("options.text_on_letters"));
    ui.checkbox(
        &mut app.settings.marquee_touching,
        tr("options.marquee_touching"),
    )
    .on_hover_text(tr("options.marquee_touching_tip"));
    ui.add_space(8.0);
    ui.label(tr("opt.ctrl_shift_keys"));
    off_radio(ui, true, &tr("opt.keys_traditional"));
    ui.indent("keys_trad", |ui| note(ui, &tr("opt.keys_traditional_hint")));
    off_radio(ui, false, &tr("opt.keys_windows"));
    ui.indent("keys_win", |ui| note(ui, &tr("opt.keys_windows_hint")));
}

fn zoom_pan_page(app: &mut App, ui: &mut Ui) {
    heading(ui, &tr("opt.zoom_tool"));
    ui.label(tr("opt.right_button_action"));
    ui.radio_value(
        &mut app.settings.zoom_right_click_out,
        true,
        tr("opt.zoom_out"),
    );
    ui.radio_value(
        &mut app.settings.zoom_right_click_out,
        false,
        tr("opt.context_menu"),
    );
    ui.add_space(4.0);
    off_check(ui, false, &tr("opt.zoom_relative_1_1"));
    off_check(ui, true, &tr("opt.center_mouse_wheel_zoom"));
    sep(ui);
    // The zoom rate, typed freely (the same settings as Display >
    // Navigation).
    heading(ui, &tr("opt.zoom_rate_title"));
    grid("zoom_rate").show(ui, |ui| {
        row_label(ui, &tr("options.wheel_zoom_step"));
        wheel_zoom_rate(app, ui);
        ui.end_row();
        row_label(ui, &tr("options.key_zoom_fixed"));
        key_zoom_rate(app, ui);
        ui.end_row();
    });
    sep(ui);
    heading(ui, &tr("opt.pan_tool"));
    ui.label(tr("opt.right_button_action"));
    off_radio(ui, true, &tr("opt.pan_reduce"));
    off_radio(ui, false, &tr("opt.context_menu"));
    sep(ui);
    let open_id = ui.id().with("calibrate_open");
    let mut open: bool = ui.data(|d| d.get_temp(open_id)).unwrap_or(false);
    if ui.button(tr("opt.calibrate_zoom")).clicked() {
        open = !open;
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    note(ui, &tr("opt.calibrate_zoom_hint"));
    if open {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("options.screen_resolution"));
            let mut ppi = crate::settings::screen_ppi(&app.settings);
            if ui
                .add_sized(
                    [70.0, 22.0],
                    egui::DragValue::new(&mut ppi)
                        .range(48.0..=400.0)
                        .speed(0.1)
                        .max_decimals(1),
                )
                .changed()
            {
                app.settings.screen_ppi = ppi;
            }
            ui.label(tr("options.points_per_inch"));
            if ui.button(tr("options.reset")).clicked() {
                app.settings.screen_ppi = 96.0;
            }
        });
        note(ui, &tr("options.calibrate_help"));
        calibration_rulers(ui, crate::settings::screen_points_per_inch(&app.settings));
    }
}

fn rectangle_page(app: &mut App, ui: &mut Ui) {
    use tracedraw_core::{CornerKind, Corners};
    let mut c = app.rect_corners;
    let u = app.units;
    ui.horizontal(|ui| {
        for (kind, key) in [
            (CornerKind::Round, "toolbar.corner_round"),
            (CornerKind::Scallop, "toolbar.corner_scallop"),
            (CornerKind::Chamfer, "toolbar.corner_chamfer"),
        ] {
            let (r, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
            if c.kind == kind {
                ui.painter().rect_filled(r, 2.0, Tokens::ACCENT);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 2.0, Tokens::hovered_row());
            }
            corner_glyph(
                ui.painter(),
                r.shrink(5.0),
                kind,
                if c.kind == kind {
                    egui::Color32::WHITE
                } else {
                    Tokens::icon()
                },
            );
            if resp.on_hover_text(tr(key)).clicked() {
                c.kind = kind;
            }
        }
    });
    ui.add_space(4.0);
    ui.label(tr("opt.corners"));
    let together = app.corners_together;
    let mut lock = together;
    egui::Grid::new("rect_corners_grid")
        .num_columns(5)
        .spacing([6.0, 6.0])
        .show(ui, |ui| {
            for (row, pair) in [
                [Corners::TOP_LEFT, Corners::TOP_RIGHT],
                [Corners::BOTTOM_LEFT, Corners::BOTTOM_RIGHT],
            ]
            .into_iter()
            .enumerate()
            {
                for (col, i) in pair.into_iter().enumerate() {
                    if col == 1 {
                        if row == 0 {
                            let (r, resp) = ui
                                .allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                            if lock {
                                ui.painter().rect_filled(r, 2.0, Tokens::ACCENT);
                            } else if resp.hovered() {
                                ui.painter().rect_filled(r, 2.0, Tokens::hovered_row());
                            }
                            lock_glyph(
                                ui.painter(),
                                r.center(),
                                lock,
                                if lock {
                                    egui::Color32::WHITE
                                } else {
                                    Tokens::icon()
                                },
                            );
                            if resp.on_hover_text(tr("toolbar.corners_together")).clicked() {
                                lock = !lock;
                            }
                        } else {
                            ui.label("");
                        }
                    }
                    let mut v = u.world_from_mm(c.radii[i]);
                    if ui
                        .add_sized(
                            [76.0, 22.0],
                            egui::DragValue::new(&mut v)
                                .range(0.0..=10_000.0)
                                .speed(0.1)
                                .max_decimals(1)
                                .suffix(format!(" {}", u.short())),
                        )
                        .changed()
                    {
                        let v = u.world_to_mm(v).max(0.0);
                        if together {
                            c.radii = [v; 4];
                        } else {
                            c.radii[i] = v;
                        }
                    }
                }
                ui.end_row();
            }
        });
    app.corners_together = lock;
    let mut relative = !c.fixed;
    if ui
        .checkbox(&mut relative, tr("opt.scale_corners"))
        .changed()
    {
        c.fixed = !relative;
    }
    app.rect_corners = c;
}

fn ellipse_page(app: &mut App, ui: &mut Ui) {
    let mut kind = match app.ellipse_arc {
        None => 0,
        Some(a) if a.pie => 1,
        Some(_) => 2,
    };
    let before = kind;
    ui.horizontal_top(|ui| {
        ui.label(tr("opt.type"));
        ui.vertical(|ui| {
            ui.radio_value(&mut kind, 0, tr("options.ellipse"));
            ui.radio_value(&mut kind, 1, tr("options.pie"));
            ui.radio_value(&mut kind, 2, tr("options.arc"));
        });
    });
    let mut arc = app.ellipse_arc.unwrap_or(tracedraw_core::EllipseArc {
        start_deg: 90.0,
        end_deg: 90.0,
        pie: true,
        inner: 0.0,
    });
    if kind != before {
        app.ellipse_arc = match kind {
            0 => None,
            k => {
                arc.pie = k == 1;
                Some(arc)
            }
        };
    }
    ui.add_space(6.0);
    let on = app.ellipse_arc.is_some();
    let mut a = app.ellipse_arc.unwrap_or(arc);
    ui.add_enabled_ui(on, |ui| {
        grid("arc").show(ui, |ui| {
            row_label(ui, &tr("opt.starting_angle"));
            ui.horizontal(|ui| {
                ui.add_sized(
                    [64.0, 22.0],
                    egui::DragValue::new(&mut a.start_deg)
                        .range(-360.0..=360.0)
                        .max_decimals(1),
                );
                ui.label(tr("options.degrees"));
            });
            ui.end_row();
            row_label(ui, &tr("opt.ending_angle"));
            ui.horizontal(|ui| {
                ui.add_sized(
                    [64.0, 22.0],
                    egui::DragValue::new(&mut a.end_deg)
                        .range(-360.0..=360.0)
                        .max_decimals(1),
                );
                ui.label(tr("options.degrees"));
            });
            ui.end_row();
        });
    });
    if on {
        app.ellipse_arc = Some(a);
    }
    ui.add_space(6.0);
    ui.horizontal_top(|ui| {
        ui.label(tr("opt.direction"));
        ui.vertical(|ui| {
            off_radio(ui, false, &tr("opt.clockwise"));
            off_radio(ui, true, &tr("opt.counterclockwise"));
        });
    });
}

fn spiral_page(app: &mut App, ui: &mut Ui) {
    ui.horizontal_top(|ui| {
        ui.label(tr("opt.type"));
        ui.vertical(|ui| {
            ui.radio_value(&mut app.spiral_logarithmic, false, tr("opt.symmetrical"));
            ui.radio_value(&mut app.spiral_logarithmic, true, tr("opt.logarithmic"));
            spiral_preview(ui, app.spiral_revolutions, app.spiral_logarithmic);
        });
    });
    grid("spiral").show(ui, |ui| {
        row_label(ui, &tr("opt.revolutions"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.spiral_revolutions).range(1..=100),
        );
        ui.end_row();
        row_label(ui, &tr("opt.expansion"));
        ui.add_enabled_ui(false, |ui| {
            let mut v = 100.0f32;
            slider(ui, egui::Slider::new(&mut v, 1.0..=100.0).integer());
        });
        ui.end_row();
    });
}

fn graph_paper_page(app: &mut App, ui: &mut Ui) {
    grid("graph").show(ui, |ui| {
        row_label(ui, &tr("opt.columns_count"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.graph_cols).range(1..=99),
        );
        ui.end_row();
        row_label(ui, &tr("opt.rows_count"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.graph_rows).range(1..=99),
        );
        ui.end_row();
    });
}

fn table_page(app: &mut App, ui: &mut Ui) {
    grid("table").show(ui, |ui| {
        row_label(ui, &tr("opt.rows"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.table_rows).range(1..=99),
        );
        ui.end_row();
        row_label(ui, &tr("opt.columns"));
        ui.add_sized(
            [64.0, 22.0],
            egui::DragValue::new(&mut app.table_cols).range(1..=99),
        );
        ui.end_row();
    });
    ui.add_space(4.0);
    let p = &mut app.settings.table;
    ui.label(tr("opt.table_tab_key"));
    ui.radio_value(&mut p.tab_inserts_tab, true, tr("opt.table_tab_inserts"));
    ui.radio_value(&mut p.tab_inserts_tab, false, tr("opt.table_tab_moves"));
    ui.horizontal(|ui| {
        ui.label(tr("opt.table_tab_order"));
        combo(
            ui,
            "table_tab_order",
            &mut p.tab_by_columns,
            &[false, true],
            |c| {
                tr(if c {
                    "opt.table_order_columns"
                } else {
                    "opt.table_order_rows"
                })
            },
            250.0,
        );
    });
}

fn curves_page(app: &mut App, ui: &mut Ui) {
    let c = &mut app.settings.curves;
    grid("curves").show(ui, |ui| {
        row_label(ui, &tr("opt.freehand_smoothing"));
        ui.horizontal(|ui| {
            let mut v = c.smoothing.min(100);
            slider(ui, egui::Slider::new(&mut v, 0..=100).show_value(false));
            ui.add_sized([52.0, 22.0], egui::DragValue::new(&mut v).range(0..=100));
            c.smoothing = v;
        });
        ui.end_row();
        for key in ["opt.corner_threshold", "opt.straight_line_threshold"] {
            row_label(ui, &tr(key));
            ui.horizontal(|ui| {
                ui.add_enabled_ui(false, |ui| {
                    let mut v = 5u32;
                    ui.add_sized([52.0, 22.0], egui::DragValue::new(&mut v));
                });
                ui.label(tr("options.pixels"));
            });
            ui.end_row();
        }
        row_label(ui, &tr("opt.auto_join"));
        ui.horizontal(|ui| {
            let mut px = if c.join_px.is_finite() {
                c.join_px
            } else {
                5.0
            };
            ui.add_sized(
                [52.0, 22.0],
                egui::DragValue::new(&mut px)
                    .range(1.0..=50.0)
                    .speed(0.2)
                    .max_decimals(0),
            );
            c.join_px = px;
            ui.label(tr("options.pixels"));
        });
        ui.end_row();
    });
    sep(ui);
    heading(ui, &tr("options.pen"));
    ui.checkbox(&mut c.pen_preview, tr("options.pen_preview"));
    ui.checkbox(
        &mut c.pen_auto_add_delete,
        tr("options.pen_auto_add_delete"),
    );
    // The 3-Point Curve by three clicks (#6287).
    ui.checkbox(&mut c.three_point_clicks, tr("options.three_point_clicks"))
        .rich_tip(crate::ui::tips::pair("options.three_point_clicks", "options.three_point_clicks_tip"));
    ui.horizontal(|ui| {
        ui.label(tr("options.constrain_key"));
        for k in crate::prefs::ConstrainKey::ALL {
            ui.radio_value(&mut c.constrain_key, k, tr(k.i18n_key()));
        }
    });
    // Shift keeps segments straight, Ctrl steps on a base line (#5774).
    ui.checkbox(&mut c.shift_straight, tr("options.shift_straight"))
        .rich_tip(crate::ui::tips::pair("options.shift_straight", "options.shift_straight_tip"));
    // Sizes and lengths typed while drawing (#6290).
    ui.checkbox(&mut app.settings.type_measures, tr("options.type_measures"))
        .rich_tip(crate::ui::tips::pair("options.type_measures", "options.type_measures_tip"));
}

/// The interface size shown as a percentage (upstream).
fn shown_ui_size(size: f32, sharp: bool, native: Option<f32>) -> f32 {
    let size = crate::ui::interface_size(size);
    let size = match native {
        Some(native) if sharp => crate::ui::sharp_zoom(size, native),
        _ => size,
    };
    (size * 100.0).round()
}

fn eraser_page(app: &mut App, ui: &mut Ui) {
    grid("eraser").show(ui, |ui| {
        row_label(ui, &tr("opt.thickness"));
        let u = app.units;
        let mut v = u.from_mm(app.eraser_width);
        if ui
            .add_sized(
                [76.0, 22.0],
                egui::DragValue::new(&mut v)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(format!(" {}", u.short())),
            )
            .changed()
        {
            app.eraser_width = u.to_mm(v).max(0.01);
        }
        ui.end_row();
    });
    off_check(ui, true, &tr("opt.eraser_reduce_nodes"));
    ui.add_space(6.0);
    ui.radio_value(&mut app.eraser_square, false, tr("options.eraser_round"));
    ui.radio_value(&mut app.eraser_square, true, tr("options.eraser_square"));
}

// ----- Global ------------------------------------------------------------

fn global_general_page(app: &mut App, ui: &mut Ui) {
    off_check(ui, false, &tr("opt.background_tasks"));
    grid("global").show(ui, |ui| {
        row_label(ui, &tr("opt.ui_language"));
        let current = crate::i18n::language();
        let name = crate::i18n::LANGUAGES
            .iter()
            .find(|(c, _)| *c == current)
            .map(|(_, n)| *n)
            .unwrap_or("English");
        egui::ComboBox::from_id_salt("opt_lang")
            .selected_text(name)
            .width(140.0)
            .show_ui(ui, |ui| {
                for (code, n) in crate::i18n::LANGUAGES {
                    if ui.selectable_label(current == code, n).clicked() {
                        crate::i18n::set_language(code);
                        app.settings.language = code.to_string();
                    }
                }
            });
        ui.end_row();
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        off_check(ui, true, &tr("opt.hardware_acceleration"));
        off_combo(ui, "gpu", &tr("opt.gpu_default"), 200.0);
    });
    ui.indent("gpu_uses", |ui| {
        off_check(ui, true, &tr("opt.gpu_display"));
        off_check(ui, true, &tr("opt.gpu_effects"));
    });
    ui.add_space(8.0);
    note(ui, &tr("options.reset_all_hint"));
    if ui.button(tr("options.reset_all")).clicked() {
        // The question replaces the options; nothing changes unless it is
        // answered Reset.
        if let Some(snapshot) = app.options_snapshot.take() {
            snapshot.restore(app);
        }
        app.dialog = crate::ui::dialogs::Dialog::ConfirmResetSettings;
    }
}

fn file_locations_page(app: &mut App, ui: &mut Ui) {
    let auto = app
        .settings
        .backup
        .auto_dir
        .clone()
        .or_else(crate::app::App::auto_backup_dir_default)
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let before = app
        .settings
        .backup
        .before_save_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| tr("opt.same_folder"));
    let settings = crate::settings::Settings::path()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let rows = [
        (tr("opt.loc_auto_backup"), auto),
        (tr("opt.loc_backup"), before),
        (tr("opt.loc_settings"), settings),
    ];
    let pick_id = ui.id().with("loc_pick");
    let mut pick: usize = ui.data(|d| d.get_temp(pick_id)).unwrap_or(0);
    let (frame, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 240.0),
        egui::Sense::hover(),
    );
    ui.painter().rect(
        frame,
        0.0,
        Tokens::field(),
        egui::Stroke::new(1.0, Tokens::control_border()),
        egui::StrokeKind::Inside,
    );
    let col = frame.left() + 210.0;
    let font = egui::FontId::proportional(12.5);
    let header = egui::Rect::from_min_size(
        frame.min + egui::vec2(1.0, 1.0),
        egui::vec2(frame.width() - 2.0, 22.0),
    );
    ui.painter()
        .rect_filled(header, 0.0, Tokens::control_fill());
    ui.painter().text(
        egui::pos2(frame.left() + 8.0, header.center().y),
        egui::Align2::LEFT_CENTER,
        tr("opt.content_type"),
        font.clone(),
        Tokens::text(),
    );
    ui.painter().text(
        egui::pos2(col + 8.0, header.center().y),
        egui::Align2::LEFT_CENTER,
        tr("opt.location"),
        font.clone(),
        Tokens::text(),
    );
    for (i, (kind, path)) in rows.iter().enumerate() {
        let row = egui::Rect::from_min_size(
            egui::pos2(frame.left() + 1.0, header.bottom() + 2.0 + i as f32 * 22.0),
            egui::vec2(frame.width() - 2.0, 21.0),
        );
        let resp = ui.interact(row, ui.id().with(("loc_row", i)), egui::Sense::click());
        if pick == i {
            ui.painter().rect_filled(row, 0.0, Tokens::selected_row());
        } else if resp.hovered() {
            ui.painter().rect_filled(row, 0.0, Tokens::hovered_row());
        }
        let clip = ui.painter().with_clip_rect(row);
        clip.with_clip_rect(egui::Rect::from_x_y_ranges(
            row.left()..=col - 4.0,
            row.y_range(),
        ))
        .text(
            egui::pos2(row.left() + 7.0, row.center().y),
            egui::Align2::LEFT_CENTER,
            kind,
            font.clone(),
            Tokens::text(),
        );
        clip.with_clip_rect(egui::Rect::from_x_y_ranges(
            col..=row.right() - 4.0,
            row.y_range(),
        ))
        .text(
            egui::pos2(col + 8.0, row.center().y),
            egui::Align2::LEFT_CENTER,
            path,
            font.clone(),
            Tokens::text(),
        );
        if resp.on_hover_text(path).clicked() {
            pick = i;
        }
    }
    ui.data_mut(|d| d.insert_temp(pick_id, pick));
    // A folder picked with Edit comes back on a later frame.
    if let Some(p) = crate::files::take_picked("options-auto-backup-folder") {
        app.settings.backup.auto_dir = Some(p);
    }
    if let Some(p) = crate::files::take_picked("options-before-save-folder") {
        app.settings.backup.before_save_dir = Some(p);
    }
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let editable = pick < 2;
            if ui
                .add_enabled(editable, egui::Button::new(tr("opt.edit")))
                .clicked()
            {
                let (place, key) = if pick == 0 {
                    (crate::files::FolderUse::AutoBackupFolder, "options-auto-backup-folder")
                } else {
                    (crate::files::FolderUse::BackupFolder, "options-before-save-folder")
                };
                if let crate::files::FolderAction::PickFolder(token) = place.action() {
                    crate::files::pick_folder_into(token, None, key);
                }
            }
            if ui
                .add_enabled(editable, egui::Button::new(tr("options.reset")))
                .clicked()
            {
                if pick == 0 {
                    app.settings.backup.auto_dir = None;
                } else {
                    app.settings.backup.before_save_dir = None;
                }
            }
        });
    });
}

// ----- Workspaces --------------------------------------------------------

fn workspace_page(app: &mut App, ui: &mut Ui) {
    crate::ui::options_pages::workspace_buttons(app, ui);
    sep(ui);
    heading(ui, &tr("options.workspace_transfer"));
    note(ui, &tr("options.workspace_transfer_hint"));
    let mut parts = app.settings.workspace_parts;
    for (on, key) in parts.flags_mut() {
        ui.checkbox(on, tr(key));
    }
    app.settings.workspace_parts = parts;
}

// ----- Document Options --------------------------------------------------

fn document_general_page(app: &mut App, ui: &mut Ui) {
    if !app.has_document() {
        return;
    }
    let mut meta = app.doc().metadata.clone();
    heading(ui, &tr("opt.preferences"));
    ui.checkbox(&mut meta.fill_open_curves, tr("opt.fill_open_curves"));
    let mut inflate = !meta.no_auto_inflate;
    if ui
        .checkbox(&mut inflate, tr("opt.auto_inflate_bitmaps"))
        .changed()
    {
        meta.no_auto_inflate = !inflate;
    }
    if meta != app.doc().metadata {
        app.run(Command::SetMetadata { metadata: meta });
    }
    grid("doc_view").show(ui, |ui| {
        row_label(ui, &tr("opt.view_mode"));
        use crate::app::ViewMode as V;
        let mut mode = app.view_mode;
        let name = |m: V| {
            tr(match m {
                V::Wireframe => "menu.view.wireframe",
                V::Normal => "menu.view.normal",
                V::Enhanced => "menu.view.enhanced",
                V::Pixels => "menu.view.pixels",
            })
        };
        if combo(
            ui,
            "doc_view_mode",
            &mut mode,
            &[V::Wireframe, V::Normal, V::Enhanced, V::Pixels],
            name,
            130.0,
        ) {
            app.view_mode = mode;
            app.wireframe = mode == V::Wireframe;
        }
        ui.end_row();
        row_label(ui, &tr("opt.page_view"));
        ui.horizontal(|ui| {
            for (multi, key) in [(false, "opt.single_page"), (true, "opt.multipage")] {
                let on = app.multipage == multi;
                let (r, resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                if on {
                    ui.painter().rect_filled(r, 2.0, Tokens::ACCENT);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 2.0, Tokens::hovered_row());
                }
                let color = if on {
                    egui::Color32::WHITE
                } else {
                    Tokens::icon()
                };
                let st = egui::Stroke::new(1.2, color);
                let page = egui::Rect::from_center_size(r.center(), egui::vec2(9.0, 12.0));
                if multi {
                    ui.painter().rect_stroke(
                        page.translate(egui::vec2(-2.0, -2.0)),
                        1.0,
                        st,
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().rect_stroke(
                        page.translate(egui::vec2(2.0, 2.0)),
                        1.0,
                        st,
                        egui::StrokeKind::Inside,
                    );
                } else {
                    ui.painter()
                        .rect_stroke(page, 1.0, st, egui::StrokeKind::Inside);
                }
                if resp.on_hover_text(tr(key)).clicked() && !on {
                    app.multipage = multi;
                    if multi {
                        app.page_sorter = false;
                    }
                    app.fit_pending = true;
                }
            }
        });
        ui.end_row();
    });
    sep(ui);
    // Ctrl+D places duplicates this far from the original.
    heading(ui, &tr("opt.duplicate_offset"));
    let u = app.units;
    let (mut dx, mut dy) = (
        u.world_from_mm(app.duplicate_offset.x),
        u.world_from_mm(app.duplicate_offset.y),
    );
    let mut changed = false;
    grid("dup").show(ui, |ui| {
        for (key, v) in [("opt.horizontal", &mut dx), ("opt.vertical", &mut dy)] {
            row_label(ui, &tr(key));
            changed |= ui
                .add_sized(
                    [80.0, 22.0],
                    egui::DragValue::new(v)
                        .speed(0.1)
                        .max_decimals(1)
                        .suffix(format!(" {}", u.short())),
                )
                .changed();
            ui.end_row();
        }
    });
    if changed {
        app.duplicate_offset =
            tracedraw_core::geometry::Vec2::new(u.world_to_mm(dx), u.world_to_mm(dy));
    }
}

fn layout_page(app: &mut App, ui: &mut Ui) {
    let s = app.page_size();
    let u = app.units;
    ui.horizontal_top(|ui| {
        grid("doc_layout").show(ui, |ui| {
            row_label(ui, &tr("options.layout"));
            off_combo(ui, "doc_layout_kind", &tr("opt.full_page"), 120.0);
            ui.end_row();
            row_label(ui, &tr("opt.width"));
            ui.label(format!("{:.0} {}", u.world_from_mm(s.width), u.short()));
            ui.end_row();
            row_label(ui, &tr("opt.height"));
            ui.label(format!("{:.0} {}", u.world_from_mm(s.height), u.short()));
            ui.end_row();
            row_label(ui, &tr("opt.description"));
            ui.label(tr("opt.one_page_per_sheet"));
            ui.end_row();
        });
        ui.add_space(16.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(160.0, 78.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 0.0, egui::Color32::WHITE);
        let ink = egui::Color32::from_gray(60);
        for i in 0..3 {
            let p = egui::Rect::from_min_size(
                r.min + egui::vec2(30.0 + i as f32 * 36.0, 24.0),
                egui::vec2(22.0, 30.0),
            );
            ui.painter().rect_stroke(
                p,
                0.0,
                egui::Stroke::new(1.0, ink),
                egui::StrokeKind::Inside,
            );
            for k in 0..4 {
                let y = p.top() + 7.0 + k as f32 * 6.0;
                ui.painter().hline(
                    p.left() + 4.0..=p.right() - 4.0,
                    y,
                    egui::Stroke::new(1.0, ink),
                );
            }
        }
    });
    sep(ui);
    off_check(ui, false, &tr("opt.facing_pages"));
    note(ui, &tr("opt.facing_pages_hint"));
    ui.horizontal(|ui| {
        ui.add_enabled(false, egui::Label::new(tr("opt.start_on")));
        off_combo(ui, "facing_start", &tr("opt.right_side"), 90.0);
    });
    sep(ui);
    let n = app.doc().pages.len();
    ui.label(trf("options.pages_count", &[("n", &n.to_string())]));
    ui.checkbox(&mut app.page_sorter, tr("menu.view.page_sorter"));
    heading(ui, &tr("options.master_layers"));
    let masters: Vec<(tracedraw_core::LayerId, String, tracedraw_core::MasterScope)> = app
        .doc()
        .master
        .iter()
        .map(|l| (l.id, l.name.clone(), l.scope))
        .collect();
    for (id, name, scope) in masters {
        ui.horizontal(|ui| {
            ui.label(&name);
            for (s, k) in [
                (tracedraw_core::MasterScope::All, "options.scope_all"),
                (tracedraw_core::MasterScope::Odd, "options.scope_odd"),
                (tracedraw_core::MasterScope::Even, "options.scope_even"),
            ] {
                if ui.selectable_label(scope == s, tr(k)).clicked() {
                    app.run(Command::SetLayerScope {
                        layer: id,
                        scope: s,
                    });
                }
            }
        });
    }
    ui.horizontal(|ui| {
        for (s, k) in [
            (tracedraw_core::MasterScope::All, "options.new_master_all"),
            (tracedraw_core::MasterScope::Odd, "options.new_master_odd"),
            (tracedraw_core::MasterScope::Even, "options.new_master_even"),
        ] {
            if ui.button(tr(k)).clicked() {
                crate::ui::objects_docker::new_master_layer(app, s);
            }
        }
    });
}

fn background_page(app: &mut App, ui: &mut Ui) {
    let page = app.page;
    let current = app.doc().page(page).ok().and_then(|p| p.background.clone());
    let was = match &current {
        None => 0,
        Some(Fill::Solid(_)) => 1,
        Some(_) => 2,
    };
    let mut kind = was;
    ui.radio_value(&mut kind, 0, tr("opt.no_background"));
    let mut rgb = match &current {
        Some(Fill::Solid(c)) => {
            let [r, g, b] = c.to_rgb8();
            [r, g, b]
        }
        _ => [255, 255, 255],
    };
    let mut color_changed = false;
    ui.horizontal(|ui| {
        ui.radio_value(&mut kind, 1, tr("opt.solid"));
        ui.add_space(20.0);
        color_changed = rgb_button(ui, &mut rgb);
    });
    let mut browse = false;
    ui.horizontal(|ui| {
        ui.radio_value(&mut kind, 2, tr("opt.bitmap"));
        ui.add_space(ui.available_width() - 100.0);
        browse = ui.button(tr("opt.browse")).clicked();
    });
    ui.horizontal(|ui| {
        ui.add_enabled(false, egui::Label::new(tr("opt.bitmap_source")));
        off_radio(ui, false, &tr("opt.linked"));
        off_radio(ui, true, &tr("opt.embedded"));
    });
    sep(ui);
    heading(ui, &tr("opt.bitmap_size"));
    off_radio(ui, true, &tr("opt.default_size"));
    off_radio(ui, false, &tr("opt.custom_size"));
    sep(ui);
    off_check(ui, true, &tr("opt.print_export_background"));
    if color_changed && kind != 1 {
        kind = 1;
    }
    match kind {
        0 => {
            if current.is_some() {
                app.run(Command::SetPageBackground {
                    page,
                    background: None,
                });
            }
        }
        1 => {
            if color_changed || !matches!(current, Some(Fill::Solid(_))) {
                let c = Color::rgb8(rgb[0], rgb[1], rgb[2]);
                app.run(Command::SetPageBackground {
                    page,
                    background: Some(Fill::Solid(c)),
                });
            }
        }
        _ => browse |= was != 2,
    }
    if browse {
        crate::files::Dialog::new()
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"],
            )
            .pick_file(app, move |app, p| app.set_page_background_image(page, &p));
    }
    // The background on screen only, as Print page background off does
    // for printing (#6582).
    ui.checkbox(
        &mut app.settings.background_not_exported,
        tr("options.background_not_exported"),
    )
    .rich_tip(crate::ui::tips::pair(
        "options.background_not_exported",
        "options.background_not_exported_tip",
    ));
}

/// The picture of a rectangle corner: rounded, scalloped or chamfered.
fn corner_glyph(
    p: &egui::Painter,
    r: egui::Rect,
    kind: tracedraw_core::CornerKind,
    color: egui::Color32,
) {
    use tracedraw_core::CornerKind;
    let st = egui::Stroke::new(1.3, color);
    let (a, b) = (r.left_bottom(), r.right_top());
    let k = r.width() * 0.5;
    let pts: Vec<egui::Pos2> = match kind {
        CornerKind::Round => (0..=8)
            .map(|i| {
                let t = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
                egui::pos2(a.x + k - k * t.cos(), b.y + k - k * t.sin())
            })
            .collect(),
        CornerKind::Scallop => (0..=8)
            .map(|i| {
                let t = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
                egui::pos2(a.x + k * t.sin(), b.y + k * t.cos())
            })
            .rev()
            .collect(),
        CornerKind::Chamfer => vec![egui::pos2(a.x, b.y + k), egui::pos2(a.x + k, b.y)],
    };
    p.line_segment([a, *pts.first().unwrap_or(&a)], st);
    p.line(pts.clone(), st);
    p.line_segment([*pts.last().unwrap_or(&b), b], st);
}

/// A padlock, shut or open.
fn lock_glyph(p: &egui::Painter, c: egui::Pos2, shut: bool, color: egui::Color32) {
    let body = egui::Rect::from_center_size(c + egui::vec2(0.0, 2.5), egui::vec2(10.0, 7.0));
    p.rect_filled(body, 1.0, color);
    let st = egui::Stroke::new(1.5, color);
    let lift = if shut { 0.0 } else { 3.0 };
    let (l, r) = (body.left() + 2.5, body.right() - 2.5);
    let top = body.top() - 4.5 - lift;
    let pts: Vec<egui::Pos2> = (0..=10)
        .map(|i| {
            let t = std::f32::consts::PI * i as f32 / 10.0;
            egui::pos2(c.x - (r - l) / 2.0 * t.cos(), top + 2.5 - 2.5 * t.sin())
        })
        .collect();
    p.line(pts, st);
    p.line_segment(
        [
            egui::pos2(l, top + 2.5),
            egui::pos2(l, body.top() - if shut { 0.0 } else { lift }),
        ],
        st,
    );
    p.line_segment([egui::pos2(r, top + 2.5), egui::pos2(r, body.top())], st);
}

/// A small picture of the spiral the tool draws.
fn spiral_preview(ui: &mut Ui, revolutions: u32, logarithmic: bool) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(58.0, 58.0), egui::Sense::hover());
    ui.painter().rect(
        r,
        0.0,
        egui::Color32::WHITE,
        egui::Stroke::new(1.0, Tokens::control_border()),
        egui::StrokeKind::Inside,
    );
    let turns = revolutions.clamp(1, 12) as f32;
    let max = r.width() * 0.42;
    let steps = (turns * 48.0) as usize;
    let pts: Vec<egui::Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = t * turns * std::f32::consts::TAU;
            let rad = if logarithmic { max * t * t } else { max * t };
            r.center() + egui::vec2(a.cos(), a.sin()) * rad
        })
        .collect();
    ui.painter()
        .line(pts, egui::Stroke::new(1.0, egui::Color32::from_gray(40)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list to read has every command with keys, or only the user's
    /// own marked with `*`; written as text and as a PDF when
    /// `TRACEDRAW_SHORTCUT_REPORT` names a folder.
    #[test]
    fn the_shortcut_list_has_every_command_with_keys_or_only_mine() {
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let mut entries = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            entries = crate::ui::menus::commands(&mut app, ui.ctx());
        });
        out.textures_delta.clear();
        app.shortcut_editor.entries = entries;
        set_menu_shortcut(&mut app, "menu.file.open", "Ctrl+Shift+O");
        let all = shortcut_report(&app, false);
        let mine = shortcut_report(&app, true);
        assert!(all.len() > 50, "{}", all.len());
        assert!(all.iter().any(|l| l.starts_with("Ctrl+S ")), "{all:?}");
        assert!(mine.iter().any(|l| l.starts_with("Ctrl+Shift+O *")), "{mine:?}");
        assert!(!mine.iter().any(|l| l.starts_with("Ctrl+S ")), "{mine:?}");
        if let Ok(dir) = std::env::var("TRACEDRAW_SHORTCUT_REPORT") {
            let dir = std::path::Path::new(&dir);
            let _ = std::fs::write(
                dir.join("atalhos.txt"),
                crate::shortcuts_file::report_text(&all),
            );
            let _ = std::fs::write(dir.join("atalhos.pdf"), crate::shortcuts_file::report_pdf(&all));
        }
    }

    #[test]
    fn command_list_filters_by_menu_toolbox_and_text() {
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let mut entries = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            entries = crate::ui::menus::commands(&mut app, ui.ctx());
        });
        out.textures_delta.clear();
        app.shortcut_editor.entries = entries;
        let all = command_items(&app, None, "");
        let file = command_items(&app, Some("menu.file"), "");
        let tools = command_items(&app, Some(TOOLBOX), "");
        assert!(file
            .iter()
            .any(|c| c.id == "menu.file.open" && c.built_in == "Ctrl+O"));
        assert!(file.iter().all(|c| c.tool.is_none()));
        assert_eq!(tools.len(), crate::tools::Tool::ALL.len());
        assert_eq!(
            all.len(),
            app.shortcut_editor.entries.len()
                + tools.len()
                + crate::ui::propbar::seen_bar_commands().len()
                + crate::ui::control_commands::known(&app.settings.control_commands).len()
        );
        let found = command_items(&app, None, "open");
        assert!(!found.is_empty() && found.len() < all.len());
        // A user's key shows instead of the built-in one.
        let open = file
            .iter()
            .find(|c| c.id == "menu.file.open")
            .cloned()
            .expect("open");
        set_menu_shortcut(&mut app, "menu.file.open", "Ctrl+Shift+O");
        assert_eq!(current_keys(&app, &open), vec!["Ctrl+Shift+O".to_string()]);
    }

    /// The app with the menu commands collected, as the Commands page has.
    fn app_with_commands() -> App {
        let mut app = App::headless();
        let ctx = egui::Context::default();
        let mut entries = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            entries = crate::ui::menus::commands(&mut app, ui.ctx());
        });
        out.textures_delta.clear();
        app.shortcut_editor.entries = entries;
        app
    }

    #[test]
    fn a_built_in_shortcut_can_be_removed() {
        let mut app = app_with_commands();
        let file = command_items(&app, Some("menu.file"), "");
        let open = file
            .iter()
            .find(|c| c.id == "menu.file.open")
            .cloned()
            .expect("open");
        assert_eq!(current_keys(&app, &open), vec!["Ctrl+O".to_string()]);
        // Delete on a built-in shortcut: an empty one overrides it.
        remove_shortcut(&mut app, &open);
        assert!(current_keys(&app, &open).is_empty());
        assert!(app
            .settings
            .shortcuts
            .contains(&("menu.file.open".to_string(), String::new())));
        // A user's own key on a command with none built in just goes.
        let tool = command_items(&app, Some(TOOLBOX), "")
            .into_iter()
            .find(|c| c.built_in.is_empty())
            .expect("a tool without a built-in key");
        set_menu_shortcut(&mut app, &tool.id, "Alt+Shift+K");
        assert_eq!(current_keys(&app, &tool), vec!["Alt+Shift+K".to_string()]);
        remove_shortcut(&mut app, &tool);
        assert!(current_keys(&app, &tool).is_empty());
        assert!(!app.settings.shortcuts.iter().any(|(k, _)| k == &tool.id));
    }

    #[test]
    fn reset_to_defaults_touches_the_category_shown_only() {
        let mut app = app_with_commands();
        set_menu_shortcut(&mut app, "menu.file.open", "Ctrl+Shift+O");
        set_menu_shortcut(&mut app, "rectangle", "Alt+R");
        reset_category_shortcuts(&mut app, TOOLBOX);
        // The tool's key went, the menu command's stayed.
        assert_eq!(
            app.settings.shortcuts,
            vec![("menu.file.open".to_string(), "Ctrl+Shift+O".to_string())]
        );
        reset_category_shortcuts(&mut app, "menu.file");
        assert!(app.settings.shortcuts.is_empty());
    }

    #[test]
    fn customization_pages_center_dialogs_and_reset_bars() {
        use OptionsPage::*;
        assert_eq!(
            OptionsSet::Customization.pages(),
            &[Appearance, CommandBars, Commands, ColorPalette]
        );
        let mut app = App::headless();
        assert!(!app.settings.center_dialogs);
        // Dialogs follow the setting given for the frame.
        let ctx = egui::Context::default();
        assert!(!crate::ui::chrome::center_dialogs(&ctx));
        crate::ui::chrome::set_center_dialogs(&ctx, true);
        assert!(crate::ui::chrome::center_dialogs(&ctx));
        // Reset brings back the bars of a new installation.
        app.show_toolbox = false;
        app.show_zoom_toolbar = true;
        app.settings.palette.show_palette = false;
        app.settings.bars.locked = true;
        app.reset_command_bars();
        assert!(app.show_toolbox && !app.show_zoom_toolbar);
        assert!(app.settings.palette.show_palette && !app.settings.bars.locked);
    }

    /// The six categories and their pages as the reference shows them;
    /// every Tools page has its tool's picture.
    #[test]
    fn categories_follow_the_reference() {
        use OptionsPage::*;
        assert_eq!(OptionsSet::ALL[0], OptionsSet::Document);
        assert_eq!(OptionsSet::ALL[5], OptionsSet::Workspaces);
        assert_eq!(OptionsSet::App.pages().len(), 14);
        assert_eq!(OptionsSet::Tools.pages().len(), 14);
        assert_eq!(OptionsSet::Document.pages().len(), 8);
        assert_eq!(BitmapTracing.set(), OptionsSet::App);
        assert_eq!(Warnings.set(), OptionsSet::App);
        assert!(OptionsSet::Tools.pages().iter().all(|p| p.tool().is_some()));
        assert!(OptionsSet::App.pages().iter().all(|p| p.tool().is_none()));
    }

    #[test]
    fn every_page_belongs_to_one_dialog() {
        let sets = [
            OptionsSet::App,
            OptionsSet::Customization,
            OptionsSet::Tools,
            OptionsSet::Global,
            OptionsSet::Workspaces,
            OptionsSet::Document,
        ];
        let mut seen = Vec::new();
        for s in sets {
            for p in s.pages() {
                assert!(!seen.contains(p), "{p:?} twice");
                assert_eq!(p.set(), s);
                seen.push(*p);
            }
        }
        assert_eq!(OptionsPage::Rulers.set(), OptionsSet::Document);
        assert_eq!(OptionsPage::General.set(), OptionsSet::App);
    }

    #[test]
    fn cancel_puts_settings_and_document_back() {
        let mut app = App::headless();
        let snap = OptionsSnapshot::take(&app);
        app.settings.undo_levels = 3;
        app.show_grid = !app.show_grid;
        let mut meta = app.doc().metadata.clone();
        meta.fill_open_curves = true;
        app.run(Command::SetMetadata { metadata: meta });
        snap.restore(&mut app);
        assert_eq!(app.settings.undo_levels, 150);
        assert!(!app.doc().metadata.fill_open_curves);
    }

    #[test]
    fn every_page_draws() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        for set in [
            OptionsSet::App,
            OptionsSet::Customization,
            OptionsSet::Tools,
            OptionsSet::Global,
            OptionsSet::Workspaces,
            OptionsSet::Document,
        ] {
            for p in set.pages() {
                app.options_page = *p;
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1600.0, 1000.0),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let mut close = false;
                    options_dialog(&mut app, ui.ctx(), &mut close);
                    assert!(!close, "{p:?} closed by itself");
                });
                out.textures_delta.clear();
            }
        }
        // Drawing a page never changes what it shows (fields clamp the
        // values they hold to their ranges).
        assert_eq!(app.star_sharpness, 0.5);
    }

    /// A frame of the whole window with `events` as its input.
    fn frame(ctx: &Context, app: &mut App, events: Vec<egui::Event>) {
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
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn pick_command_lookup_reveals_a_tool_and_cancels_stale_keys() {
        let mut app = app_with_commands();
        let ctx = crate::theme::ui_context();
        app.show_welcome = false;
        app.open_options_page(OptionsPage::Commands);
        app.shortcut_editor.filter = "unrelated".into();
        app.shortcut_editor.category = Some("menu.file".into());
        app.shortcut_editor.capture = Some("menu.file.open".into());
        app.shortcut_editor.pending = Some(("a".into(), "b".into(), "c".into()));
        pick_bar_item(&mut app, "tool:rectangle");
        assert!(app.shortcut_editor.scroll_to_selected);
        assert!(app.shortcut_editor.capture.is_none());
        assert!(app.shortcut_editor.pending.is_none());
        assert!(app.shortcut_editor.filter.is_empty());
        assert!(app.shortcut_editor.category.is_none());
        frame(&ctx, &mut app, vec![]);
        assert_eq!(app.shortcut_editor.selected.as_deref(), Some("rectangle"));
        assert!(!app.shortcut_editor.scroll_to_selected);
        assert!(app.shortcut_editor.keys_tab);
        pick_bar_item(&mut app, "open");
        assert_eq!(
            app.shortcut_editor.selected.as_deref(),
            Some("menu.file.open")
        );
    }

    /// Every page of the dialog is a command of its own, listed under
    /// Tools > Options and its category, with its page's name (owner,
    /// 2026-12-20).
    #[test]
    fn every_options_page_is_a_command() {
        let app = app_with_commands();
        let pages: Vec<OptionsPage> = all_pages().collect();
        assert!(pages.len() >= 40, "{}", pages.len());
        let mut keys = std::collections::HashSet::new();
        for p in &pages {
            let key = p.command_key();
            assert!(keys.insert(key.clone()), "{key} twice");
            assert_eq!(page_of_command(&key), Some(*p));
            let row = command_items(&app, None, "")
                .into_iter()
                .find(|c| c.id == key)
                .unwrap_or_else(|| panic!("{key} not in the command list"));
            assert_eq!(row.name, tr(p.key()).trim_end_matches("...").to_string());
            assert!(row.place.contains(&tr(p.set().menu_key()).trim_end_matches("...").to_string()), "{}", row.place);
        }
        assert_eq!(
            OptionsPage::Commands.command_key(),
            "menu.options_page.commands"
        );
        assert_eq!(page_of_command("menu.options_page.nothing"), None);
    }

    /// A shortcut of the user's on a page's command opens the dialog
    /// straight on that page; a Document page waits for a drawing.
    #[test]
    fn a_shortcut_opens_the_options_on_its_page() {
        use crate::ui::dialogs::Dialog;
        use egui::{Key, Modifiers};
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        app.settings.shortcuts.push((
            OptionsPage::Commands.command_key(),
            "Ctrl+Alt+K".to_string(),
        ));
        crate::ui::menus::invoke::set_bindings(&app.settings.shortcuts);
        frame(&ctx, &mut app, vec![]);
        assert!(!matches!(app.dialog, Dialog::Options));
        frame(
            &ctx,
            &mut app,
            vec![key(Key::K, Modifiers::COMMAND | Modifiers::ALT)],
        );
        frame(&ctx, &mut app, vec![]);
        assert!(matches!(app.dialog, Dialog::Options));
        assert_eq!(app.options_page, OptionsPage::Commands);
        // Another page, from the command search or a bar button.
        app.dialog = Dialog::None;
        assert!(run_page_command(&mut app, &OptionsPage::Rectangle.command_key()));
        assert_eq!(app.options_page, OptionsPage::Rectangle);
        let mut empty = App::headless();
        for _ in 0..8 {
            empty.close_document();
        }
        assert!(!empty.has_document());
        assert!(!run_page_command(&mut empty, &OptionsPage::Grid.command_key()));
    }

    #[test]
    fn commands_take_the_keys_pressed_as_their_shortcut() {
        use crate::ui::dialogs::Dialog;
        use egui::{Key, Modifiers};
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.show_welcome = false;
        app.dialog = Dialog::Options;
        app.options_page = OptionsPage::Commands;
        frame(&ctx, &mut app, vec![]);
        assert!(app
            .shortcut_editor
            .entries
            .iter()
            .any(|e| e.key == "menu.file.export"));
        // Export waits for its keys; Ctrl+D, Duplicate's, is pressed.
        app.shortcut_editor.capture = Some("menu.file.export".into());
        frame(
            &ctx,
            &mut app,
            vec![key(Key::ControlLeft, Modifiers::COMMAND)],
        );
        assert!(app.shortcut_editor.capture.is_some(), "Ctrl alone waits");
        frame(&ctx, &mut app, vec![key(Key::D, Modifiers::COMMAND)]);
        assert_eq!(
            user_shortcut(&app, "menu.file.export").as_deref(),
            Some("Ctrl+D")
        );
        assert!(app.shortcut_editor.capture.is_none());
        let note = app.shortcut_editor.note.clone().unwrap_or_default();
        assert!(note.contains(&tr("menu.edit.duplicate")), "{note}");
        // Every key is a shortcut, Enter and Esc alone too; Esc taken so
        // does not close the options.
        app.shortcut_editor.capture = Some("menu.file.import".into());
        frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
        assert_eq!(
            user_shortcut(&app, "menu.file.import").as_deref(),
            Some("Enter")
        );
        app.shortcut_editor.capture = Some("menu.file.import".into());
        frame(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
        assert_eq!(
            user_shortcut(&app, "menu.file.import").as_deref(),
            Some("Esc")
        );
        assert!(app.shortcut_editor.capture.is_none());
        assert!(matches!(app.dialog, Dialog::Options));
        // A modifier tapped alone is one too.
        app.shortcut_editor.capture = Some("menu.file.import".into());
        frame(
            &ctx,
            &mut app,
            vec![
                key(Key::ShiftRight, Modifiers::SHIFT),
                egui::Event::Key {
                    key: Key::ShiftRight,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            user_shortcut(&app, "menu.file.import").as_deref(),
            Some("RShift")
        );
        // Keys of the user's move to the command given them last.
        set_menu_shortcut(&mut app, "menu.file.import", "ctrl+d");
        assert!(user_shortcut(&app, "menu.file.export").is_none());
        assert!(app
            .shortcut_editor
            .note
            .as_deref()
            .is_some_and(|n| n.contains(&tr("menu.file.export").replace("...", ""))));
        // Another page, or no options, and nothing waits any more.
        app.shortcut_editor.capture = Some("menu.file.export".into());
        app.options_page = OptionsPage::General;
        frame(&ctx, &mut app, vec![]);
        assert!(app.shortcut_editor.capture.is_none());
        app.options_page = OptionsPage::Commands;
        app.shortcut_editor.capture = Some("menu.file.export".into());
        app.dialog = Dialog::None;
        frame(&ctx, &mut app, vec![key(Key::F7, Modifiers::COMMAND)]);
        assert!(app.shortcut_editor.capture.is_none());
        assert!(user_shortcut(&app, "menu.file.export").is_none());
    }

}

/// Customization > Appearance: the panel and bar layouts offered as
/// options (#3497 #4531 #4983 #5135 #4477 #4750), all off by default.
fn layout_choices(app: &mut App, ui: &mut Ui) {
    let s = &mut app.settings;
    for (on, key) in [
        (&mut s.symbols_four_lines, "options.symbols_four_lines"),
        (&mut s.print_preview_tabs, "options.print_preview_tabs"),
        (&mut s.effects_one_list, "options.effects_one_list"),
        (&mut s.properties_text_everyday, "options.properties_text_everyday"),
        (&mut s.properties_compact, "options.properties_compact"),
        (&mut s.propbar_names_above, "options.propbar_names_above"),
        (&mut s.value_bars, "options.value_bars"),
        (&mut s.graduated_sliders, "options.graduated_sliders"),
        (&mut s.help_strip, "options.help_strip"),
        (&mut s.drawing_bar_compact, "options.drawing_bar_compact"),
        (&mut s.node_bar_one_transparency, "options.node_bar_one_transparency"),
    ] {
        ui.checkbox(on, tr(key))
            .rich_tip(crate::ui::tips::pair(key, &format!("{key}_tip")));
    }
}


/// The Text page's tab with the Autocorrect (QuickCorrect) settings.
pub const AUTOCORRECT_TAB: usize = 4;

/// A page of the Options as Help > Search Commands finds it: the key of
/// its name and the page (and tab) that shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingEntry {
    pub key: String,
    pub tip: Option<String>,
    pub page: OptionsPage,
    pub tab: usize,
}

/// The pages of every Options set, by name, for the command search
/// (Commands left out: its rows are the menu commands, listed already).
pub fn settings_index(_app: &mut App, _ctx: &egui::Context) -> Vec<SettingEntry> {
    OptionsSet::ALL
        .iter()
        .flat_map(|set| set.pages().iter().copied())
        .filter(|p| *p != OptionsPage::Commands)
        .map(|page| SettingEntry {
            key: page.key().to_string(),
            tip: None,
            page,
            tab: 0,
        })
        .collect()
}

/// A setting found with Help > Search Commands, shown framed on its page
/// for a moment when the Options open there.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingHighlight {
    pub page: OptionsPage,
    /// The setting's label as the page draws it.
    pub label: String,
    /// When the frame began (the input's time), once drawn.
    pub since: Option<f64>,
}

/// Where a page lies, as the search shows it: "Options > Text".
pub fn setting_place(page: OptionsPage) -> String {
    format!("{} > {}", tr("menu.tools.options"), tr(page.key()))
}

/// Open the Options at `page` (and `tab` of the Text page).
pub fn open_at_setting(app: &mut App, page: OptionsPage, tab: usize, key: &str) {
    app.dialog = crate::ui::dialogs::Dialog::Options;
    app.options_page = page;
    app.options_text_tab = tab;
    app.options_highlight = Some(SettingHighlight {
        page,
        label: tr(key).trim().to_string(),
        since: None,
    });
}

/// A click on a bar's button while the Customization pages are open
/// picks that command in the Commands page's list, with its Shortcut
/// Keys tab.
pub(crate) fn pick_bar_item(app: &mut App, item: &str) {
    if item == crate::ui::bar_items::SEP {
        return;
    }
    if crate::ui::bar_items::is_button(item) && crate::ui::bar_items::menu_command(item).is_none() {
        // Composite controls (zoom field, menus) have no single shortcut.
        return;
    }
    let id = crate::ui::bar_items::tool_of(item)
        .map(|tool| tool.id())
        .or_else(|| crate::ui::bar_items::menu_command(item))
        .unwrap_or(item);
    select_command(app, id);
}

pub(crate) fn select_command(app: &mut App, id: &str) {
    let ed = &mut app.shortcut_editor;
    ed.pending = None;
    ed.category = None;
    ed.filter.clear();
    ed.selected = Some(id.to_string());
    ed.capture = None;
    ed.note = None;
    ed.confirm_reset_all = false;
    ed.keys_tab = true;
    ed.scroll_to_selected = true;
    app.options_page = OptionsPage::Commands;
}
