//! The screenshots of the Help: each dialog, options page and docker
//! drawn headlessly in English on a small demo drawing, rasterised in
//! software from egui's meshes and cropped to the window.
//!
//! `scripts/help/help_shots.sh` runs `cargo test -p tracedraw help_shots -- --ignored`
//! with `HELP_SHOTS` set to the output folder (`docs/help/img`). The
//! images are named after the Help topic they illustrate (see
//! docs/behavior/help.md).

use crate::app::{App, DockerTab};
use crate::soft_canvas::{Canvas, Textures};
use crate::ui::dialogs::{Dialog, OptionsPage};
use egui::epaint::Primitive;

impl Canvas {
    /// The box of the pixels drawn at all (a window and its shadow).
    fn drawn_box(&self) -> Option<(usize, usize, usize, usize)> {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.px[y * self.w + x][3] > 0.02 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
    }

    /// The panel's height without the empty rows at its bottom.
    fn used_height(&self, from: usize) -> usize {
        let row = |y: usize| &self.px[y * self.w..(y + 1) * self.w];
        let last = row(self.h - 1).to_vec();
        let mut y = self.h - 1;
        while y > from
            && row(y)
                .iter()
                .zip(&last)
                .all(|(a, b)| (a[0] - b[0]).abs() < 0.01)
        {
            y -= 1;
        }
        (y + 14).min(self.h)
    }

    pub(crate) fn save(&self, path: &std::path::Path, (x0, y0, x1, y1): (usize, usize, usize, usize)) {
        let mut img = image::RgbaImage::new((x1 - x0) as u32, (y1 - y0) as u32);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = self.px[y * self.w + x];
                let a = p[3];
                let un = |c: f32| {
                    if a > 0.0 {
                        (c / a * 255.0).round().clamp(0.0, 255.0) as u8
                    } else {
                        0
                    }
                };
                img.put_pixel(
                    (x - x0) as u32,
                    (y - y0) as u32,
                    image::Rgba([un(p[0]), un(p[1]), un(p[2]), (a * 255.0).round() as u8]),
                );
            }
        }
        let file = std::fs::File::create(path).unwrap();
        let enc = image::codecs::png::PngEncoder::new_with_quality(
            std::io::BufWriter::new(file),
            image::codecs::png::CompressionType::Best,
            image::codecs::png::FilterType::Adaptive,
        );
        image::ImageEncoder::write_image(
            enc,
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    }
}

/// A canvas overlay rasterised for a test: what `body` paints on a
/// `w` x `h` point area at `ppp` device pixels per point, read back as
/// 8-bit RGB over black.
pub(crate) struct Raster {
    canvas: Canvas,
}

impl Raster {
    /// The device pixel at column `x`, row `y`.
    pub(crate) fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let p = self.canvas.px[y * self.canvas.w + x];
        [p[0], p[1], p[2]].map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8)
    }

    pub(crate) fn save(&self, path: &std::path::Path) {
        self.canvas.save(path, (0, 0, self.canvas.w, self.canvas.h));
    }
}

pub(crate) fn rasterise(w: usize, h: usize, ppp: f32, body: impl FnOnce(&egui::Painter)) -> Raster {
    let ctx = egui::Context::default();
    Raster {
        canvas: crate::soft_canvas::rasterise(&ctx, &mut Textures::default(), w, h, ppp, body),
    }
}

/// What a screenshot shows.
enum Shot {
    /// A menu command that opens a dialog.
    Command(&'static str),
    /// A dialog set directly (its state built by the app).
    Dialog(fn(&mut App) -> Dialog),
    Options(OptionsPage),
    Docker(DockerTab),
}

const W: usize = 1400;
const H: usize = 1000;

/// A real-UI render used to compare the catalog with the owner's reference.
#[test]
#[ignore]
fn reference_catalog_shot() {
    let Some(dir) = std::env::var_os("REFERENCE_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("screenshot folder");
    let mut sh = Shooter::new();
    let mut app = demo_app();
    app.settings.theme = "dark".into();
    app.settings.language = "pt-BR".into();
    crate::i18n::set_language("pt-BR");
    app.show_welcome = false;
    let mut capture = None;
    for frame in 0..8 {
        capture = Some(sh.frame(&mut app, |app, ctx| {
            let id = egui::Id::new("reference_catalog_root");
            let mut ui = egui::Ui::new(
                ctx.clone(),
                id,
                egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(W as f32, H as f32),
                )),
            );
            if frame >= 3 {
                egui::Popup::open_id(
                    ctx,
                    egui::Id::new(("docker_add_menu", crate::app::DockerPlace::Right as u8)),
                );
            }
            crate::ui::root(app, &mut ui);
        }));
    }
    capture
        .expect("rendered catalog")
        .save(&dir.join("catalog-pt-BR-dark.png"), (0, 0, W, H));
}

struct Shooter {
    ctx: egui::Context,
    tex: Textures,
    time: f64,
}

impl Shooter {
    fn new() -> Self {
        let ctx = egui::Context::default();
        crate::theme::install_fonts_bundled(&ctx);
        App::setup_context(&ctx);
        Shooter {
            ctx,
            tex: Textures::default(),
            time: 0.0,
        }
    }

    fn frame(&mut self, app: &mut App, body: impl FnMut(&mut App, &egui::Context)) -> Canvas {
        self.frame_sized(app, [W, H], body)
    }

    fn frame_sized(
        &mut self,
        app: &mut App,
        [width, height]: [usize; 2],
        mut body: impl FnMut(&mut App, &egui::Context),
    ) -> Canvas {
        self.time += 0.5;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width as f32, height as f32),
            )),
            time: Some(self.time),
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            crate::ui::apply_theme(&ctx, &crate::settings::effective_theme(&app.settings));
            crate::ui::apply_shadows(&ctx, app.settings.ui_shadows);
            body(app, &ctx);
        });
        self.tex.apply(&out.textures_delta);
        let shapes = std::mem::take(&mut out.shapes);
        let prims = self.ctx.tessellate(shapes, out.pixels_per_point);
        let mut c = Canvas::new(width, height);
        c.paint(&self.tex, &prims);
        for id in &out.textures_delta.free {
            self.tex.0.remove(id);
        }
        out.textures_delta.clear();
        c
    }
}

/// A drawing to show: a filled rectangle, an ellipse, a line of text
/// and a small generated bitmap, the rectangle selected.
fn demo_app() -> App {
    use tracedraw_core::geometry::{Point, Rect};
    use tracedraw_core::{Color, Fill, ShapeKind};
    let mut app = App::headless();
    crate::i18n::set_language("en");
    let rect = app.new_shape(ShapeKind::Rect {
        rect: Rect::new(30.0, 40.0, 110.0, 100.0),
        radius: 0.0,
        corners: None,
    });
    let _ = app.new_shape(ShapeKind::Ellipse {
        rect: Rect::new(120.0, 50.0, 180.0, 110.0),
        arc: None,
    });
    let _ = app.new_shape(ShapeKind::Text {
        spans: vec![tracedraw_core::TextSpan::new(
            "Sample text",
            "Selawik",
            24.0,
        )],
        origin: Point::new(30.0, 150.0),
        frame: None,
        align: Default::default(),
        para: Default::default(),
        on_path: None,
    });
    if let Some(id) = rect {
        app.select(vec![id]);
        app.apply_fill(Fill::Solid(Color::rgb8(70, 130, 220)));
    }
    app
}

fn demo_bitmap(app: &mut App) {
    let img = image::RgbaImage::from_fn(96, 64, |x, y| {
        image::Rgba([(x * 2 + 40) as u8, (y * 3 + 60) as u8, 180, 255])
    });
    if let Some(id) = app.place_image(img, Some("Demo".into())) {
        app.select(vec![id]);
    }
}

/// A product shot for Remove Background: an orange ball with a soft
/// shadowed rim and a highlight, on a light backdrop that darkens toward
/// the bottom.
fn demo_photo(app: &mut App) {
    let img = image::RgbaImage::from_fn(240, 180, |x, y| {
        let (dx, dy) = (x as f32 - 120.0, y as f32 - 86.0);
        let r = (dx * dx + dy * dy).sqrt();
        let back = 238.0 - y as f32 * 0.25;
        let ball = |shade: f32| [255.0 * shade, 140.0 * shade, 30.0 * shade];
        let shade = (1.0 - r / 120.0).clamp(0.55, 1.0);
        let hi = (1.0 - ((dx + 22.0).powi(2) + (dy + 24.0).powi(2)).sqrt() / 26.0).max(0.0);
        let c = ball(shade);
        let c = [
            c[0] + (255.0 - c[0]) * hi,
            c[1] + (255.0 - c[1]) * hi,
            c[2] + (255.0 - c[2]) * hi,
        ];
        let a = (60.0 - r).clamp(0.0, 1.0);
        let px = |i: usize| (c[i] * a + back * (1.0 - a)).round() as u8;
        image::Rgba([px(0), px(1), px(2), 255])
    });
    if let Some(id) = app.place_image(img, Some("Photo".into())) {
        app.select(vec![id]);
    }
}

/// The screenshots: file name (the topic, `/` and `#` as `-`), what to
/// show and whether a bitmap is selected first.
fn shots() -> Vec<(String, Shot, bool)> {
    use OptionsPage as P;
    let mut v: Vec<(String, Shot, bool)> = Vec::new();
    let name = |t: &str| t.replace(['/', '#'], "-");
    let cmd = [
        ("menu.file.new", false),
        ("menu.file.new_from_template", false),
        ("menu.file.save_as", false),
        ("menu.file.document_properties", false),
        ("menu.file.export", false),
        ("menu.file.print", false),
        ("menu.file.print_merge_create", false),
        ("menu.file.preflight", false),
        ("menu.file.publish_to_pdf", false),
        ("menu.edit.paste_special", false),
        ("menu.layout.insert_page", false),
        ("menu.layout.rename_page", false),
        ("menu.layout.go_to_page", false),
        ("menu.layout.page_size", false),
        ("menu.layout.page_number_settings", false),
        ("menu.table.create_new_table", false),
        ("menu.object.create_pattern", false),
        ("menu.object.insert_barcode", false),
        ("menu.object.insert_flare", false),
        ("menu.object.transform_each", false),
        ("menu.bitmaps.convert_to_bitmap", false),
        ("menu.bitmaps.straighten_image", true),
        ("menu.bitmaps.resample", true),
        ("menu.bitmaps.inflate_manual", true),
        ("menu.bitmaps.mode_bw", true),
        ("menu.bitmaps.mode_duotone", true),
        ("menu.bitmaps.mode_paletted", true),
        ("menu.bitmaps.trace_logo", true),
        ("menu.bitmaps.remove_background_local", true),
        ("menu.text.tabs", false),
        ("menu.text.columns", false),
        ("menu.text.bullets", false),
        ("menu.text.drop_cap", false),
        ("menu.text.text_statistics", false),
        ("menu.text.spell_check", false),
        ("menu.text.custom_hyphens", false),
        ("menu.tools.border_and_grommet", false),
        ("menu.tools.color_management", false),
        ("menu.tools.font_manager", false),
        ("menu.tools.tracecut", false),
        ("menu.tools.time_tracker", false),
        ("menu.help.about", false),
    ];
    for (k, bmp) in cmd {
        v.push((k.to_string(), Shot::Command(k), bmp));
    }
    // The Palette Editor on a palette of the user's, several colours
    // selected (#2138).
    v.push((
        name("color/palettes#palette-editor"),
        Shot::Dialog(|app| {
            let Some(i) = app.new_palette("Brand colors") else {
                return Dialog::None;
            };
            if let Some(p) = app.palettes.get_mut(i) {
                p.colors = (0..20u16)
                    .map(|k| {
                        let c = tracedraw_core::Color::rgb8(
                            (30 + k * 11) as u8,
                            (180 - k * 7) as u8,
                            (90 + k * 37 % 160) as u8,
                        );
                        (format!("Color {}", k + 1), c)
                    })
                    .collect();
            }
            app.rebuild_palette();
            let mut st = crate::ui::palette_editor::PaletteEditorState::on(i);
            st.draft = app.palette_draft(i);
            st.selected = vec![3, 4, 5, 9];
            st.anchor = Some(3);
            Dialog::PaletteEditor(st)
        }),
        false,
    ));
    // A picture dropped on a palette: how many of its colours (#2137).
    v.push((
        name("color/palettes#picture-colors"),
        Shot::Dialog(|app| {
            let Some(i) = app.new_palette("Brand colors") else {
                return Dialog::None;
            };
            if app.open_picture_colors(crate::ui::picture_colors::PaletteTarget::Palette(i)) {
                std::mem::replace(&mut app.dialog, Dialog::None)
            } else {
                Dialog::None
            }
        }),
        true,
    ));
    v.push((
        name("objects/objects-and-layers#rename"),
        Shot::Dialog(|app| match app.selection.first().copied() {
            Some(shape) => Dialog::RenameObject {
                shape,
                name: "Rectangle".into(),
            },
            None => Dialog::None,
        }),
        false,
    ));
    v.push((
        name("color/fills#edit-fill"),
        Shot::Dialog(|app| {
            app.apply_fill(tracedraw_core::Fill::linear(
                tracedraw_core::Color::rgb8(220, 30, 90),
                tracedraw_core::Color::rgb8(40, 90, 200),
                0.0,
            ));
            app.open_edit_fill();
            std::mem::replace(&mut app.dialog, Dialog::None)
        }),
        false,
    ));
    v.push((
        name("lines-shapes/outlines#outline-pen"),
        Shot::Dialog(|app| {
            app.open_outline_pen();
            std::mem::replace(&mut app.dialog, Dialog::None)
        }),
        false,
    ));
    v.push((
        name("lines-shapes/shape-tool#align-nodes"),
        Shot::Dialog(|_| Dialog::NodeAlign {
            horizontal: true,
            vertical: true,
        }),
        false,
    ));
    v.push((
        name("text/writing-tools#change-case"),
        Shot::Dialog(|_| Dialog::ChangeCase(crate::ops2::CaseMode::Sentence)),
        false,
    ));
    v.push((
        name("text/writing-tools#encode"),
        Shot::Dialog(|_| Dialog::Encode(Default::default())),
        false,
    ));
    v.push((
        name("objects/shelf#remove"),
        Shot::Dialog(|_| Dialog::ConfirmShelfRemove {
            uid: 1,
            name: "Logo".into(),
            dont_ask: false,
        }),
        false,
    ));
    v.push((
        name("file-formats/publish-pdf#password"),
        Shot::Dialog(|_| {
            Dialog::PdfPassword(crate::ui::pdf_password::PdfPasswordState {
                path: "brochure.pdf".into(),
                import: false,
                password: String::new(),
                wrong: false,
                focused_once: true,
            })
        }),
        false,
    ));
    v.push((
        name("templates-styles/object-styles#document-defaults"),
        Shot::Dialog(|_| {
            Dialog::ChangeDefaults(crate::ui::defaults_dialog::State {
                change: crate::defaults::DefaultChange::Fill(tracedraw_core::Fill::Solid(
                    tracedraw_core::Color::rgb8(70, 130, 220),
                )),
                kinds: [true, false, false],
                dont_ask: false,
            })
        }),
        false,
    ));
    v.push((
        name("effects/bitmap-effects"),
        Shot::Dialog(|app| {
            crate::ui::effect_dialog::choose_effect(app, "gaussian_blur");
            std::mem::replace(&mut app.dialog, Dialog::None)
        }),
        true,
    ));
    v.push((
        name("customize/reset-settings"),
        Shot::Dialog(|_| Dialog::ConfirmResetSettings),
        false,
    ));
    v.push((
        name("get-started/open-and-save#closing"),
        Shot::Dialog(|_| Dialog::ConfirmClose),
        false,
    ));
    // Text > Proofing > Autocorrect: the Autocorrect tab of
    // Options > Text.
    v.push((
        name("text/writing-tools#autocorrect"),
        Shot::Dialog(|app| {
            app.options_page = crate::ui::dialogs::OptionsPage::Text;
            app.options_text_tab = crate::ui::options::AUTOCORRECT_TAB;
            Dialog::Options
        }),
        false,
    ));
    for s in [
        crate::ui::options::OptionsSet::App,
        crate::ui::options::OptionsSet::Customization,
        crate::ui::options::OptionsSet::Tools,
        crate::ui::options::OptionsSet::Global,
        crate::ui::options::OptionsSet::Workspaces,
        crate::ui::options::OptionsSet::Document,
    ] {
        for p in s.pages() {
            v.push((
                name(crate::help::options_topic(*p)),
                Shot::Options(*p),
                false,
            ));
        }
    }
    for t in DockerTab::ALL {
        let _ = P::General;
        v.push((name(crate::help::docker_topic(t)), Shot::Docker(t), false));
    }
    v
}

/// Draw every screenshot into `$HELP_SHOTS` (run by `scripts/help/help_shots.sh`).
#[test]
#[ignore]
fn help_shots() {
    let Some(dir) = std::env::var_os("HELP_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut made = Vec::new();
    let mut missed = Vec::new();
    let only: Vec<String> = std::env::var("HELP_SHOTS_ONLY")
        .map(|v| v.split(',').map(str::to_string).collect())
        .unwrap_or_default();
    for (file, shot, bitmap) in shots() {
        if !only.is_empty() && !only.iter().any(|o| file.starts_with(o.as_str())) {
            continue;
        }
        eprintln!("shot {file}");
        let mut sh = Shooter::new();
        let mut app = demo_app();
        if matches!(shot, Shot::Command("menu.bitmaps.remove_background_local")) {
            demo_photo(&mut app);
        } else if bitmap {
            demo_bitmap(&mut app);
        }
        let mut file = file;
        match &shot {
            Shot::Command(k) => {
                let mut ran = false;
                sh.frame(&mut app, |app, ctx| {
                    ran = crate::ui::menus::run_command(app, ctx, k)
                });
                let topic = crate::help::dialog_topic(&app.dialog, app.options_page);
                if !ran || matches!(app.dialog, Dialog::None) {
                    missed.push(format!("{k}: no dialog"));
                    continue;
                }
                file = topic.replace(['/', '#'], "-");
            }
            Shot::Dialog(f) => app.dialog = f(&mut app),
            Shot::Options(p) => {
                app.options_page = *p;
                app.dialog = Dialog::Options;
            }
            Shot::Docker(t) => {
                app.show_dockers = true;
                if !app.open_dockers.contains(t) {
                    app.open_dockers.push(*t);
                }
                app.docker_tab = *t;
            }
        }
        let docker = matches!(shot, Shot::Docker(_));
        let mut canvas = None;
        for _ in 0..8 {
            canvas = Some(sh.frame(&mut app, |app, ctx| {
                if docker {
                    let rect =
                        egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(340.0, 940.0));
                    let id = egui::Id::new("help_shot_docker");
                    let mut ui = egui::Ui::new(
                        ctx.clone(),
                        id,
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layer_id(egui::LayerId::new(egui::Order::Middle, id)),
                    );
                    ui.painter()
                        .rect_filled(rect, 0.0, crate::theme::Tokens::field());
                    crate::ui::dockers::dockers(app, &mut ui, crate::app::DockerPlace::Right);
                } else {
                    crate::ui::dialogs::show(app, ctx);
                }
            }));
            if !docker && matches!(app.dialog, Dialog::None) {
                break;
            }
        }
        let Some(c) = canvas else { continue };
        let area = if docker {
            Some((0, 0, 340, c.used_height(120)))
        } else {
            c.drawn_box()
        };
        let Some(area) = area else {
            missed.push(format!("{file}: nothing drawn"));
            continue;
        };
        let path = dir.join(format!("{file}.png"));
        c.save(&path, area);
        made.push(file);
    }
    let list = made.join("\n") + "\n";
    std::fs::write(dir.join("shots.txt"), list).unwrap();
    eprintln!("{} screenshots; not made: {missed:#?}", made.len());
}

/// Every tool icon on a toolbox-like panel, light and dark, at 1x and
/// 2x pixels per point, into `$ICON_SHEET` (a check of the icon style
/// by eye; see docs/behavior/icons.md).
#[test]
#[ignore]
fn icon_sheet() {
    let Some(dir) = std::env::var_os("ICON_SHEET") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    use crate::tools::Tool;
    let cols = 8;
    let rows = Tool::ALL.len().div_ceil(cols);
    let cell = 32.0;
    let icon = 22.0;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        crate::theme::set_theme(theme);
        for ppp in [1.0f32, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(ppp);
            let w = (cols as f32 * cell) as usize;
            let h = (rows as f32 * cell) as usize;
            let mut tex = Textures::default();
            let mut canvas = None;
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(w as f32, h as f32),
                    )),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let painter = ui.painter();
                    let all =
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w as f32, h as f32));
                    painter.rect_filled(all, 0.0, crate::theme::Tokens::panel());
                    for (i, t) in Tool::ALL.iter().enumerate() {
                        let (c, r) = ((i % cols) as f32, (i / cols) as f32);
                        let center = egui::pos2((c + 0.5) * cell, (r + 0.5) * cell);
                        let rect = egui::Rect::from_center_size(center, egui::Vec2::splat(icon));
                        crate::ui::icons::draw(painter, rect, *t, crate::theme::Tokens::icon());
                    }
                });
                tex.apply(&out.textures_delta);
                let shapes = std::mem::take(&mut out.shapes);
                let mut prims = ctx.tessellate(shapes, out.pixels_per_point);
                for p in &mut prims {
                    p.clip_rect = egui::Rect::from_min_max(
                        (p.clip_rect.min.to_vec2() * ppp).to_pos2(),
                        (p.clip_rect.max.to_vec2() * ppp).to_pos2(),
                    );
                    if let Primitive::Mesh(m) = &mut p.primitive {
                        for v in &mut m.vertices {
                            v.pos = (v.pos.to_vec2() * ppp).to_pos2();
                        }
                    }
                }
                let (pw, ph) = ((w as f32 * ppp) as usize, (h as f32 * ppp) as usize);
                let mut c = Canvas::new(pw, ph);
                c.paint(&tex, &prims);
                out.textures_delta.clear();
                canvas = Some((c, pw, ph));
            }
            let (c, pw, ph) = canvas.unwrap();
            let name = format!("icons_{}_{}x.png", theme.id(), ppp as u32);
            c.save(&dir.join(name), (0, 0, pw, ph));
        }
    }
    crate::theme::set_theme(crate::theme::Theme::Light);
}

#[test]
#[ignore]
fn scratch_196_window() {
    let dir = std::path::PathBuf::from(
        "/tmp/claude-0/-home-claude/ecd2ad2c-4fd8-5343-ab00-e2a436bfbe5e/scratchpad/v196",
    );
    std::fs::create_dir_all(&dir).unwrap();
    for lang in ["en", "de", "ru", "pt-BR"] {
        let mut sh = Shooter::new();
        let mut app = demo_app();
        crate::i18n::set_language(lang);
        app.show_welcome = false;
        app.show_dockers = true;
        app.docker_tab = DockerTab::Properties;
        app.settings.properties_closed.clear();
        let sel = app.selection.clone();
        for (tag, s) in [("none", Vec::new()), ("rect", sel)] {
            app.select(s);
            let mut c = None;
            for _ in 0..4 {
                sh.time += 0.5;
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(W as f32, H as f32),
                    )),
                    time: Some(sh.time),
                    ..Default::default()
                };
                let mut out = sh.ctx.run_ui(input, |ui| crate::ui::root(&mut app, ui));
                sh.tex.apply(&out.textures_delta);
                let shapes = std::mem::take(&mut out.shapes);
                let prims = sh.ctx.tessellate(shapes, out.pixels_per_point);
                let mut cv = Canvas::new(W, H);
                cv.paint(&sh.tex, &prims);
                out.textures_delta.clear();
                c = Some(cv);
            }
            c.unwrap()
                .save(&dir.join(format!("{lang}_{tag}.png")), (0, 0, W, H));
        }
    }
    crate::i18n::set_language("en");
}

/// Render the live toolbar controls, including the selected-text property bar.
#[test]
#[ignore]
fn reference_catalog_shot_toolbar() {
    let Some(dir) = std::env::var_os("REFERENCE_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("screenshot folder");
    let mut sh = Shooter::new();
    let mut app = demo_app();
    if let Some(id) = app.new_shape(tracedraw_core::ShapeKind::Text {
        spans: vec![tracedraw_core::TextSpan::new("Sample", "Arial", 12.0)],
        origin: tracedraw_core::geometry::Point::new(30.0, 150.0),
        frame: None,
        align: Default::default(),
        para: Default::default(),
        on_path: None,
    }) {
        app.select(vec![id]);
    }
    app.settings.theme = "dark".into();
    app.settings.language = "pt-BR".into();
    crate::i18n::set_language("pt-BR");
    app.show_welcome = false;
    app.show_zoom_toolbar = true;
    app.settings.colored_icons = true;
    let mut capture = None;
    for _ in 0..6 {
        capture = Some(sh.frame(&mut app, |app, ctx| {
            let mut ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::new("reference_toolbar_root"),
                egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(W as f32, H as f32),
                )),
            );
            crate::ui::root(app, &mut ui);
        }));
    }
    capture
        .expect("rendered toolbar")
        .save(&dir.join("toolbar-pt-BR-dark.png"), (0, 0, W, 180));
}

/// Every changed icon at native 16/24/48 px, on both backgrounds and states.
#[test]
#[ignore]
fn reference_icon_matrix_shots() {
    let Some(dir) = std::env::var_os("REFERENCE_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("screenshot folder");
    for theme in ["light", "dark"] {
        for colored in [false, true] {
            for side in [16.0, 24.0, 48.0] {
                let mut sh = Shooter::new();
                let mut app = demo_app();
                app.settings.theme = theme.into();
                app.settings.colored_icons = colored;
                let mut capture = None;
                for _ in 0..3 {
                    capture = Some(sh.frame(&mut app, |app, ctx| {
                        crate::ui::icons::set_colored(app.settings.colored_icons);
                        let painter = ctx.layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("icon_matrix"),
                        ));
                        painter.rect_filled(
                            egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(W as f32, H as f32),
                            ),
                            0.0,
                            crate::theme::Tokens::panel(),
                        );
                        for (i, name) in crate::ui::reference_icons::NAMES
                            .iter()
                            .copied()
                            .chain(["selection", "freehand-selection"])
                            .enumerate()
                        {
                            let x = 12.0 + (i % 8) as f32 * 173.0;
                            let y = 12.0 + (i / 8) as f32 * 142.0;
                            painter.text(
                                egui::pos2(x, y),
                                egui::Align2::LEFT_TOP,
                                format!("{name} ({side:.0})"),
                                egui::FontId::proportional(11.0),
                                crate::theme::Tokens::text(),
                            );
                            for (offset, color) in [
                                (0.0, crate::theme::Tokens::icon()),
                                (80.0, crate::theme::Tokens::icon_off()),
                            ] {
                                let r = egui::Rect::from_min_size(
                                    egui::pos2(x + offset, y + 28.0),
                                    egui::Vec2::splat(side),
                                );
                                match name {
                                    "selection" => crate::ui::icons::draw(
                                        &painter,
                                        r,
                                        crate::tools::Tool::Pick,
                                        color,
                                    ),
                                    "freehand-selection" => crate::ui::icons::draw(
                                        &painter,
                                        r,
                                        crate::tools::Tool::FreeformPick,
                                        color,
                                    ),
                                    _ => {
                                        assert!(crate::ui::reference_icons::draw(
                                            &painter, r, name, color
                                        ));
                                    }
                                }
                            }
                        }
                    }));
                }
                capture.expect("icon matrix").save(
                    &dir.join(format!("icons-{theme}-{side:.0}-colored-{colored}.png")),
                    (0, 0, W, 720),
                );
            }
        }
    }
}

#[test]
#[ignore = "Manual rendering of the object size window"]
fn smart_size_shot() {
    use tracedraw_core::{geometry::Rect, Color, Fill, ShapeKind};
    let mut app = App::headless();
    crate::i18n::set_language("pt-BR");
    let mut circle = |r: f64, color: Color| {
        app.new_shape_styled(
            ShapeKind::Ellipse {
                rect: Rect::new(100. - r, 100. - r, 100. + r, 100. + r),
                arc: None,
            },
            |s| {
                s.stroke = None;
                s.fill = Fill::Solid(color);
            },
        )
        .unwrap()
    };
    let id = circle(2.5, Color::rgb8(34, 30, 31));
    circle(0.875, Color::rgb8(204, 37, 44));
    app.select(vec![id]);
    app.object_origin = (1, 1);
    app.view = crate::view::View::new(36., egui::pos2(205. - 3600., 220. + 3600.));
    app.scale_locked = true;
    app.units = crate::app::Units::Millimeters;
    app.dialog = crate::ui::dialogs::object_size_dialog(&app).unwrap();
    let mut shooter = Shooter::new();
    app.settings.language = "pt-BR".into();
    crate::i18n::set_language("pt-BR");
    for _ in 0..6 {
        let shot = shooter.frame_sized(&mut app, [800, 440], |app, ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            crate::canvas::draw_canvas(app, &painter, ctx.content_rect());
            crate::ui::dialogs::show(app, ctx);
        });
        if let Some(file) = std::env::var_os("SIZE_SHOT") {
            shot.save(std::path::Path::new(&file), (0, 0, 800, 440));
        }
    }
}

#[test]
#[ignore = "Render the reference mirror controls and canvas in Portuguese"]
fn reference_mirror_shot() {
    use crate::ui::reference_mirror as mirror;
    use tracedraw_core::{BezPath, Color, Fill, ShapeKind};
    let mut shooter = Shooter::new();
    let mut app = App::headless();
    app.settings.language = "pt-BR".into();
    crate::i18n::set_language("pt-BR");
    app.settings.theme = "dark".into();
    app.show_welcome = false;
    let mut add = |path: BezPath, color| {
        app.new_shape_styled(ShapeKind::Path { path, closed: true }, |s| {
            s.fill = Fill::Solid(color);
            s.stroke = Some(tracedraw_core::Stroke::new(Color::rgb8(60, 40, 48), 0.18));
        })
        .unwrap()
    };
    let mut base = BezPath::new();
    base.move_to((15., 40.));
    base.line_to((15., 15.));
    base.curve_to((45., 17.), (119., 28.), (119., 50.));
    base.curve_to((119., 72.), (45., 83.), (15., 85.));
    base.line_to((15., 60.));
    base.curve_to((30., 78.), (36., 50.), (48., 51.));
    base.line_to((86., 54.));
    base.line_to((86., 46.));
    base.line_to((48., 49.));
    base.curve_to((36., 50.), (30., 22.), (15., 40.));
    base.close_path();
    add(base, Color::rgb8(255, 193, 12));
    let mut detail = BezPath::new();
    detail.move_to((16., 16.));
    detail.line_to((16., 27.));
    detail.curve_to((29., 29.), (40., 30.), (64., 23.));
    detail.curve_to((43., 19.), (30., 17.), (16., 16.));
    detail.close_path();
    let pink = Color::rgb8(230, 0, 127);
    let a = add(detail, pink);
    let mut dot = BezPath::new();
    dot.move_to((87., 35.));
    dot.curve_to((84., 29.), (97., 33.), (103., 39.));
    dot.curve_to((92., 37.), (88., 37.), (87., 35.));
    dot.close_path();
    let b = add(dot, pink);
    app.select(vec![a, b]);
    app.view = crate::view::View::new(5., egui::pos2(10., 550.));
    mirror::open(&mut app);
    mirror::pick_fixture(&mut app);
    for _ in 0..4 {
        let shot = shooter.frame_sized(&mut app, [1040, 620], |app, ctx| {
            let rect = egui::Rect::from_min_max(egui::pos2(0., 42.), egui::pos2(700., 620.));
            let painter = ctx
                .layer_painter(egui::LayerId::background())
                .with_clip_rect(rect);
            crate::canvas::draw_canvas(app, &painter, rect);
            mirror::paint(app, &painter);
            egui::Area::new(egui::Id::new("mirror bar shot"))
                .fixed_pos(egui::Pos2::ZERO)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_min_width(1030.);
                        ui.horizontal(|ui| mirror::controls(app, ui, true));
                    });
                    mirror::overlay(app, ui, rect);
                });
            egui::Area::new(egui::Id::new("mirror docker shot"))
                .fixed_pos(egui::pos2(700., 42.))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(324.);
                        ui.set_min_height(570.);
                        crate::ui::transform_docker::transformations(app, ui);
                    });
                });
        });
        if let Some(file) = std::env::var_os("MIRROR_SHOT") {
            shot.save(std::path::Path::new(&file), (0, 0, 1040, 620));
        }
    }
}

#[test]
#[ignore = "manual color docker screenshot"]
fn dock_color_v2_shot() {
    use tracedraw_core::{Color, Fill, ShapeKind};
    let mut app = App::headless();
    crate::i18n::set_language("pt-BR");
    let id = app
        .new_shape(ShapeKind::Rect {
            rect: tracedraw_core::Rect::new(0., 0., 10., 10.),
            radius: 0.,
            corners: None,
        })
        .expect("rect");
    app.select(vec![id]);
    app.settings.language = "pt-BR".into();
    app.settings.theme = "dark".into();
    app.color_docker.live = true;
    app.color_docker.harmonies = true;
    app.color_docker.harmony_rule = crate::palette_gen::Rule::Analogous;
    for rgb in [
        [220, 190, 160],
        [132, 110, 210],
        [70, 80, 190],
        [0, 120, 220],
        [70, 134, 160],
        [110, 230, 200],
        [0, 97, 86],
        [38, 165, 154],
    ] {
        app.apply_fill(Fill::Solid(Color::rgb8(rgb[0], rgb[1], rgb[2])));
    }
    let mut shooter = Shooter::new();
    for frame in 0..4 {
        if frame == 0 {
            app.apply_fill(Fill::Solid(Color::rgb8(0, 97, 86)));
        } else if frame == 1 {
            app.apply_fill(Fill::Solid(Color::rgb8(38, 165, 154)));
        }
        let shot = shooter.frame_sized(&mut app, [340, 850], |app, ctx| {
            egui::Area::new(egui::Id::new("color screenshot"))
                .fixed_pos(egui::Pos2::ZERO)
                .show(ctx, |ui| {
                    egui::Frame::central_panel(ui.style()).show(ui, |ui| {
                        ui.set_width(324.0);
                        ui.set_min_height(834.0);
                        ui.label("Cor");
                        ui.separator();
                        crate::ui::color_docker::color(app, ui);
                    });
                });
        });
        if let Some(file) = std::env::var_os("COLOR_DOCK_SHOT") {
            shot.save(std::path::Path::new(&file), (0, 0, 340, 850));
        }
    }
}

#[test]
#[ignore]
fn motion_preview_shot() {
    crate::i18n::with_thread_language("pt-BR", motion_shots_in_portuguese);
}

fn motion_shots_in_portuguese() {
    use crate::ui::motion;
    use tracedraw_core::{BezPath, Color, Fill, ShapeKind};
    let mut app = App::headless();
    app.settings.language = "pt-BR".into();
    app.settings.theme = "dark".into();
    app.show_welcome = false;
    let mut gear = |x: f64, teeth: usize, color, name: &str| {
        let mut path = BezPath::new();
        for i in 0..teeth * 4 {
            let angle = i as f64 * std::f64::consts::TAU / (teeth * 4) as f64;
            let r = teeth as f64 * 1.55 + if i % 4 < 2 { 2.5 } else { -2.5 };
            let pt = (x + r * angle.cos(), 148.0 + r * angle.sin());
            if i == 0 {
                path.move_to(pt);
            } else {
                path.line_to(pt);
            }
        }
        path.close_path();
        for i in 0..64 {
            let a = -(i as f64) * std::f64::consts::TAU / 64.;
            let pt = (x + 10. * a.cos(), 148. + 10. * a.sin());
            if i == 0 {
                path.move_to(pt);
            } else {
                path.line_to(pt);
            }
        }
        path.close_path();
        app.new_shape_styled(ShapeKind::Path { path, closed: true }, |s| {
            s.name = Some(name.to_owned());
            s.fill = Fill::Solid(color);
        })
        .unwrap()
    };
    let a = gear(43., 20, Color::rgb8(0, 166, 160), "Motor");
    let b = gear(136., 40, Color::rgb8(238, 147, 25), "Saída");
    app.select(vec![a]);
    motion::command(&mut app, "menu.anim.spin");
    app.select(vec![b, a]);
    motion::command(&mut app, "menu.anim.gear");
    let mut shooter = Shooter::new();
    let dir = std::path::PathBuf::from(std::env::var("MOTION_SHOTS").unwrap());
    app.show_dockers = false;
    for view in ["motor", "gear", "menu", "arm"] {
        app.select(vec![if view == "motor" { a } else { b }]);
        motion::command(
            &mut app,
            if view == "gear" {
                "menu.anim.rig"
            } else {
                "menu.anim.keys"
            },
        );
        if view == "arm" {
            app = App::headless();
            app.settings.language = "pt-BR".into();
            app.settings.theme = "dark".into();
            app.show_welcome = false;
            app.show_dockers = false;
            let mut bar = |x: f64, color| {
                app.new_shape_styled(
                    ShapeKind::Rect {
                        rect: tracedraw_core::geometry::Rect::new(x, 140., x + 70., 156.),
                        radius: 6.,
                        corners: None,
                    },
                    |s| s.fill = Fill::Solid(color),
                )
                .unwrap()
            };
            let first = bar(35., Color::rgb8(45, 158, 250));
            let second = bar(105., Color::rgb8(238, 147, 25));
            app.select(vec![first, second]);
            motion::command(&mut app, "menu.anim.arm");
        }
        for i in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1500., 940.),
                )),
                time: Some(shooter.time),
                ..Default::default()
            };
            shooter.time += 0.2;
            let mut out = shooter.ctx.run_ui(input, |ui| {
                crate::ui::root(&mut app, ui);
                if view == "menu" {
                    egui::Window::new("Animação")
                        .fixed_pos(egui::pos2(300., 42.))
                        .show(ui.ctx(), |ui| motion::menu(&mut app, ui));
                }
            });
            shooter.tex.apply(&out.textures_delta);
            out.textures_delta.clear();
            if i == 3 {
                let prims = shooter
                    .ctx
                    .tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
                let mut canvas = Canvas::new(1500, 940);
                canvas.paint(&shooter.tex, &prims);
                canvas.save(&dir.join(format!("{view}.png")), (0, 0, 1500, 940));
            }
        }
    }
}

#[test]
#[ignore = "Render the Silk Screen extension with a stepped tonal ramp"]
fn vector_screen_shot() {
    let Some(dir) = std::env::var_os("VECTOR_SHOTS") else { return };
    crate::i18n::with_thread_language("pt-BR", || {
        use tracedraw_core::{Color, Fill, ShapeKind, geometry::Rect};
        let mut app = App::headless();
        app.settings.theme = "dark".into();
        app.settings.language = "pt-BR".into();
        let mut ids = vec![];
        for i in 0..10 {
            let x = 10. + 6. * i as f64;
            ids.push(app.new_shape_styled(ShapeKind::Rect {
                rect: Rect::new(x, 10., x + 6., 42.), radius: 0., corners: None,
            }, |s| {
                let g = 240 - i * 24;
                s.fill = Fill::Solid(Color::rgb8(g,g,g));
                s.stroke = None;
            }).unwrap());
        }
        app.select(ids);
        let mut shooter = Shooter::new();
        let mut capture = None;
        for i in 0..4 {
            capture = Some(shooter.frame_sized(&mut app, [960, 900], |app, ctx| {
                if i == 0 {
                    assert!(crate::ui::menus::run_command(app, ctx, "menu.studio.vector_screen"));
                }
                crate::ui::vector_screen::show(app, ctx);
            }));
        }
        let canvas = capture.unwrap();
        canvas.save(&std::path::PathBuf::from(&dir).join("screen.png"), canvas.drawn_box().unwrap());
        app.select(vec![app.selection[0]]);
        let mut shooter = Shooter::new();
        let mut capture = None;
        for i in 0..4 {
            capture = Some(shooter.frame_sized(&mut app, [960, 900], |app, ctx| {
                if i == 0 {
                    assert!(crate::ui::menus::run_command(app, ctx, "repeat.sun"));
                }
                crate::ui::vector_repeat::show(app, ctx);
            }));
        }
        let canvas = capture.unwrap();
        canvas.save(&std::path::PathBuf::from(&dir).join("repeat.png"), canvas.drawn_box().unwrap());
        let mut shooter = Shooter::new();
        let mut capture = None;
        for i in 0..4 {
            capture = Some(shooter.frame_sized(&mut app, [960, 900], |app, ctx| {
                if i == 0 {
                    assert!(crate::ui::menus::run_command(app, ctx, "menu.studio.inspect"));
                }
                crate::ui::vector_inspect::show(app, ctx);
            }));
        }
        let canvas = capture.unwrap();
        canvas.save(&std::path::PathBuf::from(dir).join("inspect.png"), canvas.drawn_box().unwrap());
    });
}

#[test]
#[ignore = "Render mechanical construction on two selected edges"]
fn mechanical_shot() {
    let Some(dir) = std::env::var_os("VECTOR_SHOTS") else { return };
    crate::i18n::with_thread_language("pt-BR", || {
        use tracedraw_core::{ShapeKind, geometry::Rect};
        let mut app = App::headless();
        app.settings.theme = "dark".into();
        app.settings.language = "pt-BR".into();
        let id = app.new_shape(ShapeKind::Rect {
            rect: Rect::new(10., 10., 40., 30.), radius: 0., corners: None,
        }).unwrap();
        app.select(vec![id]);
        let mut shooter = Shooter::new();
        let mut capture = None;
        for i in 0..4 {
            capture = Some(shooter.frame_sized(&mut app, [960, 900], |app, ctx| {
                if i == 0 {
                    assert!(crate::ui::menus::run_command(app, ctx, "mech.circle"));
                }
                crate::ui::mechanical::show(app, ctx);
            }));
        }
        let canvas = capture.unwrap();
        canvas.save(&std::path::PathBuf::from(dir).join("mechanical.png"), canvas.drawn_box().unwrap());
    });
}

#[test]
#[ignore = "Render the Typography Hub with the bundled Selawik face"]
fn typography_shot() {
    let Some(dir) = std::env::var_os("VECTOR_SHOTS") else { return };
    crate::i18n::with_thread_language("pt-BR", || {
        let mut app = App::headless();
        app.settings.theme = "dark".into();
        app.settings.language = "pt-BR".into();
        app.text_font = "Selawik".into();
        let mut shooter = Shooter::new();
        for (key, file) in [("menu.type.hub", "hub.png"), ("menu.type.inspect", "glyphs.png"), ("menu.type.audit", "audit.png"), ("menu.type.files", "files.png"), ("type.studio", "studio.png"), ("type.studio", "glyph-editor.png"), ("type.studio", "repertoire.png"), ("type.studio", "arabic.png"), ("type.studio", "kanji.png"), ("type.studio", "egypt.png"), ("type.studio", "anchors.png"), ("type.studio", "rules.png")] {
            if matches!(file,"anchors.png"|"rules.png") && std::env::var_os("CD_TEST_ANCHORS").is_none(){continue;}
            let mut capture = None;
            for i in 0..4 {
                capture = Some(shooter.frame_sized(&mut app, if key=="type.studio" {[1420,1000]}else{[1050,840]}, |app, ctx| {
                    if i == 0 {
                        assert!(crate::ui::menus::run_command(app, ctx, key));
                        if key == "type.studio" { crate::ui::typography::sample_draft(ctx, file=="glyph-editor.png", match file {"repertoire.png"=>Some(0),"arabic.png"=>Some(9),"kanji.png"=>Some(13),"egypt.png"=>Some(25),_=>None},file=="anchors.png",file=="rules.png"); }
                    }
                    crate::ui::typography::show(app, ctx);
                }));
            }
            let canvas = capture.unwrap();
            canvas.save(&std::path::PathBuf::from(&dir).join(file), canvas.drawn_box().unwrap());
        }
    });
}
