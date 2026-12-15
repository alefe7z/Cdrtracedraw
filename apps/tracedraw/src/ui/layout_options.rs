//! Rulers, grids and guidelines: the Rulers, Grid and Guidelines pages of
//! Document Options and the Guidelines docker. Every document change goes
//! through a command (SetMetadata for the settings, the guideline commands
//! for guidelines).

use crate::app::{App, Units};
use crate::guides::GuidePreset;
use crate::i18n::tr;
use crate::theme::Tokens;
use crate::ui::tips::RichTip as _;
use egui::Ui;
use tracedraw_core::{
    document::{GridDisplay, Guide, GuideLine, GuideStyle, Metadata},
    geometry::Point,
    Color, Command,
};

/// What the Guidelines docker's form edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GuideKind {
    #[default]
    Horizontal,
    Vertical,
    Angled,
}

impl GuideKind {
    pub const ALL: [GuideKind; 3] = [
        GuideKind::Horizontal,
        GuideKind::Vertical,
        GuideKind::Angled,
    ];

    pub fn key(self) -> &'static str {
        match self {
            GuideKind::Horizontal => "options.horizontal",
            GuideKind::Vertical => "options.vertical",
            GuideKind::Angled => "options.angled",
        }
    }

    pub fn of(line: &GuideLine) -> GuideKind {
        match line {
            GuideLine::Horizontal { .. } => GuideKind::Horizontal,
            GuideLine::Vertical { .. } => GuideKind::Vertical,
            GuideLine::Angled { .. } => GuideKind::Angled,
        }
    }
}

/// The Guidelines docker's entry fields, counted from the ruler origin
/// (mm) and in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GuideForm {
    pub kind: GuideKind,
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

impl GuideForm {
    /// The guideline the form describes, in page coordinates.
    pub fn line(&self, app: &App) -> GuideLine {
        let p = app.from_ruler(Point::new(self.x, self.y));
        match self.kind {
            GuideKind::Horizontal => GuideLine::Horizontal { y: p.y },
            GuideKind::Vertical => GuideLine::Vertical { x: p.x },
            GuideKind::Angled => GuideLine::Angled {
                x: p.x,
                y: p.y,
                angle: self.angle,
            },
        }
    }

    /// Fill the form from a guideline.
    pub fn load(&mut self, app: &App, line: &GuideLine) {
        self.kind = GuideKind::of(line);
        let (o, _) = line.point_and_direction();
        let r = app.to_ruler(o);
        match line {
            GuideLine::Horizontal { .. } => self.y = r.y,
            GuideLine::Vertical { .. } => self.x = r.x,
            GuideLine::Angled { angle, .. } => {
                self.x = r.x;
                self.y = r.y;
                self.angle = *angle;
            }
        }
    }
}

/// The presets of Document Options > Guidelines > Presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedPreset {
    OneInchMargins,
    BleedArea,
    PageBorders,
    PrintableArea,
    ThreeColumnNewsletter,
    BasicGrid,
    UpperLeftGrid,
}

impl NamedPreset {
    pub const ALL: [NamedPreset; 7] = [
        NamedPreset::OneInchMargins,
        NamedPreset::BleedArea,
        NamedPreset::PageBorders,
        NamedPreset::PrintableArea,
        NamedPreset::ThreeColumnNewsletter,
        NamedPreset::BasicGrid,
        NamedPreset::UpperLeftGrid,
    ];

    fn key(self) -> &'static str {
        match self {
            NamedPreset::OneInchMargins => "guides.preset_one_inch_margins",
            NamedPreset::BleedArea => "guides.preset_bleed_area",
            NamedPreset::PageBorders => "guides.preset_page_borders",
            NamedPreset::PrintableArea => "guides.preset_printable_area",
            NamedPreset::ThreeColumnNewsletter => "guides.preset_three_columns",
            NamedPreset::BasicGrid => "guides.preset_basic_grid",
            NamedPreset::UpperLeftGrid => "guides.preset_upper_left_grid",
        }
    }

    /// The guideline sets this preset adds, for a page of `size` with
    /// `bleed` around it (mm).
    pub fn presets(self, size: tracedraw_core::geometry::Size, bleed: f64) -> Vec<GuidePreset> {
        let inch = 25.4;
        match self {
            NamedPreset::OneInchMargins => vec![GuidePreset::Margins {
                top: inch,
                bottom: inch,
                left: inch,
                right: inch,
            }],
            NamedPreset::BleedArea => vec![GuidePreset::Margins {
                top: -bleed,
                bottom: -bleed,
                left: -bleed,
                right: -bleed,
            }],
            NamedPreset::PageBorders => vec![GuidePreset::Margins {
                top: 0.0,
                bottom: 0.0,
                left: 0.0,
                right: 0.0,
            }],
            NamedPreset::PrintableArea => vec![GuidePreset::Margins {
                top: 5.0,
                bottom: 5.0,
                left: 5.0,
                right: 5.0,
            }],
            NamedPreset::ThreeColumnNewsletter => vec![
                GuidePreset::Margins {
                    top: inch,
                    bottom: inch,
                    left: inch,
                    right: inch,
                },
                GuidePreset::Columns {
                    count: 3,
                    gutter: inch / 4.0,
                },
            ],
            NamedPreset::BasicGrid => vec![GuidePreset::Grid {
                rows: (size.height / inch).floor().max(1.0) as u32,
                columns: (size.width / inch).floor().max(1.0) as u32,
            }],
            NamedPreset::UpperLeftGrid => vec![GuidePreset::Grid {
                rows: 4,
                columns: 4,
            }],
        }
    }
}

/// Lines of a named preset for a page; columns are inset by the margins
/// of the newsletter preset, the upper-left grid covers the page's
/// upper-left quarter.
pub fn preset_lines(
    preset: NamedPreset,
    size: tracedraw_core::geometry::Size,
    bleed: f64,
) -> Vec<GuideLine> {
    let inch = 25.4;
    match preset {
        NamedPreset::ThreeColumnNewsletter => {
            let mut out = GuidePreset::Margins {
                top: inch,
                bottom: inch,
                left: inch,
                right: inch,
            }
            .lines(size);
            let inner = tracedraw_core::geometry::Size::new(
                (size.width - 2.0 * inch).max(0.0),
                size.height,
            );
            for l in (GuidePreset::Columns {
                count: 3,
                gutter: inch / 4.0,
            })
            .lines(inner)
            {
                if let GuideLine::Vertical { x } = l {
                    out.push(GuideLine::Vertical { x: x + inch });
                }
            }
            out
        }
        NamedPreset::UpperLeftGrid => {
            let quarter = tracedraw_core::geometry::Size::new(size.width / 2.0, size.height / 2.0);
            GuidePreset::Grid {
                rows: 4,
                columns: 4,
            }
            .lines(quarter)
            .into_iter()
            .map(|l| match l {
                GuideLine::Horizontal { y } => GuideLine::Horizontal {
                    y: y + size.height / 2.0,
                },
                other => other,
            })
            .collect()
        }
        other => other
            .presets(size, bleed)
            .into_iter()
            .flat_map(|p| p.lines(size))
            .collect(),
    }
}

/// State of the Guidelines page's preset section.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetForm {
    pub user_defined: bool,
    pub named: Vec<NamedPreset>,
    pub margins: bool,
    pub margin_top: f64,
    pub margin_bottom: f64,
    pub margin_left: f64,
    pub margin_right: f64,
    pub columns: bool,
    pub column_count: u32,
    pub column_gutter: f64,
    pub grid: bool,
    pub grid_rows: u32,
    pub grid_columns: u32,
}

impl Default for PresetForm {
    fn default() -> Self {
        PresetForm {
            user_defined: false,
            named: Vec::new(),
            margins: true,
            margin_top: 12.7,
            margin_bottom: 12.7,
            margin_left: 12.7,
            margin_right: 12.7,
            columns: false,
            column_count: 2,
            column_gutter: 6.35,
            grid: false,
            grid_rows: 4,
            grid_columns: 4,
        }
    }
}

fn set_metadata(app: &mut App, metadata: Metadata) {
    if metadata != app.doc().metadata {
        app.run(Command::SetMetadata { metadata });
    }
}

/// A row label right-aligned in the first grid column.
fn row_label(ui: &mut Ui, key: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(tr(key));
    });
}

/// A distance field in the ruler unit through the drawing scale (a
/// position, an offset, a spacing); returns the new value in mm when it
/// changed.
fn distance_field(ui: &mut Ui, units: Units, mm: f64, speed: f64) -> Option<f64> {
    unit_field(ui, units, units.world_mm(), mm, speed)
}

/// A distance field in the ruler unit as printed (page margins, columns,
/// the baseline grid), not through the drawing scale.
fn paper_field(ui: &mut Ui, units: Units, mm: f64, speed: f64) -> Option<f64> {
    unit_field(ui, units, units.mm(), mm, speed)
}

fn unit_field(ui: &mut Ui, units: Units, unit_mm: f64, mm: f64, speed: f64) -> Option<f64> {
    let unit_mm = if unit_mm.is_finite() && unit_mm > 0.0 {
        unit_mm
    } else {
        1.0
    };
    let mut v = mm / unit_mm;
    let r = ui.add_sized(
        [110.0, 20.0],
        egui::DragValue::new(&mut v)
            .speed(speed)
            .max_decimals(4)
            .suffix(format!(" {}", units.short())),
    );
    r.changed().then_some(v * unit_mm)
}

fn units_combo(ui: &mut Ui, id: &str, units: &mut Units) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(units.label())
        .width(160.0)
        .show_ui(ui, |ui| {
            for u in Units::ALL {
                crate::ui::field::unit_heading(ui, u);
                if ui.selectable_label(*units == u, u.label()).clicked() {
                    *units = u;
                    changed = true;
                }
            }
        });
    changed
}

/// A colour button; returns the new colour when it changed.
fn color_button(ui: &mut Ui, c: Color) -> Option<Color> {
    let [r, g, b] = c.to_rgb8();
    let mut rgb = [r, g, b];
    ui.color_edit_button_srgb(&mut rgb)
        .changed()
        .then(|| Color::rgb8(rgb[0], rgb[1], rgb[2]))
}

fn section(ui: &mut Ui, key: &str) {
    // A line before every section but the page's first.
    if ui.cursor().top() > ui.min_rect().top() + 4.0 {
        crate::ui::options_pages::sep(ui);
    }
    crate::ui::options_pages::heading(ui, &tr(key));
}

/// Document Options > Rulers: units, nudging, origin, tick divisions,
/// showing the rulers and the drawing scale (Edit Scale).
pub fn rulers_page(app: &mut App, ui: &mut Ui) {
    let mut meta = app.doc().metadata.clone();
    let units = app.units;
    section(ui, "options.units_section");
    egui::Grid::new("rulers_units")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row_label(ui, "opt.horizontal");
            let mut u = app.units;
            if units_combo(ui, "ruler_units", &mut u) {
                app.units = u;
            }
            ui.end_row();
            row_label(ui, "opt.vertical");
            ui.add_enabled_ui(false, |ui| {
                let mut v = app.units;
                units_combo(ui, "ruler_units_v", &mut v);
            });
            ui.end_row();
        });
    crate::ui::options_pages::off_check(ui, true, &tr("opt.same_ruler_units"));
    section(ui, "opt.nudge_distance");
    crate::ui::options_pages::off_check(ui, true, &tr("opt.same_nudge_units"));
    egui::Grid::new("rulers_nudge")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row_label(ui, "opt.nudge");
            if let Some(v) = distance_field(ui, units, app.nudge_mm, 0.01) {
                if v > 0.0 {
                    app.nudge_mm = v;
                }
            }
            ui.end_row();
            row_label(ui, "opt.super_nudge");
            if let Some(v) = distance_field(ui, units, app.settings.super_nudge_mm, 0.01) {
                if v > 0.0 {
                    app.settings.super_nudge_mm = v;
                }
            }
            ui.end_row();
            row_label(ui, "opt.micro_nudge");
            if let Some(v) = distance_field(ui, units, app.settings.micro_nudge_mm, 0.001) {
                if v > 0.0 {
                    app.settings.micro_nudge_mm = v;
                }
            }
            ui.end_row();
        });
    section(ui, "options.origin");
    egui::Grid::new("rulers_origin")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row_label(ui, "opt.horizontal");
            if let Some(v) = distance_field(ui, units, meta.rulers.origin_x, 0.1) {
                meta.rulers.origin_x = v;
            }
            ui.end_row();
            row_label(ui, "opt.vertical");
            if let Some(v) = distance_field(ui, units, meta.rulers.origin_y, 0.1) {
                meta.rulers.origin_y = v;
            }
            ui.end_row();
        });
    if ui.button(tr("options.reset_origin")).clicked() {
        meta.rulers.origin_x = 0.0;
        meta.rulers.origin_y = 0.0;
    }
    section(ui, "opt.tick_divisions");
    ui.horizontal(|ui| {
        ui.label(tr("opt.tick_count"));
        let mut n = meta.rulers.tick_divisions;
        if ui
            .add_sized([64.0, 20.0], egui::DragValue::new(&mut n).range(1..=100))
            .changed()
        {
            meta.rulers.tick_divisions = n;
        }
        ui.label(tr("opt.per_tick"));
    });
    crate::ui::options_pages::off_check(ui, true, &tr("opt.show_fractions"));
    crate::ui::options_pages::sep(ui);
    ui.checkbox(&mut app.show_rulers, tr("opt.show_rulers_desktop"));
    crate::ui::options_pages::off_check(ui, false, &tr("opt.show_rulers_tablet"));
    let open_id = ui.id().with("edit_scale_open");
    let mut open: bool = ui.data(|d| d.get_temp(open_id)).unwrap_or(false);
    if ui.button(tr("opt.edit_scale")).clicked() {
        open = !open;
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if open {
        section(ui, "options.drawing_scale");
        drawing_scale_fields(app, ui, &mut meta);
    }
    set_metadata(app, meta);
}

/// Document Options > Rulers > Drawing scale: the typical scales, then the
/// page distance and the world distance it stands for, each with its unit.
/// The world unit becomes the ruler unit.
fn drawing_scale_fields(app: &mut App, ui: &mut Ui, meta: &mut Metadata) {
    use crate::drawing_scale as ds;
    let r = &mut meta.rulers;
    let current = ds::matching_preset(r);
    let (page_unit, world_unit) = ds::units_of(r);
    let mut new_units = None;
    egui::Grid::new("drawing_scale")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row_label(ui, "options.typical_scales");
            let shown = current
                .map(|p| p.label.to_string())
                .unwrap_or_else(|| tr("options.scale_custom"));
            let mut pick = None;
            egui::ComboBox::from_id_salt("typical_scales")
                .selected_text(shown)
                .width(160.0)
                .height(320.0)
                .show_ui(ui, |ui| {
                    for p in ds::PRESETS.iter() {
                        let on = current.is_some_and(|c| c.label == p.label);
                        if ui.selectable_label(on, p.label).clicked() {
                            pick = Some(*p);
                        }
                    }
                });
            if let Some(p) = pick {
                // A ratio keeps the units in use; inch and foot scales
                // bring theirs.
                let (pu, wu) = if p.page_unit == Units::Inches {
                    (p.page_unit, p.world_unit)
                } else {
                    (page_unit, world_unit)
                };
                let world = p.ratio() * pu.to_mm(p.page) / wu.mm();
                ds::set(r, p.page, pu, world, wu);
                if wu != world_unit || p.page_unit == Units::Inches {
                    new_units = Some(wu);
                }
            }
            ui.end_row();
            row_label(ui, "options.page_distance");
            ui.horizontal(|ui| {
                let world = world_unit.from_mm(r.scale_world);
                let mut v = page_unit.from_mm(r.scale_page);
                if ui
                    .add_sized(
                        [90.0, 20.0],
                        egui::DragValue::new(&mut v)
                            .speed(0.1)
                            .max_decimals(4)
                            .range(0.0001..=1_000_000.0),
                    )
                    .changed()
                {
                    ds::set(r, v, page_unit, world, world_unit);
                }
                let mut u = page_unit;
                if units_combo(ui, "scale_page_unit", &mut u) {
                    ds::set(r, u.from_mm(r.scale_page), u, world, world_unit);
                }
            });
            ui.end_row();
            row_label(ui, "options.world_distance");
            ui.horizontal(|ui| {
                let page = page_unit.from_mm(r.scale_page);
                let mut v = world_unit.from_mm(r.scale_world);
                if ui
                    .add_sized(
                        [90.0, 20.0],
                        egui::DragValue::new(&mut v)
                            .speed(0.1)
                            .max_decimals(4)
                            .range(0.0001..=1_000_000_000.0),
                    )
                    .changed()
                {
                    ds::set(r, page, page_unit, v, world_unit);
                }
                let mut u = world_unit;
                if units_combo(ui, "scale_world_unit", &mut u) {
                    ds::set(r, page, page_unit, u.from_mm(r.scale_world), u);
                    new_units = Some(u);
                }
            });
            ui.end_row();
        });
    ui.label(
        egui::RichText::new(tr("options.scale_note"))
            .color(crate::theme::Tokens::text_dim())
            .size(11.0),
    );
    if let Some(u) = new_units {
        app.units = u;
    }
}

/// Document Options > Grid: the document grid, the baseline grid and the
/// pixel grid.
pub fn grid_page(app: &mut App, ui: &mut Ui) {
    let mut meta = app.doc().metadata.clone();
    let units = app.units;
    section(ui, "opt.document_grid");
    egui::Grid::new("grid_spacing")
        .num_columns(3)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            for (key, value, salt) in [
                ("opt.horizontal", &mut meta.grid.spacing_x, "gx"),
                ("opt.vertical", &mut meta.grid.spacing_y, "gy"),
            ] {
                row_label(ui, key);
                if app.grid_frequency {
                    // Lines per unit.
                    let mut f = units.world_mm() / value.max(1e-9);
                    if ui
                        .add_sized(
                            [80.0, 20.0],
                            egui::DragValue::new(&mut f)
                                .speed(0.05)
                                .max_decimals(4)
                                .range(0.0001..=10_000.0),
                        )
                        .changed()
                        && f > 0.0
                    {
                        *value = units.world_mm() / f;
                    }
                } else if let Some(v) = distance_field(ui, units, *value, 0.1) {
                    if v > 0.0 {
                        *value = v;
                    }
                }
                let spacing = crate::i18n::trf("options.grid_spacing_of", &[("u", &units.label())]);
                let frequency =
                    crate::i18n::trf("options.grid_frequency_of", &[("u", &units.label())]);
                egui::ComboBox::from_id_salt(salt)
                    .selected_text(if app.grid_frequency {
                        frequency.clone()
                    } else {
                        spacing.clone()
                    })
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.grid_frequency, false, spacing);
                        ui.selectable_value(&mut app.grid_frequency, true, frequency);
                    });
                ui.end_row();
            }
        });
    ui.checkbox(&mut app.snap.grid, tr("opt.snap_to_grid"));
    ui.checkbox(&mut app.show_grid, tr("opt.show_grid_as"));
    ui.add_enabled_ui(app.show_grid, |ui| {
        ui.indent("grid_display", |ui| {
            ui.radio_value(
                &mut meta.grid.display,
                GridDisplay::Lines,
                tr("options.grid_lines"),
            );
            ui.radio_value(
                &mut meta.grid.display,
                GridDisplay::Dots,
                tr("options.grid_dots"),
            );
        });
    });

    section(ui, "opt.baseline_grid");
    egui::Grid::new("baseline_grid")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row_label(ui, "opt.spacing");
            ui.horizontal(|ui| {
                // Spacing in points, as text leading is.
                let mut pt = meta.grid.baseline_spacing * 72.0 / 25.4;
                if ui
                    .add_sized(
                        [80.0, 20.0],
                        egui::DragValue::new(&mut pt)
                            .speed(0.1)
                            .max_decimals(2)
                            .range(0.1..=1000.0)
                            .suffix(" pt"),
                    )
                    .changed()
                {
                    meta.grid.baseline_spacing = pt * 25.4 / 72.0;
                }
                if let Some(c) = color_button(ui, meta.grid.baseline_color) {
                    meta.grid.baseline_color = c;
                }
            });
            ui.end_row();
            row_label(ui, "opt.start_from_top");
            if let Some(v) = paper_field(ui, units, meta.grid.baseline_start, 0.1) {
                meta.grid.baseline_start = v.max(0.0);
            }
            ui.end_row();
        });
    ui.checkbox(&mut app.snap.baseline_grid, tr("opt.snap_to_grid"));
    ui.checkbox(&mut app.show_baseline_grid, tr("opt.show_grid"));

    section(ui, "opt.pixel_grid");
    ui.horizontal(|ui| {
        ui.label(tr("opt.opacity"));
        let mut o = meta.grid.pixel_opacity * 100.0;
        if crate::ui::options_pages::slider(ui, egui::Slider::new(&mut o, 0.0..=100.0).suffix(" %"))
            .changed()
        {
            meta.grid.pixel_opacity = (o / 100.0).clamp(0.0, 1.0);
        }
        if let Some(c) = color_button(ui, meta.grid.pixel_color) {
            meta.grid.pixel_color = c;
        }
    });
    ui.checkbox(&mut app.snap.pixels, tr("opt.snap_to_pixels"));
    ui.checkbox(&mut app.show_pixel_grid, tr("options.pixel_grid_800"));
    set_metadata(app, meta);
}

/// Document Options > Guidelines: tabs Display (showing, snapping, the
/// default colours), Horizontal, Vertical and Guidelines (the angled
/// ones: a position to add or move to, the page's guidelines of that kind)
/// and Presets.
pub fn guidelines_page(app: &mut App, ui: &mut Ui) {
    let labels = [
        tr("options.display"),
        tr("opt.horizontal_tab"),
        tr("opt.vertical_tab"),
        tr("options.guidelines"),
        tr("opt.presets_tab"),
    ];
    crate::ui::options_pages::tabbed(ui, "guidelines", &labels, |ui, tab| match tab {
        0 => {
            let mut meta = app.doc().metadata.clone();
            ui.checkbox(&mut app.show_guides, tr("opt.show_guidelines"));
            ui.checkbox(&mut app.snap.guides, tr("opt.snap_to_guidelines"));
            crate::ui::options_pages::sep(ui);
            egui::Grid::new("guide_colors")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    row_label(ui, "opt.guide_color");
                    if let Some(c) = color_button(ui, meta.guides.color) {
                        meta.guides.color = c;
                    }
                    ui.end_row();
                    row_label(ui, "opt.preset_guide_color");
                    if let Some(c) = color_button(ui, meta.guides.preset_color) {
                        meta.guides.preset_color = c;
                    }
                    ui.end_row();
                });
            set_metadata(app, meta);
        }
        1 => guide_kind_tab(app, ui, GuideKind::Horizontal),
        2 => guide_kind_tab(app, ui, GuideKind::Vertical),
        3 => guide_kind_tab(app, ui, GuideKind::Angled),
        _ => presets_tab(app, ui),
    });
}

/// Add the guidelines a preset form describes, in the preset colour.
pub fn apply_presets(app: &mut App, form: &PresetForm) {
    let size = app.page_size();
    let bleed = app.doc().metadata.bleed.max(0.0);
    let color = app.doc().metadata.guides.preset_color;
    let mut lines: Vec<GuideLine> = Vec::new();
    if form.user_defined {
        if form.margins {
            lines.extend(
                GuidePreset::Margins {
                    top: form.margin_top,
                    bottom: form.margin_bottom,
                    left: form.margin_left,
                    right: form.margin_right,
                }
                .lines(size),
            );
        }
        if form.columns {
            // Columns between the margins when margins are on.
            let (l, r) = if form.margins {
                (form.margin_left, form.margin_right)
            } else {
                (0.0, 0.0)
            };
            let inner =
                tracedraw_core::geometry::Size::new((size.width - l - r).max(0.0), size.height);
            for line in (GuidePreset::Columns {
                count: form.column_count,
                gutter: form.column_gutter,
            })
            .lines(inner)
            {
                if let GuideLine::Vertical { x } = line {
                    lines.push(GuideLine::Vertical { x: x + l });
                }
            }
        }
        if form.grid {
            lines.extend(
                GuidePreset::Grid {
                    rows: form.grid_rows,
                    columns: form.grid_columns,
                }
                .lines(size),
            );
        }
    } else {
        for p in &form.named {
            lines.extend(preset_lines(*p, size, bleed));
        }
    }
    let mut guides = app.page_guides();
    for line in lines {
        if !guides.iter().any(|g| g.line == line) {
            let mut g = Guide::from(line);
            g.color = Some(color);
            guides.push(g);
        }
    }
    app.set_guides(guides, "Add Guideline");
}

/// Text for a guideline in the lists: its position from the ruler origin
/// (and angle).
pub(crate) fn guide_text(app: &App, g: &Guide) -> String {
    let u = app.units;
    let (o, _) = g.line.point_and_direction();
    let r = app.to_ruler(o);
    let fmt = |v: f64| format!("{:.3} {}", u.world_from_mm(v), u.short());
    match g.line {
        GuideLine::Horizontal { .. } => fmt(r.y),
        GuideLine::Vertical { .. } => fmt(r.x),
        GuideLine::Angled { angle, .. } => format!("{}, {}, {:.1}°", fmt(r.x), fmt(r.y), angle),
    }
}

/// A selectable list of the page's guidelines (only those of `kind` when
/// given). Clicking selects the guideline on the page too.
fn guide_list(app: &mut App, ui: &mut Ui, kind: Option<GuideKind>, height: f32) {
    let guides = app.page_guides();
    let frame = egui::Frame::new()
        .fill(crate::theme::Tokens::field())
        .stroke(egui::Stroke::new(1.0, Tokens::control_border()))
        .inner_margin(egui::Margin::same(2));
    frame.show(ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("guide_list", kind.map(|k| k as u8)))
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // Options > Display > "Guidelines listed by type" (#5838):
                // every guideline, under a heading for its type, instead
                // of those of the type chosen alone.
                let grouped = kind.is_some() && app.settings.guides_grouped;
                let kind = if grouped { None } else { kind };
                let mut order: Vec<usize> = (0..guides.len()).collect();
                if grouped {
                    order.sort_by_key(|&i| GuideKind::ALL.iter().position(|k| *k == GuideKind::of(&guides[i].line)));
                }
                let shown: Vec<usize> = order
                    .iter()
                    .copied()
                    .filter(|&i| kind.is_none_or(|k| k == GuideKind::of(&guides[i].line)))
                    .collect();
                let mut heading: Option<GuideKind> = None;
                for &i in &shown {
                    let g = &guides[i];
                    let gk = GuideKind::of(&g.line);
                    if grouped && heading != Some(gk) {
                        heading = Some(gk);
                        ui.label(egui::RichText::new(tr(gk.key())).strong().color(Tokens::ACCENT));
                    }
                    let selected = app.selected_guides.contains(&i);
                    let mut text = guide_text(app, g);
                    if kind.is_none() && !grouped {
                        text = format!("{}  {}", tr(gk.key()), text);
                    }
                    if g.locked {
                        text.push_str(&format!("  ({})", tr("guides.locked")));
                    }
                    let r = ui.selectable_label(selected, text);
                    if r.clicked() {
                        let ctrl = ui.input(|i| i.modifiers.command);
                        if ctrl {
                            if selected {
                                app.selected_guides.retain(|j| *j != i);
                            } else {
                                app.selected_guides.push(i);
                            }
                        } else {
                            app.selected_guides = vec![i];
                        }
                        app.guide_rotate = None;
                        let mut form = app.guide_form;
                        form.load(app, &g.line);
                        app.guide_form = form;
                    }
                }
            });
    });
}

/// The guidelines a Shift+click on `clicked` selects in a list showing
/// `shown` (#2883): those listed from the anchor (the one selected last)
/// to it, added to `selected` with Ctrl; the anchor stays last, for the
/// next Shift+click. `None` without an anchor in the list.
fn shift_range(shown: &[usize], selected: &[usize], clicked: usize, ctrl: bool) -> Option<Vec<usize>> {
    let a = selected.last().and_then(|a| shown.iter().position(|j| j == a))?;
    let h = shown.iter().position(|j| *j == clicked)?;
    let (lo, hi) = (a.min(h), a.max(h));
    let anchor = shown[a];
    let mut sel: Vec<usize> = if ctrl { selected.to_vec() } else { Vec::new() };
    for j in &shown[lo..=hi] {
        if !sel.contains(j) {
            sel.push(*j);
        }
    }
    sel.retain(|j| *j != anchor);
    sel.push(anchor);
    Some(sel)
}

/// The frame the Guidelines panel was last drawn in.
fn guides_panel_id() -> egui::Id {
    egui::Id::new("guides_panel_frame")
}

/// The Guidelines panel was drawn in the last frame or this one: its
/// Alt+A and Alt+M then add and modify instead of opening a menu (#4418).
pub fn guides_panel_shown(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<u64>(guides_panel_id()))
        .is_some_and(|f| now.saturating_sub(f) <= 1)
}

/// Window > Panels > Guidelines: show and snap toggles, the guideline type, position fields,
/// Add and Modify, the list, delete and lock, colour and style.
pub fn guidelines_docker(app: &mut App, ui: &mut Ui) {
    let now = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|d| d.insert_temp(guides_panel_id(), now));
    // Alt+A adds and Alt+M modifies from the keyboard, the hands kept off
    // the mouse (#2883). They are taken before the fields are drawn: the
    // field being typed in lets go of the focus, so the value typed is
    // applied first and its letter is not typed into it (#4418).
    let (alt_add, alt_modify) = ui.input_mut(|i| {
        let add = i.consume_key(egui::Modifiers::ALT, egui::Key::A);
        let modify = i.consume_key(egui::Modifiers::ALT, egui::Key::M);
        if add || modify {
            i.events.retain(|e| {
                !matches!(e, egui::Event::Text(t)
                    if t.eq_ignore_ascii_case("a") || t.eq_ignore_ascii_case("m"))
            });
        }
        (add, modify)
    });
    if alt_add || alt_modify {
        ui.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
    }
    ui.horizontal(|ui| {
        ui.toggle_value(&mut app.show_guides, tr("guides.show"))
            .on_hover_text(tr("guides.show_tip"));
        ui.toggle_value(&mut app.snap.guides, tr("guides.snap"))
            .on_hover_text(tr("guides.snap_tip"));
    });
    ui.add_space(4.0);
    app.sync_guide_form();
    let mut form = app.guide_form;
    // A value typed in x, y or angle moves the one selected guideline
    // as it is entered (Enter or leaving the field); Modify stays for
    // a change of type.
    let mut moved = false;
    ui.horizontal(|ui| {
        ui.label(tr("guides.type"));
        // Listed by type (#5838): the types side by side, not in a list.
        if app.settings.guides_grouped {
            for k in GuideKind::ALL {
                ui.selectable_value(&mut form.kind, k, tr(k.key()))
                    .rich_tip(crate::ui::tips::pair("guides.type", "guides.type_desc"));
            }
            return;
        }
        crate::ui::keynav::ComboBox::from_id_salt("guide_type")
            .selected_text(tr(form.kind.key()))
            .width(140.0)
            .show_ui(ui, |ui| {
                for k in GuideKind::ALL {
                    ui.selectable_value(&mut form.kind, k, tr(k.key()));
                }
            });
    });
    let units = app.units;
    egui::Grid::new("guide_form")
        .num_columns(2)
        .spacing([6.0, 4.0])
        .show(ui, |ui| {
            if form.kind != GuideKind::Horizontal {
                row_label(ui, "guides.x");
                if let Some(v) = distance_field(ui, units, form.x, 0.1) {
                    form.x = v;
                    moved = true;
                }
                ui.end_row();
            }
            if form.kind != GuideKind::Vertical {
                row_label(ui, "guides.y");
                if let Some(v) = distance_field(ui, units, form.y, 0.1) {
                    form.y = v;
                    moved = true;
                }
                ui.end_row();
            }
            if form.kind == GuideKind::Angled {
                row_label(ui, "guides.angle");
                if ui
                    .add_sized(
                        [110.0, 20.0],
                        egui::DragValue::new(&mut form.angle)
                            .speed(1.0)
                            .max_decimals(2)
                            .suffix("°"),
                    )
                    .changed()
                {
                    moved = true;
                }
                ui.end_row();
            }
        });
    app.guide_form = form;
    let mut add = alt_add;
    if moved && !(alt_add || alt_modify) {
        let line = form.line(app);
        app.set_selected_guide_line(line);
    }
    // After Alt+A or Alt+M the position field takes the focus again, its
    // value selected, so the next value can be typed and added at once.
    if alt_add || alt_modify {
        app.guide_focus_field = true;
    }
    ui.horizontal(|ui| {
        if ui.button(tr("guides.add")).clicked() {
            add = true;
        }
        if add {
            let line = form.line(app);
            app.add_guide(Guide::from(line));
            app.selected_guides = vec![app.page_guides().len().saturating_sub(1)];
        }
        let single = match app.selected_guides.as_slice() {
            [i] => Some(*i),
            _ => None,
        };
        if ui
            .add_enabled(single.is_some(), egui::Button::new(tr("guides.modify")))
            .clicked()
            || (alt_modify && single.is_some())
        {
            if let Some(i) = single {
                if let Some(g) = app.page_guides().get(i).cloned() {
                    if g.locked {
                        app.status = tr("status.guideline_locked");
                    } else {
                        let line = form.line(app);
                        app.replace_guide(i, g.with_line(line), "Move Guideline");
                    }
                }
            }
        }
    });
    ui.add_space(4.0);
    guide_list(app, ui, Some(form.kind), 160.0);
    ui.add_space(4.0);
    let any = !app.selected_guides.is_empty();
    ui.horizontal(|ui| {
        if ui
            .add_enabled(any, egui::Button::new(tr("guides.delete")))
            .clicked()
            && !app.delete_selected_guides_then_next(form.kind)
        {
            app.status = tr("status.guideline_locked");
        }
        let guides = app.page_guides();
        let all_locked = any
            && app
                .selected_guides
                .iter()
                .all(|i| guides.get(*i).is_some_and(|g| g.locked));
        let label = if all_locked {
            tr("guides.unlock")
        } else {
            tr("guides.lock")
        };
        if ui.add_enabled(any, egui::Button::new(label)).clicked() {
            let sel = app.selected_guides.clone();
            app.set_guides_locked(&sel, !all_locked);
        }
    });
    // Colour and style of the selected guidelines (or the default colour
    // when none is selected).
    let guides = app.page_guides();
    let first = app
        .selected_guides
        .first()
        .and_then(|i| guides.get(*i))
        .cloned();
    egui::Grid::new("guide_look")
        .num_columns(2)
        .spacing([6.0, 4.0])
        .show(ui, |ui| {
            row_label(ui, "guides.color");
            let current = first
                .as_ref()
                .map(|g| app.guide_color(g))
                .unwrap_or(app.doc().metadata.guides.color);
            if let Some(c) = color_button(ui, current) {
                if any {
                    let mut gs = guides.clone();
                    for i in &app.selected_guides {
                        if let Some(g) = gs.get_mut(*i) {
                            g.color = Some(c);
                        }
                    }
                    app.set_guides(gs, "Guideline Color");
                } else {
                    let mut meta = app.doc().metadata.clone();
                    meta.guides.color = c;
                    set_metadata(app, meta);
                }
            }
            ui.end_row();
            row_label(ui, "guides.style");
            let style = first.as_ref().map(|g| g.style).unwrap_or_default();
            ui.add_enabled_ui(any, |ui| {
                egui::ComboBox::from_id_salt("guide_style")
                    .selected_text(tr(style_key(style)))
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for s in GuideStyle::ALL {
                            if ui.selectable_label(s == style, tr(style_key(s))).clicked() {
                                let mut gs = guides.clone();
                                for i in &app.selected_guides {
                                    if let Some(g) = gs.get_mut(*i) {
                                        g.style = s;
                                    }
                                }
                                app.set_guides(gs, "Guideline Style");
                            }
                        }
                    });
            });
            ui.end_row();
        });
    ui.add_space(4.0);
    // Several guidelines at once: margins, columns and a grid, from the
    // presets or by measures (#4939).
    egui::CollapsingHeader::new(tr("options.guide_presets"))
        .id_salt("guides_docker_presets")
        .default_open(false)
        .show(ui, |ui| presets_tab(app, ui))
        .header_response
        .rich_tip(crate::ui::tips::pair(
            "options.guide_presets",
            "guides.presets_tip",
        ));
}

fn style_key(s: GuideStyle) -> &'static str {
    match s {
        GuideStyle::Solid => "guides.style_solid",
        GuideStyle::Dashed => "guides.style_dashed",
        GuideStyle::Dotted => "guides.style_dotted",
        GuideStyle::DashDot => "guides.style_dash_dot",
    }
}

/// A tab of one kind of guideline: its position fields with Add and Move
/// at the left, the page's guidelines of that kind with Delete and Clear
/// All at the right.
fn guide_kind_tab(app: &mut App, ui: &mut Ui, kind: GuideKind) {
    app.sync_guide_form();
    let mut form = app.guide_form;
    if form.kind != kind {
        form.kind = kind;
        app.selected_guides.clear();
    }
    let units = app.units;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(230.0);
            egui::Grid::new(("guide_tab_form", kind as u8))
                .num_columns(2)
                .spacing([6.0, 6.0])
                .show(ui, |ui| {
                    if kind == GuideKind::Angled {
                        row_label(ui, "guides.type");
                        ui.label(tr("opt.angle_and_point"));
                        ui.end_row();
                    }
                    if kind != GuideKind::Horizontal {
                        row_label(ui, "guides.x");
                        if let Some(v) = distance_field(ui, units, form.x, 0.1) {
                            form.x = v;
                        }
                        ui.end_row();
                    }
                    if kind != GuideKind::Vertical {
                        row_label(ui, "guides.y");
                        if let Some(v) = distance_field(ui, units, form.y, 0.1) {
                            form.y = v;
                        }
                        ui.end_row();
                    }
                    if kind == GuideKind::Angled {
                        row_label(ui, "guides.angle");
                        ui.add_sized(
                            [90.0, 20.0],
                            egui::DragValue::new(&mut form.angle)
                                .speed(1.0)
                                .max_decimals(2)
                                .suffix("°"),
                        );
                        ui.end_row();
                    }
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(tr("guides.add")).clicked() {
                    let line = form.line(app);
                    app.add_guide(Guide::from(line));
                    app.selected_guides = vec![app.page_guides().len().saturating_sub(1)];
                }
                let single = match app.selected_guides.as_slice() {
                    [i] => Some(*i),
                    _ => None,
                };
                if ui
                    .add_enabled(single.is_some(), egui::Button::new(tr("opt.move")))
                    .clicked()
                {
                    if let Some(i) = single {
                        if let Some(g) = app.page_guides().get(i).cloned() {
                            if g.locked {
                                app.status = tr("status.guideline_locked");
                            } else {
                                let line = form.line(app);
                                app.replace_guide(i, g.with_line(line), "Move Guideline");
                            }
                        }
                    }
                }
            });
        });
        app.guide_form = form;
        ui.vertical(|ui| {
            guide_list(app, ui, Some(kind), 220.0);
            ui.horizontal(|ui| {
                let any = !app.selected_guides.is_empty();
                if ui
                    .add_enabled(any, egui::Button::new(tr("guides.delete")))
                    .clicked()
                    && !app.delete_selected_guides()
                {
                    app.status = tr("status.guideline_locked");
                }
                let guides = app.page_guides();
                let has = guides.iter().any(|g| GuideKind::of(&g.line) == kind);
                if ui
                    .add_enabled(has, egui::Button::new(tr("opt.clear_all")))
                    .clicked()
                {
                    let kept: Vec<Guide> = guides
                        .into_iter()
                        .filter(|g| g.locked || GuideKind::of(&g.line) != kind)
                        .collect();
                    app.selected_guides.clear();
                    app.set_guides(kept, "Delete Guidelines");
                }
            });
        });
    });
}

/// The Presets tab: the named presets or the user-defined margins,
/// columns and grid, and Apply.
fn presets_tab(app: &mut App, ui: &mut Ui) {
    let mut form = std::mem::take(&mut app.guide_presets);
    ui.horizontal(|ui| {
        ui.label(tr("opt.preset_type"));
        egui::ComboBox::from_id_salt("guide_preset_type")
            .selected_text(tr(if form.user_defined {
                "guides.user_defined"
            } else {
                "guides.presets"
            }))
            .width(150.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut form.user_defined, false, tr("guides.presets"));
                ui.selectable_value(&mut form.user_defined, true, tr("guides.user_defined"));
            });
    });
    ui.add_space(6.0);
    let units = app.units;
    if form.user_defined {
        ui.checkbox(&mut form.margins, tr("guides.margins"));
        ui.add_enabled_ui(form.margins, |ui| {
            egui::Grid::new("preset_margins")
                .num_columns(4)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    row_label(ui, "guides.top");
                    if let Some(v) = paper_field(ui, units, form.margin_top, 0.1) {
                        form.margin_top = v;
                    }
                    row_label(ui, "guides.left");
                    if let Some(v) = paper_field(ui, units, form.margin_left, 0.1) {
                        form.margin_left = v;
                    }
                    ui.end_row();
                    row_label(ui, "guides.bottom");
                    if let Some(v) = paper_field(ui, units, form.margin_bottom, 0.1) {
                        form.margin_bottom = v;
                    }
                    row_label(ui, "guides.right");
                    if let Some(v) = paper_field(ui, units, form.margin_right, 0.1) {
                        form.margin_right = v;
                    }
                    ui.end_row();
                });
        });
        ui.checkbox(&mut form.columns, tr("guides.columns"));
        ui.add_enabled_ui(form.columns, |ui| {
            egui::Grid::new("preset_columns")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    row_label(ui, "guides.number_of_columns");
                    ui.add_sized(
                        [70.0, 20.0],
                        egui::DragValue::new(&mut form.column_count).range(1..=100),
                    );
                    ui.end_row();
                    row_label(ui, "guides.distance_between");
                    if let Some(v) = paper_field(ui, units, form.column_gutter, 0.1) {
                        form.column_gutter = v.max(0.0);
                    }
                    ui.end_row();
                });
        });
        ui.checkbox(&mut form.grid, tr("guides.grid"));
        ui.add_enabled_ui(form.grid, |ui| {
            egui::Grid::new("preset_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    row_label(ui, "guides.rows");
                    ui.add_sized(
                        [70.0, 20.0],
                        egui::DragValue::new(&mut form.grid_rows).range(1..=200),
                    );
                    ui.end_row();
                    row_label(ui, "guides.columns_count");
                    ui.add_sized(
                        [70.0, 20.0],
                        egui::DragValue::new(&mut form.grid_columns).range(1..=200),
                    );
                    ui.end_row();
                });
        });
    } else {
        for p in NamedPreset::ALL {
            let mut on = form.named.contains(&p);
            if ui.checkbox(&mut on, tr(p.key())).changed() {
                if on {
                    form.named.push(p);
                } else {
                    form.named.retain(|q| *q != p);
                }
            }
        }
    }
    ui.add_space(6.0);
    if ui.button(tr("opt.apply")).clicked() {
        apply_presets(app, &form);
    }
    app.guide_presets = form;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Size;

    #[test]
    fn the_form_counts_from_the_ruler_origin() {
        let mut app = App::headless();
        app.set_ruler_origin(Point::new(10.0, 20.0));
        let form = GuideForm {
            kind: GuideKind::Horizontal,
            x: 0.0,
            y: 5.0,
            angle: 0.0,
        };
        assert_eq!(form.line(&app), GuideLine::Horizontal { y: 25.0 });
        let mut back = GuideForm::default();
        back.load(&app, &GuideLine::Vertical { x: 13.0 });
        assert_eq!(back.kind, GuideKind::Vertical);
        assert!((back.x - 3.0).abs() < 1e-9);
    }

    /// Shift+click in the guideline list (#2883).
    #[test]
    fn shift_click_selects_the_guidelines_listed_between() {
        // The list shows guidelines 1, 3, 4, 6 (the others of another type).
        let shown = [1, 3, 4, 6];
        assert_eq!(shift_range(&shown, &[3], 6, false), Some(vec![4, 6, 3]));
        assert_eq!(shift_range(&shown, &[6], 1, false), Some(vec![1, 3, 4, 6]));
        // Ctrl keeps the others selected.
        assert_eq!(shift_range(&shown, &[0, 4], 6, true), Some(vec![0, 6, 4]));
        // No anchor in the list: nothing to range from.
        assert_eq!(shift_range(&shown, &[], 4, false), None);
        assert_eq!(shift_range(&shown, &[2], 4, false), None);
    }

    #[test]
    fn named_presets_add_their_lines() {
        let size = Size::new(210.0, 297.0);
        let margins = preset_lines(NamedPreset::OneInchMargins, size, 0.0);
        assert_eq!(margins.len(), 4);
        assert!(margins.contains(&GuideLine::Vertical { x: 210.0 - 25.4 }));
        let bleed = preset_lines(NamedPreset::BleedArea, size, 3.0);
        assert!(bleed.contains(&GuideLine::Vertical { x: -3.0 }));
        assert!(bleed.contains(&GuideLine::Horizontal { y: 300.0 }));
        let news = preset_lines(NamedPreset::ThreeColumnNewsletter, size, 0.0);
        // Four margins and four column edges between them.
        assert_eq!(news.len(), 8);
        let upper = preset_lines(NamedPreset::UpperLeftGrid, size, 0.0);
        assert!(upper.iter().all(|l| match l {
            GuideLine::Vertical { x } => *x <= 105.0 + 1e-9,
            GuideLine::Horizontal { y } => *y >= 148.5 - 1e-9,
            _ => false,
        }));
    }

    #[test]
    fn user_defined_columns_sit_between_the_margins() {
        let mut app = App::headless();
        let size = app.page_size();
        let form = PresetForm {
            user_defined: true,
            margins: true,
            margin_left: 10.0,
            margin_right: 10.0,
            columns: true,
            column_count: 2,
            column_gutter: 10.0,
            ..PresetForm::default()
        };
        apply_presets(&mut app, &form);
        let xs: Vec<f64> = app
            .page_guides()
            .iter()
            .filter_map(|g| match g.line {
                GuideLine::Vertical { x } => Some(x),
                _ => None,
            })
            .collect();
        let mid = size.width / 2.0;
        assert!(xs.iter().any(|x| (x - (mid - 5.0)).abs() < 1e-9), "{xs:?}");
        assert!(xs.iter().any(|x| (x - (mid + 5.0)).abs() < 1e-9), "{xs:?}");
        // Applying twice adds nothing new.
        let n = app.page_guides().len();
        apply_presets(&mut app, &form);
        assert_eq!(app.page_guides().len(), n);
    }
}
