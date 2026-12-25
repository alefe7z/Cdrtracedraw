//! Context help: which page of the user Help each dialog, options page,
//! docker and tool opens, in the language of the interface.
//!
//! A topic is a page of `docs/help/<lang>/` without the `.md`, with an
//! optional `#anchor` (an explicit `{#id}` on one of its headings, the
//! same in every language). The Help is built with
//! `scripts/help/help_site.py` and installed with the program, in a
//! `help` folder (see [`installed_dir`]); a page is
//! `<help>/<lang>/<page>.html#anchor` and opens from disk in the system
//! browser, with no network. Every language has every page (a missing
//! translation is built from the English page), so a link never breaks.
//! See docs/behavior/help.md.

use crate::app::{App, DockerTab};
use crate::tools::Tool;
use crate::ui::dialogs::{Dialog, OptionsPage};
use std::path::{Path, PathBuf};

/// The first page of the Help.
pub const HOME: &str = "index";

/// The installed Help folder, the first of these that holds an
/// `index.html`: `TRACEDRAW_HELP_DIR`, then `help` next to the program
/// (Windows, the portable zip, Linux archives), `../Resources/help` (the
/// macOS bundle) and `../share/tracedraw/help` (Linux packages).
pub fn installed_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf));
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::var_os("TRACEDRAW_HELP_DIR").filter(|d| !d.is_empty()) {
        candidates.push(PathBuf::from(d));
    }
    if let Some(dir) = exe_dir {
        candidates.push(dir.join("help"));
        candidates.push(dir.join("../Resources/help"));
        candidates.push(dir.join("../share/tracedraw/help"));
    }
    candidates
        .into_iter()
        .find(|d| d.join("index.html").is_file())
}

/// The page of `topic` in `lang` (an interface language code, such as
/// "pt-BR") inside the Help folder `dir`, and its anchor; an unknown
/// language opens the English Help.
pub fn page_in<'a>(dir: &Path, topic: &'a str, lang: &str) -> (PathBuf, Option<&'a str>) {
    let lang = if crate::i18n::LANGUAGES.iter().any(|(c, _)| *c == lang) {
        lang
    } else {
        "en"
    };
    let (page, anchor) = match topic.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (topic, None),
    };
    let page = if page.is_empty() { HOME } else { page };
    (dir.join(lang).join(format!("{page}.html")), anchor)
}

/// A `file://` address of `path` with `anchor`, for the system browser.
pub fn file_url(path: &Path, anchor: Option<&str>) -> String {
    let mut s = path.display().to_string().replace('\\', "/");
    if !s.starts_with('/') {
        // A Windows drive path: file:///C:/...
        s.insert(0, '/');
    }
    let mut url = String::from("file://");
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' => {
                url.push(b as char)
            }
            _ => url.push_str(&format!("%{b:02X}")),
        }
    }
    if let Some(a) = anchor {
        url.push('#');
        url.push_str(a);
    }
    url
}

/// The page a dialog's "?" opens. Options goes by its page.
pub fn dialog_topic(d: &Dialog, options: OptionsPage) -> &'static str {
    match d {
        Dialog::None => HOME,
        Dialog::WebNotice | Dialog::MacrosDesktopOnly | Dialog::StorageRefused(_) => HOME,
        Dialog::NewFromTemplate(_) => "templates-styles/templates#new-from-template",
        Dialog::BitmapBw(_) => "bitmaps/color-modes#black-and-white",
        Dialog::BitmapDuotone(_) => "bitmaps/color-modes#duotone",
        Dialog::BitmapPaletted(_) => "bitmaps/color-modes#paletted",
        Dialog::RemoveBackground(_) => "bitmaps/remove-background",
        Dialog::NodeAlign { .. } => "lines-shapes/shape-tool#align-nodes",
        Dialog::RenamePage { .. } => "pages-layout/pages#rename-page",
        Dialog::GoToPage { .. } => "pages-layout/pages#go-to-page",
        Dialog::PageSpacing { .. } => "pages-layout/multipage-view#page-spacing",
        Dialog::OutlineOffset { .. } => "lines-shapes/shaping#outline-offset",
        Dialog::GatherPages { .. } => "pages-layout/pages",
        Dialog::ArrangeGrid { .. } | Dialog::FillWithCopies { .. } => {
            "objects/align-distribute#grid"
        }
        Dialog::MultipagePages { .. } => "pages-layout/multipage-view#choose-pages",
        Dialog::InsertPage { .. } => "pages-layout/pages#insert-page",
        Dialog::DeletePage { .. } => "pages-layout/pages#delete-page",
        Dialog::DuplicatePage { .. } => "pages-layout/pages#duplicate-page",
        Dialog::PageSize { .. } => "pages-layout/pages#page-size",
        Dialog::ObjectSize { .. } => "objects/transforming#transformations-docker",
        Dialog::Options => options_topic(options),
        Dialog::PageNumberSettings => "pages-layout/pages#page-numbers",
        Dialog::LineStyle(_) | Dialog::OutlinePen(_) | Dialog::ArrowheadEditor(_) => {
            "lines-shapes/outlines#outline-pen"
        }
        Dialog::EditFill(_) => "color/fills#edit-fill",
        Dialog::TableCount(_) => "objects/tables",
        Dialog::OldCdrVersion { .. } | Dialog::ConfirmCdrOverwrite { .. } => {
            "get-started/open-and-save#save-as"
        }
        Dialog::DamagedFile { .. } | Dialog::OpenDrawingError(_) => "get-started/open-and-save",
        Dialog::NewRangeLayer(_) => "objects/objects-and-layers#range-pages",
        Dialog::LayerProperties(st) if st.use_page_range => {
            "objects/objects-and-layers#range-pages"
        }
        Dialog::RenameLayer { .. }
        | Dialog::LayerProperties(_)
        | Dialog::RenameObject { .. }
        | Dialog::RenameGuide { .. } => {
            "objects/objects-and-layers#rename"
        }
        Dialog::NameSymbol { .. } => "objects/symbols",
        Dialog::NudgeDistance { .. } => "pages-layout/document-options#rulers",
        Dialog::DocumentProperties(_) => "pages-layout/document-properties",
        Dialog::ConfirmClose | Dialog::ConfirmRevert => "get-started/open-and-save#closing",
        Dialog::ConfirmResetSettings => "customize/reset-settings",
        #[cfg(not(target_arch = "wasm32"))]
        Dialog::ProblemReport(_) => "welcome/about-and-updates#about",
        Dialog::Recover(_) => "get-started/open-and-save#recovery",
        Dialog::OpenNotes(_) | Dialog::MissingFonts(_) => "get-started/open-and-save#open-notes",
        Dialog::ConfirmShelfRemove { .. } => "objects/shelf#remove",
        Dialog::ConfirmPixelFlatten { .. } => "bitmaps/index",
        Dialog::HardwareAccelerationHint { .. } => "customize/options-app#general",
        Dialog::Benchmark => "customize/options-app#benchmark",
        Dialog::Plugins => "customize/plugins#manager",
        Dialog::SizesAreas(_) => "lines-shapes/dimensions#sizes-areas",
        Dialog::Export(_) => "file-formats/export",
        Dialog::Print(_) => "printing/print",
        Dialog::PrintMerge(_) => "printing/print-merge",
        Dialog::CreatePattern { .. } => "color/patterns#create-pattern",
        Dialog::CreateTable { .. } => "objects/tables#create-table",
        Dialog::TextToTable(_) => "objects/tables#convert",
        Dialog::StretchZones(_) => "objects/stretch-zones",
        Dialog::PasteSpecial(_) => "objects/paste-special",
        Dialog::Barcode(_) => "objects/barcodes",
        Dialog::Formula(_) => "objects/formulas",
        Dialog::FontMaker(_) => "text/fonts",
        Dialog::PathFx(_) => "objects/shape-generator",
        Dialog::CloneTiler(_) => "objects/step-and-repeat#tiled-copies",
        Dialog::VaryValues(_) => "objects/transforming#vary-values",
        Dialog::BatchConvert(_) => "file-formats/export#several-files",
        Dialog::Versions(_) => "file-formats/export#versions",
        Dialog::Trapping(_) => "printing/print#trapping",
        Dialog::Cloth(_) => "printing/print#cloth",
        Dialog::Approval(_) => "printing/print#approval",
        Dialog::Quote(_) => "printing/print#quote",
        Dialog::IdentifyFont(_) => "text/fonts#identify",
        Dialog::SvgCode(_) => "objects/transforming#object-code",
        Dialog::PixelArt(_) => "bitmaps/pixel-art",
        Dialog::TransformEach(_) => "objects/transforming#transform-each",
        Dialog::Flare(_) => "objects/light-flare",
        Dialog::Calendar(_) => "objects/tables",
        Dialog::Impact(_) => "objects/shape-generator",
        Dialog::ContactSheet(_) => "file-formats/import",
        Dialog::Collage(_) => "objects/clip-frames",
        Dialog::Serials(_) => "objects/serial-numbers",
        Dialog::Chart(_) => "objects/charts",
        Dialog::Pins(_) => "effects/bend-with-pins",
        Dialog::ConvertToBitmap(_) => "bitmaps/convert-to-bitmap",
        Dialog::PictureCaptions(_) => "bitmaps/picture-captions",
        Dialog::ScaleKnown(_) => "bitmaps/resample-and-straighten#other",
        Dialog::TableShapes(_) => "lines-shapes/rectangles-and-ellipses#drawing",
        Dialog::StraightenImage(_) => "bitmaps/resample-and-straighten#straighten",
        Dialog::Resample(_) => "bitmaps/resample-and-straighten#resample",
        Dialog::InflateBitmap(_) => "bitmaps/resample-and-straighten#inflate",
        Dialog::Trace(_) | Dialog::Tracing => "bitmaps/tracing",
        Dialog::CurvesToText | Dialog::CurvesToTextResult { .. } => "text/adding-text",
        Dialog::Effect(_) => "effects/bitmap-effects",
        Dialog::TextDefaults { .. } => "text/fonts",
        Dialog::CopyProperties(_) => "effects/copy-and-clone#clone",
        Dialog::EditText { .. } => "text/adding-text#edit",
        Dialog::TextTabs => "text/paragraphs#tabs",
        Dialog::TextColumns => "text/paragraphs#columns",
        Dialog::TextBullets => "text/paragraphs#bullets",
        Dialog::TextDropCap => "text/paragraphs#drop-cap",
        Dialog::TextStatistics => "text/writing-tools#statistics",
        Dialog::ChangeCase(_) => "text/writing-tools#change-case",
        Dialog::TextHeight { .. } => "text/writing-tools#text-height",
        Dialog::NumberTexts(_) => "text/writing-tools#number-in-sequence",
        Dialog::WritingTools(_) => "text/writing-tools",
        Dialog::CustomHyphens(_) => "text/writing-tools#custom-hyphens",
        Dialog::Encode(_) => "text/writing-tools#encode",
        Dialog::BorderGrommet(_) => "printing/border-and-grommet",
        Dialog::ColorManagement(_)
        | Dialog::ConvertColors(_)
        | Dialog::Recolor(_)
        | Dialog::ReplaceColor(_) => "color/color-management",
        Dialog::FontManager(_) => "text/fonts#font-manager",
        Dialog::TraceCut(_) => "objects/tracecut",
        Dialog::PaletteEditor(_) => "color/palettes#palette-editor",
        Dialog::PictureColors(_) => "color/palettes#using",
        Dialog::ConfirmResetPalette => "color/palettes#document-palette",
        Dialog::NewDocument(_) => "get-started/new-document",
        Dialog::PixelFiles(_) => "bitmaps/resample-and-straighten#other",
        Dialog::About => "welcome/about-and-updates#about",
        Dialog::TimeTracker(_) => "customize/time-tracker",
        Dialog::Preflight(_) => "printing/preflight",
        Dialog::PublishPdf(_) => "file-formats/publish-pdf",
        Dialog::PdfPassword(_) => "file-formats/publish-pdf#password",
        Dialog::PdfText(_) => "file-formats/import#formats",
        Dialog::PdfPages(_) => "file-formats/import#pdf-pages",
        Dialog::ChangeDefaults(_) => "templates-styles/object-styles#document-defaults",
        Dialog::SaveAs(_) | Dialog::Package(_) => "get-started/open-and-save#save-as",
    }
}

/// The page of an options page: one page per options dialog, one
/// section per page of it.
pub fn options_topic(p: OptionsPage) -> &'static str {
    use OptionsPage::*;
    match p {
        General => "customize/options-app#general",
        Display => "customize/options-app#display",
        Edit => "customize/options-app#edit",
        NodesAndHandles => "customize/options-app#nodes-and-handles",
        ClipFrame => "customize/options-app#clip-frame",
        Snapping => "customize/options-app#snapping",
        TabletMode | PenSettings => "customize/options-app#general",
        BitmapTracing => "customize/global-options#bitmap-tracing",
        Warnings => "customize/global-options#warnings",
        Macros | Plugins => "customize/options-app#general",
        Save => "customize/options-app#save",
        Text => "customize/options-app#text",
        Appearance => "customize/customization#appearance",
        Commands => "customize/customization#commands",
        CommandBars => "customize/customization#command-bars",
        ColorPalette => "customize/customization#color-palette",
        Pick => "customize/tool-options#pick",
        ZoomPan => "customize/tool-options#zoom-pan",
        Curves => "customize/tool-options#curves",
        Rectangle => "customize/tool-options#rectangle",
        Ellipse => "customize/tool-options#ellipse",
        SmartDrawing => "customize/tool-options",
        Spiral => "customize/tool-options#spiral",
        GraphPaper => "customize/tool-options#graph-paper",
        Table => "customize/tool-options#table",
        Eraser => "customize/tool-options#eraser",
        Dimension => "customize/tool-options#dimension",
        AngularDimension => "customize/tool-options#angular-dimension",
        Connector => "customize/tool-options#connector",
        MeshFill => "customize/tool-options#mesh-fill",
        GlobalGeneral => "customize/global-options#general",
        Printing => "customize/global-options#printing",
        FileFormats => "customize/global-options#file-formats",
        GlobalColor => "customize/global-options",
        FileLocations => "customize/global-options#file-locations",
        Workspace => "customize/workspaces",
        DocumentGeneral => "pages-layout/document-options#general",
        PageSize => "pages-layout/document-options#page-size",
        Layout => "pages-layout/document-options#layout",
        Background => "pages-layout/document-options#background",
        DocumentSave => "pages-layout/document-options",
        Rulers => "pages-layout/document-options#rulers",
        Grid => "pages-layout/document-options#grid",
        Guidelines => "pages-layout/document-options#guidelines",
    }
}

/// The page of a docker.
pub fn docker_topic(t: DockerTab) -> &'static str {
    match t {
        DockerTab::Properties => "objects/properties-docker",
        DockerTab::Objects => "objects/objects-and-layers",
        DockerTab::Hints => "get-started/hints",
        DockerTab::Transformations => "objects/transforming#transformations-docker",
        DockerTab::Undo => "get-started/undo-and-views#undo-docker",
        DockerTab::AlignDistribute => "objects/align-distribute",
        DockerTab::Shaping => "lines-shapes/shaping",
        DockerTab::StepAndRepeat => "objects/step-and-repeat",
        DockerTab::Text => "text/adding-text#text-docker",
        DockerTab::Glyphs => "text/fonts#glyphs",
        DockerTab::Color => "color/color-docker",
        DockerTab::ColorStyles => "color/color-styles",
        DockerTab::ObjectStyles => "templates-styles/object-styles",
        DockerTab::FindReplace => "objects/find-replace",
        DockerTab::SelectSame => "objects/selecting#select-same",
        DockerTab::Scripts | DockerTab::External => "customize/scripts",
        DockerTab::Macros => "customize/scripts#macros",
        DockerTab::PrintMerge => "printing/print-merge#docker",
        DockerTab::TraceCut => "objects/tracecut",
        DockerTab::PixelLayers
        | DockerTab::PixelSelection
        | DockerTab::PixelRetouch
        | DockerTab::PixelDistort
        | DockerTab::PixelEffects
        | DockerTab::PixelImage
        | DockerTab::PixelHistogram
        | DockerTab::PixelHints
        | DockerTab::PixelNavigator
        | DockerTab::PixelHistory
        | DockerTab::PixelChannels
        | DockerTab::PixelColor
        | DockerTab::PixelInfo => "bitmaps/resample-and-straighten#other",
        DockerTab::Palettes => "color/palettes",
        DockerTab::FillGallery => "color/palettes#palettes-docker",
        DockerTab::Lens => "effects/lens",
        DockerTab::Blend => "effects/blend",
        DockerTab::Contour => "effects/contour",
        DockerTab::Envelope => "effects/envelope",
        DockerTab::Extrude => "effects/extrude",
        DockerTab::Bevel => "effects/bevel",
        DockerTab::BrushStrokes => "lines-shapes/artistic-media#brush-strokes",
        DockerTab::BitmapMask => "bitmaps/bitmap-mask",
        DockerTab::ObjectData => "objects/object-data",
        DockerTab::Links => "objects/links",
        DockerTab::Symbols => "objects/symbols",
        DockerTab::Pages => "pages-layout/pages#pages-docker",
        DockerTab::Guidelines => "pages-layout/guidelines-and-grid#guidelines-docker",
        DockerTab::Grid => "pages-layout/guidelines-and-grid#grid-panel",
        DockerTab::Fonts => "text/fonts",
        DockerTab::FontSampler => "text/fonts#font-sampler",
        DockerTab::Corners => "lines-shapes/rectangles-and-ellipses#corners",
        DockerTab::JoinCurves => "lines-shapes/join-curves",
        DockerTab::FitToPath => "objects/align-distribute#fit-to-path",
        DockerTab::Coordinates => "objects/transforming#coordinates",
        DockerTab::VectorMosaic => "effects/mosaics#vector-mosaic",
        DockerTab::PictureMosaic => "effects/mosaics#picture-mosaic",
        DockerTab::ShapeGenerator => "objects/shape-generator",
        DockerTab::PathPattern => "effects/pattern-along-path",
        DockerTab::PaletteGenerator => "color/palette-generator",
        DockerTab::SplitObjects => "lines-shapes/shaping",
        DockerTab::ColorHub => "color/color-docker",
        DockerTab::MathShapes => "objects/math-shapes",
        DockerTab::SymbolScatter => "effects/symbol-scatter",
        DockerTab::FrameGenerator => "effects/frame-generator",
        DockerTab::Mockup => "effects/mockup",
        DockerTab::Shape3d => "effects/revolve-inflate",
        DockerTab::Shelf => "objects/shelf",
        DockerTab::Export => "web-graphics/export-docker",
        DockerTab::QuickExport => "web-graphics/export-docker",
        DockerTab::Comments => "objects/comments",
        DockerTab::Effects => "effects/effects-docker",
        DockerTab::LiveGuides => "pages-layout/guidelines-and-grid",
        DockerTab::FitPath => "objects/transforming",
        DockerTab::ColorProof => "color/color-management",
        DockerTab::Assets => "objects/shelf",
        DockerTab::Views => "get-started/undo-and-views",
    }
}

/// The page of a tool.
pub fn tool_topic(t: Tool) -> &'static str {
    match t {
        Tool::Pick => "objects/selecting#pick",
        Tool::FreeformPick => "objects/selecting#freehand-pick",
        Tool::FreeTransform => "objects/transforming#free-transform",
        Tool::Shape => "lines-shapes/shape-tool",
        Tool::Join => "lines-shapes/join-curves#join-tool",
        Tool::Smooth => "lines-shapes/distortion-tools#smooth",
        Tool::Smear => "lines-shapes/distortion-tools#smear",
        Tool::Twirl => "lines-shapes/distortion-tools#twirl",
        Tool::AttractRepel => "lines-shapes/distortion-tools#attract-repel",
        Tool::Smudge => "lines-shapes/distortion-tools#smudge",
        Tool::Roughen => "lines-shapes/distortion-tools#roughen",
        Tool::ObjectBrush => "lines-shapes/distortion-tools#object-brush",
        Tool::VariableOutline => "lines-shapes/outlines#variable-outline",
        Tool::Crop => "lines-shapes/cut-and-erase#crop",
        Tool::Knife => "lines-shapes/cut-and-erase#knife",
        Tool::SegmentDelete => "lines-shapes/cut-and-erase#segment-delete",
        Tool::Eraser => "lines-shapes/cut-and-erase#eraser",
        Tool::ShapeBuilder => "lines-shapes/cut-and-erase#shape-builder",
        Tool::Zoom => "get-started/undo-and-views#zoom",
        Tool::Pan => "get-started/undo-and-views#pan",
        Tool::Freehand => "lines-shapes/lines#freehand",
        Tool::TwoPointLine => "lines-shapes/lines#two-point-line",
        Tool::Bezier => "lines-shapes/lines#bezier",
        Tool::Pen => "lines-shapes/lines#pen",
        Tool::BSpline => "lines-shapes/lines#b-spline",
        Tool::CurvaturePen => "lines-shapes/lines#curvature-pen",
        Tool::Polyline => "lines-shapes/lines#polyline",
        Tool::ThreePointCurve => "lines-shapes/lines#three-point-curve",
        Tool::BrushStrokes => "lines-shapes/artistic-media#brush-strokes",
        Tool::PainterlyBrush => "lines-shapes/artistic-media#painterly-brush",
        Tool::ShapeRecognition => "lines-shapes/shape-recognition#shape-recognition",
        Tool::Sketch => "lines-shapes/shape-recognition#sketch",
        Tool::Rectangle => "lines-shapes/rectangles-and-ellipses#rectangle",
        Tool::ThreePointRectangle => "lines-shapes/rectangles-and-ellipses#three-point-rectangle",
        Tool::Ellipse => "lines-shapes/rectangles-and-ellipses#ellipse",
        Tool::ThreePointEllipse => "lines-shapes/rectangles-and-ellipses#three-point-ellipse",
        Tool::Polygon => "lines-shapes/polygons-stars-spirals#polygon",
        Tool::Star => "lines-shapes/polygons-stars-spirals#star",
        Tool::Spiral => "lines-shapes/polygons-stars-spirals#spiral",
        Tool::CommonShapes => "lines-shapes/polygons-stars-spirals#common-shapes",
        Tool::ActionLines => "lines-shapes/polygons-stars-spirals#action-lines",
        Tool::Balloon => "lines-shapes/polygons-stars-spirals#speech-balloons",
        Tool::GraphPaper => "lines-shapes/polygons-stars-spirals#graph-paper",
        Tool::PerspectiveBox => "lines-shapes/polygons-stars-spirals#perspective-box",
        Tool::ShapeGenerator => "objects/shape-generator#tool",
        Tool::Text => "text/adding-text",
        Tool::Table => "objects/tables",
        Tool::ParallelDimension => "lines-shapes/dimensions#parallel",
        Tool::HorizontalVerticalDimension => "lines-shapes/dimensions#horizontal-vertical",
        Tool::AngularDimension => "lines-shapes/dimensions#angular",
        Tool::SegmentDimension => "lines-shapes/dimensions#segment",
        Tool::Callout => "lines-shapes/dimensions#callout",
        Tool::Connector | Tool::RightAngleConnector | Tool::RoundedConnector => {
            "lines-shapes/connectors#connector-tools"
        }
        Tool::AnchorEditing => "lines-shapes/connectors#anchors",
        Tool::DropShadow => "effects/drop-shadow",
        Tool::Contour => "effects/contour",
        Tool::Blend => "effects/blend",
        Tool::Distort => "effects/distort",
        Tool::Envelope => "effects/envelope",
        Tool::Extrude => "effects/extrude",
        Tool::BlockShadow => "effects/block-shadow",
        Tool::InnerShadow => "effects/drop-shadow",
        Tool::Transparency | Tool::UniformTransparency => "color/transparency",
        Tool::ColorEyedropper => "color/eyedroppers#color-eyedropper",
        Tool::AttributesEyedropper => "color/eyedroppers#attributes-eyedropper",
        Tool::InteractiveFill => "color/fills#interactive-fill",
        Tool::AreaFill => "color/fills#area-fill",
        Tool::MeshFill => "color/fills#mesh-fill",
        Tool::OutlinePen => "lines-shapes/outlines#outline-pen",
        Tool::OutlineColor => "lines-shapes/outlines#outline-color",
    }
}

/// What F1 opens: the open dialog's page, else the active docker's,
/// else the active tool's.
pub fn context_topic(app: &App) -> &'static str {
    if !matches!(app.dialog, Dialog::None) {
        return dialog_topic(&app.dialog, app.options_page);
    }
    if app.show_dockers && app.open_dockers.contains(&app.docker_tab) {
        return docker_topic(app.docker_tab);
    }
    tool_topic(app.tool)
}

impl App {
    /// Open `topic` of the installed Help in the system browser, from
    /// disk. Windows opens the page itself (its file handler drops an
    /// anchor), the others its `file://` address with the anchor.
    pub fn open_help(&mut self, topic: &str) {
        let Some(dir) = installed_dir() else {
            self.status = crate::i18n::tr("status.help_missing");
            return;
        };
        let (page, anchor) = page_in(&dir, topic, &crate::i18n::language());
        let target = if cfg!(target_os = "windows") {
            page.display().to_string()
        } else {
            file_url(&page, anchor)
        };
        self.open_url(&target);
    }

    /// The "?" of the dialog being drawn.
    pub fn open_dialog_help(&mut self) {
        self.open_help(self.dialog_help);
    }
}

/// F1, from anywhere: the help of what is in front. Only F1 alone (Shift,
/// Alt or Ctrl with it is free for shortcuts), and not when the user gave
/// F1 to another command or tool: any key can be anyone's shortcut.
pub fn handle_f1(app: &mut App, ctx: &egui::Context) {
    let pressed = ctx.input(|i| {
        i.events.iter().any(|e| {
            matches!(e, egui::Event::Key { key: egui::Key::F1, pressed: true, modifiers, .. }
                if modifiers.is_none())
        })
    });
    if !pressed {
        return;
    }
    let given = app
        .settings
        .shortcuts
        .iter()
        .any(|(id, v)| id != "menu.help.product_help" && crate::shortcuts::same(v, "F1"));
    if given {
        return;
    }
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1));
    let t = context_topic(app);
    app.open_help(t);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    fn help_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/help")
    }

    fn lang_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("lang")
    }

    /// Every page of the contents, as listed in `docs/help/contents.txt`.
    fn contents() -> Vec<String> {
        let text = std::fs::read_to_string(help_dir().join("contents.txt")).unwrap();
        text.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect()
    }

    /// The explicit `{#id}` anchors of a page.
    fn anchors(md: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = md;
        while let Some(i) = rest.find("{#") {
            rest = &rest[i + 2..];
            if let Some(j) = rest.find('}') {
                out.insert(rest[..j].to_string());
                rest = &rest[j..];
            }
        }
        out
    }

    /// The `[[key]]` and `[[key > key]]` interface labels of a page.
    fn ui_keys(md: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = md;
        while let Some(i) = rest.find("[[") {
            rest = &rest[i + 2..];
            if let Some(j) = rest.find("]]") {
                for k in rest[..j].split('>') {
                    out.insert(k.trim().to_string());
                }
                rest = &rest[j + 2..];
            }
        }
        out
    }

    fn lang_keys(code: &str) -> BTreeSet<String> {
        let text = std::fs::read_to_string(lang_dir().join(format!("{code}.toml"))).unwrap();
        text.lines()
            .filter_map(|l| {
                let l = l.trim();
                if l.starts_with('#') {
                    return None;
                }
                l.split_once(" = ").map(|(k, _)| k.trim().to_string())
            })
            .collect()
    }

    fn all_topics() -> Vec<&'static str> {
        use crate::ui::options::OptionsSet;
        let mut t = vec![HOME];
        for s in [
            OptionsSet::App,
            OptionsSet::Customization,
            OptionsSet::Tools,
            OptionsSet::Global,
            OptionsSet::Workspaces,
            OptionsSet::Document,
        ] {
            t.extend(s.pages().iter().map(|p| options_topic(*p)));
        }
        t.extend(DockerTab::ALL.iter().map(|d| docker_topic(*d)));
        t.extend(Tool::ALL.iter().map(|x| tool_topic(*x)));
        t.extend(
            sample_dialogs()
                .iter()
                .map(|d| dialog_topic(d, OptionsPage::General)),
        );
        t
    }

    /// Dialogs without state; the others are checked through
    /// `dialog_topics_in_source`.
    fn sample_dialogs() -> Vec<Dialog> {
        vec![
            Dialog::None,
            Dialog::Options,
            Dialog::PageNumberSettings,
            Dialog::ConfirmClose,
            Dialog::DamagedFile {
                path: "/nowhere/art.cdr".into(),
                reason: "content/riffData.cdr: Invalid checksum".into(),
            },
            Dialog::ConfirmResetSettings,
            Dialog::ConfirmRevert,
            Dialog::Benchmark,
            Dialog::SizesAreas(Default::default()),
            Dialog::TextTabs,
            Dialog::TextColumns,
            Dialog::TextBullets,
            Dialog::TextDropCap,
            Dialog::TextStatistics,
            Dialog::About,
        ]
    }

    /// The topics written in `dialog_topic`, read from this file, so
    /// variants with heavy state are checked too.
    fn dialog_topics_in_source() -> Vec<String> {
        let src =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/help.rs"))
                .unwrap()
                .replace("\r\n", "\n");
        let start = src.find("pub fn dialog_topic").unwrap();
        let end = src[start..].find("\n}\n").unwrap() + start;
        let body = &src[start..end];
        let mut out = Vec::new();
        let mut rest = body;
        while let Some(i) = rest.find("=> \"") {
            rest = &rest[i + 4..];
            if let Some(j) = rest.find('"') {
                out.push(rest[..j].to_string());
            }
        }
        // Arms split over lines.
        let mut rest = body;
        while let Some(i) = rest.find("{\n            \"") {
            rest = &rest[i + 15..];
            if let Some(j) = rest.find('"') {
                out.push(rest[..j].to_string());
            }
        }
        out
    }

    fn page_path(lang: &str, page: &str) -> PathBuf {
        help_dir().join(lang).join(format!("{page}.md"))
    }

    #[test]
    fn pages_carry_the_language_and_fall_back_to_english() {
        let dir = Path::new("/opt/cd-draw/help");
        assert_eq!(
            page_in(dir, "color/fills#mesh-fill", "pt-BR"),
            (dir.join("pt-BR/color/fills.html"), Some("mesh-fill"))
        );
        assert_eq!(
            page_in(dir, "printing/print", "xx"),
            (dir.join("en/printing/print.html"), None)
        );
        assert_eq!(page_in(dir, "", "ja").0, dir.join("ja/index.html"));
    }

    #[test]
    fn file_urls_are_escaped_and_keep_the_anchor() {
        assert_eq!(
            file_url(
                Path::new("/opt/CD Draw/help/pt-BR/index.html"),
                Some("begin")
            ),
            "file:///opt/CD%20Draw/help/pt-BR/index.html#begin"
        );
        assert_eq!(
            file_url(
                Path::new("C:\\Program Files\\CD Draw\\help\\en\\index.html"),
                None
            ),
            "file:///C:/Program%20Files/CD%20Draw/help/en/index.html"
        );
    }

    /// The Help folder is found next to the program, never online.
    #[test]
    fn the_help_folder_is_found_on_disk() {
        let dir = std::env::temp_dir().join(format!("tracedraw-help-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<!doctype html>").unwrap();
        std::env::set_var("TRACEDRAW_HELP_DIR", &dir);
        assert_eq!(installed_dir(), Some(dir.clone()));
        std::env::remove_var("TRACEDRAW_HELP_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_topic_is_a_page_of_the_contents_with_its_anchor() {
        let pages: BTreeSet<String> = contents().into_iter().collect();
        let mut topics: Vec<String> = all_topics().into_iter().map(str::to_string).collect();
        topics.extend(dialog_topics_in_source());
        assert!(topics.len() > 150);
        for t in topics {
            let (page, anchor) = t.split_once('#').unwrap_or((&t, ""));
            assert!(pages.contains(page), "{t}: {page} is not in contents.txt");
            let md = std::fs::read_to_string(page_path("en", page))
                .unwrap_or_else(|_| panic!("{t}: docs/help/en/{page}.md is missing"));
            if !anchor.is_empty() {
                assert!(
                    anchors(&md).contains(anchor),
                    "{t}: no {{#{anchor}}} heading in docs/help/en/{page}.md"
                );
            }
        }
    }

    #[test]
    fn f1_follows_dialog_then_docker_then_tool() {
        let mut app = App::headless();
        app.tool = Tool::Envelope;
        app.show_dockers = false;
        assert_eq!(context_topic(&app), "effects/envelope");
        app.show_dockers = true;
        app.open_dockers = vec![DockerTab::Contour];
        app.docker_tab = DockerTab::Contour;
        assert_eq!(context_topic(&app), "effects/contour");
        app.dialog = Dialog::TextTabs;
        assert_eq!(context_topic(&app), "text/paragraphs#tabs");
        app.dialog = Dialog::Options;
        app.options_page = OptionsPage::PageSize;
        assert_eq!(
            context_topic(&app),
            "pages-layout/document-options#page-size"
        );
    }

    #[test]
    fn translated_pages_keep_the_anchors_and_labels_of_english() {
        let pages = contents();
        for page in &pages {
            assert!(
                page_path("en", page).exists(),
                "docs/help/en/{page}.md is missing"
            );
        }
        for (code, _) in crate::i18n::LANGUAGES {
            let keys = lang_keys(code);
            for page in &pages {
                let en = std::fs::read_to_string(page_path("en", page)).unwrap();
                // A page not translated yet shows the English one (see help_site.py).
                let Ok(md) = std::fs::read_to_string(page_path(code, page)) else {
                    continue;
                };
                assert_eq!(
                    anchors(&md),
                    anchors(&en),
                    "docs/help/{code}/{page}.md: the {{#id}} anchors differ from English"
                );
                // Menu, dialog and field names come from the language file.
                let used = ui_keys(&md);
                assert_eq!(
                    used,
                    ui_keys(&en),
                    "docs/help/{code}/{page}.md: the [[labels]] differ from English"
                );
                for k in used {
                    assert!(
                        keys.contains(&k),
                        "docs/help/{code}/{page}.md: [[{k}]] is not in lang/{code}.toml"
                    );
                }
            }
        }
    }
}
