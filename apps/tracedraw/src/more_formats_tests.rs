//! Every format of the Inkscape stages through the program itself: File >
//! Export writes them, File > Open and Import read them.

use crate::app::App;
use crate::ui::dialogs::{ExportState, EXPORT_FORMATS};
use tracedraw_core::geometry::Rect;
use tracedraw_core::ShapeKind;

fn drawing() -> App {
    let mut app = App::headless();
    app.new_shape(ShapeKind::Rect { rect: Rect::new(10.0, 10.0, 60.0, 40.0), radius: 0.0, corners: None })
        .expect("rect");
    app.select_all();
    app.apply_fill(tracedraw_core::Fill::Solid(tracedraw_core::Color::rgb8(200, 30, 30)));
    app
}

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cd-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("folder");
    dir
}

#[test]
fn the_new_formats_are_written() {
    let dir = folder("new-formats");
    let mut app = drawing();
    let mut write = |ext: &str, st: ExportState| {
        let format = EXPORT_FORMATS.iter().position(|f| f.1 == ext).expect("listed");
        let path = dir.join(format!("a.{ext}"));
        let st = ExportState { format, dpi: 50.0, ..st };
        crate::export::export(&mut app, &path, &st).unwrap_or_else(|e| panic!("{ext}: {e}"));
        std::fs::read(&path).expect("written")
    };
    for (ext, head) in [
        ("svgz", &[0x1f, 0x8b][..]),
        ("xaml", b"<"),
        ("fxg", b"<"),
        ("sif", b"<"),
        ("xcf", b"gimp xcf "),
        ("odg", b"PK"),
        ("pov", b"//"),
        ("tex", b"%"),
    ] {
        let bytes = write(ext, ExportState::default());
        assert!(bytes.starts_with(head), "{ext}: {:?}", &bytes[..bytes.len().min(16)]);
        assert!(bytes.len() > 100, "{ext}");
    }
    let plain = write("svg", ExportState::default());
    let slim = write("svg", ExportState { svg_slim: true, ..ExportState::default() });
    assert!(slim.len() < plain.len());
    let page = write("html", ExportState::default());
    let canvas = write("html", ExportState { html_canvas: true, ..ExportState::default() });
    assert!(!String::from_utf8_lossy(&page).contains("<canvas"));
    assert!(String::from_utf8_lossy(&canvas).contains("canvas"));
    // The program reads its own packed SVG back.
    let mut app = App::headless();
    app.import_path(&dir.join("a.svgz"));
    assert!(!app.selected_shapes().is_empty(), "{}", app.status);
    std::fs::remove_dir_all(&dir).expect("cleared");
}

#[test]
fn cgm_and_fig_open_and_import() {
    let dir = folder("line-files");
    let fig = "#FIG 3.2\nPortrait\nCenter\nMetric\nA4\n100.00\nSingle\n-2\n1200 2\n\
               2 2 0 1 0 7 50 -1 20 0.000 0 0 -1 0 0 5\n\t 0 0 1200 0 1200 600 0 600 0 0\n";
    std::fs::write(dir.join("a.fig"), fig).expect("written");
    let mut cgm: Vec<u8> = Vec::new();
    let mut element = |class: u16, id: u16, words: &[i16]| {
        cgm.extend((class << 12 | id << 5 | (words.len() * 2) as u16).to_be_bytes());
        words.iter().for_each(|w| cgm.extend(w.to_be_bytes()));
    };
    for (class, id, words) in [
        (0, 1, &[0x0141][..]),
        (0, 3, &[0x0141]),
        (2, 6, &[0, 0, 1000, 500]),
        (0, 4, &[]),
        (4, 1, &[0, 0, 1000, 500, 1000, 0]),
        (0, 5, &[]),
        (0, 2, &[]),
    ] {
        element(class, id, words);
    }
    std::fs::write(dir.join("a.cgm"), cgm).expect("written");
    for name in ["a.fig", "a.cgm"] {
        let path = dir.join(name);
        let mut app = App::headless();
        app.import_path(&path);
        assert_eq!(app.selected_shapes().len(), 1, "{name}: {}", app.status);
        let mut app = App::headless();
        app.open_path(path);
        app.select_all();
        assert_eq!(app.selected_shapes().len(), 1, "{name}: {}", app.status);
    }
    std::fs::remove_dir_all(&dir).expect("cleared");
}

/// Visio opens with a page for each of its pages and comes in as one
/// import; a WordPerfect picture opens too.
#[test]
fn visio_and_wordperfect_pictures_open_and_import() {
    let dir = folder("office-files");
    let shape = "<Shape ID='1'><XForm><PinX>2</PinX><PinY>2</PinY><Width>2</Width><Height>1</Height>\
        <LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm><Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo>\
        <LineTo IX='2'><X>2</X><Y>0</Y></LineTo><LineTo IX='3'><X>2</X><Y>1</Y></LineTo></Geom></Shape>";
    let page = |id: u32, w: u32| {
        format!(
            "<Page ID='{id}'><PageSheet><PageProps><PageWidth>{w}</PageWidth><PageHeight>5</PageHeight></PageProps>\
             </PageSheet><Shapes>{shape}</Shapes></Page>"
        )
    };
    let vdx = format!(
        "<?xml version='1.0'?><VisioDocument xmlns='http://schemas.microsoft.com/visio/2003/core'><Pages>{}{}</Pages></VisioDocument>",
        page(0, 10),
        page(1, 4)
    );
    std::fs::write(dir.join("a.vdx"), vdx).expect("written");
    let mut wpg = vec![0xff, b'W', b'P', b'C', 26, 0, 0, 0, 1, 0x16, 1, 0];
    wpg.resize(26, 0);
    let words = |v: &[u16]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    for (kind, data) in [
        (0x0f, [vec![1, 0], words(&[6000, 4800])].concat()),
        (0x01, vec![1, 12]),
        (0x07, words(&[300, 300, 1500, 900])),
        (0x10, Vec::new()),
    ] {
        wpg.extend([kind, 255]);
        wpg.extend((data.len() as u16).to_le_bytes());
        wpg.extend(data);
    }
    std::fs::write(dir.join("a.wpg"), wpg).expect("written");
    for (name, pages) in [("a.vdx", 2), ("a.wpg", 1)] {
        let mut app = App::headless();
        app.import_path(&dir.join(name));
        assert!(!app.selected_shapes().is_empty(), "{name}: {}", app.status);
        let mut app = App::headless();
        app.open_path(dir.join(name));
        assert_eq!(app.doc().pages.len(), pages, "{name}: {}", app.status);
        assert!(app.doc().pages.iter().all(|p| p.layers[0].shapes.len() == 1), "{name}");
    }
    let mut app = App::headless();
    app.open_path(dir.join("a.vdx"));
    assert!((app.doc().pages[1].size.width - 101.6).abs() < 1e-6);
    std::fs::remove_dir_all(&dir).expect("cleared");
}

/// A live path effect shows its values in the Effects panel, whole even
/// when the file held fewer.
#[test]
fn a_live_path_effect_shows_its_values() {
    use crate::path_fx::{Op, PathFx};
    use tracedraw_core::live::Effect;
    crate::i18n::set_language("en");
    let mut app = drawing();
    let id = app.selection[0];
    app.run(tracedraw_core::Command::SetEffects {
        shape: id,
        effects: vec![Effect::LivePath(PathFx { op: Op::Ruler, values: vec![7.5] })],
    });
    let ctx = crate::theme::ui_context();
    let mut seen = String::new();
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 2000.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let shape = app.selected_shapes().remove(0);
            crate::ui::effects_docker::stack_rows(&mut app, ui, &shape);
        });
        out.textures_delta.clear();
        fn walk(s: &egui::Shape, out: &mut String) {
            match s {
                egui::Shape::Text(t) => {
                    out.push_str(t.galley.text());
                    out.push('\n');
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        seen.clear();
        out.shapes.iter().for_each(|s| walk(&s.shape, &mut seen));
    }
    for want in ["Ruler Marks", "7.5", &crate::i18n::tr("path_fx.long_every"), &crate::i18n::tr("path_fx.write_numbers")] {
        assert!(seen.contains(want), "{want}: {seen}");
    }
}
