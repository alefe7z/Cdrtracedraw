//! What Find Functions finds beyond the program's own commands (owner,
//! 2026-12-26): the open and recent drawings, the pages, layers, objects,
//! styles and symbols of the drawing in front, the fonts, the colours of
//! the palettes and the pages of the Help. Listed only once something is
//! typed. See `docs/behavior/command-search.md`.

use super::command_search::{Category, Found, Target};
use crate::app::{App, DockerTab};
use crate::i18n::{tr, trf};
use std::path::Path;
use tracedraw_core::{Fill, LayerId, Shape, ShapeId, ShapeKind};

/// What a row of the drawing, the files, the fonts, the colours or the
/// Help does when chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Content {
    /// Bring the open drawing to the front.
    Drawing(usize),
    /// Open the recent file whose path the row's key holds.
    Recent,
    /// Go to the page.
    Page(usize),
    /// Go to the page and make the layer the active one.
    Layer(Option<usize>, LayerId),
    /// Go to the page, select the object and bring it into view.
    Object(Option<usize>, ShapeId),
    /// Give the style to the selection.
    Style(usize),
    /// Show the Symbols panel.
    Symbol,
    /// Give the font the row's key names to the text.
    Font,
    /// Fill the selection with the colour.
    Color(tracedraw_core::Color),
    /// Open the page of the Help the row's key names.
    Help,
}

/// The most objects listed: past it a drawing's list would take longer
/// to read than its use is worth.
const MAX_OBJECTS: usize = 50_000;
/// The letters of a text object's words shown as its name.
const TEXT_SHOWN: usize = 60;

fn row(key: String, name: String, place: String, category: Category, c: Content) -> Found {
    let mut f = Found::new(&key, name, place, String::new());
    f.category = category;
    f.target = Target::Content(c);
    f
}

/// Every row of this module, for the drawing in front.
pub fn gather(app: &App) -> Vec<Found> {
    let mut out = Vec::new();
    files(app, &mut out);
    if app.has_document() {
        drawing(app, &mut out);
    }
    let place = tr("search.place_font");
    out.extend(app.font_families.iter().map(|f| {
        row(format!("font:{f}"), f.clone(), place.clone(), Category::Font, Content::Font)
    }));
    colors(app, &mut out);
    if let Some(dir) = crate::help::installed_dir() {
        out.extend(help_pages(&dir, &crate::i18n::language()));
    }
    out
}

fn files(app: &App, out: &mut Vec<Found>) {
    for i in 0..app.docs.len() {
        out.push(row(
            format!("drawing:{i}"),
            app.document_tab_title(i),
            tr("search.place_open_drawing"),
            Category::File,
            Content::Drawing(i),
        ));
    }
    for p in &app.settings.recent_files {
        let name = p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().to_string();
        out.push(row(
            format!("file:{}", p.display()),
            name,
            p.display().to_string(),
            Category::File,
            Content::Recent,
        ));
    }
}

fn page_name(app: &App, i: usize) -> String {
    let name = app.doc().pages.get(i).map(|p| p.name.trim()).unwrap_or_default();
    let number = trf("search.page_n", &[("n", &(i + 1).to_string())]);
    if name.is_empty() || name == number {
        number
    } else {
        format!("{number}: {name}")
    }
}

fn drawing(app: &App, out: &mut Vec<Found>) {
    let doc = app.doc();
    let of_drawing = tr("search.place_drawing");
    let mut left = MAX_OBJECTS;
    let pages = doc.pages.iter().enumerate();
    for (i, page) in pages {
        let place = page_name(app, i);
        out.push(row(
            format!("page:{i}"),
            place.clone(),
            of_drawing.clone(),
            Category::Page,
            Content::Page(i),
        ));
        for layer in &page.layers {
            layer_rows(layer, Some(i), &place, &mut left, out);
        }
    }
    let master = tr("search.place_master");
    for layer in &doc.master {
        layer_rows(layer, None, &master, &mut left, out);
    }
    let style = tr("search.place_style");
    for (i, s) in doc.object_styles.iter().enumerate() {
        out.push(row(
            format!("style:{i}"),
            s.name.clone(),
            style.clone(),
            Category::Object,
            Content::Style(i),
        ));
    }
    let symbol = tr("search.place_symbol");
    for (i, s) in doc.symbols.iter().enumerate() {
        out.push(row(
            format!("symbol:{i}"),
            s.name.clone(),
            symbol.clone(),
            Category::Object,
            Content::Symbol,
        ));
    }
}

fn layer_rows(
    layer: &tracedraw_core::Layer,
    page: Option<usize>,
    page_name: &str,
    left: &mut usize,
    out: &mut Vec<Found>,
) {
    out.push(row(
        format!("layer:{page:?}:{:?}", layer.id),
        layer.name.clone(),
        format!("{} > {page_name}", tr("search.place_layer")),
        Category::Page,
        Content::Layer(page, layer.id),
    ));
    let place = format!("{page_name} > {}", layer.name);
    // The top of the drawing first, as the Objects panel lists it.
    for s in layer.shapes.iter().rev() {
        object_rows(s, page, &place, left, out);
    }
}

fn object_rows(
    s: &Shape,
    page: Option<usize>,
    place: &str,
    left: &mut usize,
    out: &mut Vec<Found>,
) {
    if *left == 0 {
        return;
    }
    *left -= 1;
    let label = crate::ui::objects_docker::object_label(s);
    // A text is found by what it says.
    let text = match &s.kind {
        ShapeKind::Text { spans, .. } => {
            spans.iter().map(|sp| sp.text.as_str()).collect::<String>()
        }
        _ => String::new(),
    };
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = if words.is_empty() {
        label
    } else {
        let mut shown: String = words.chars().take(TEXT_SHOWN).collect();
        if shown.len() < words.len() {
            shown.push('…');
        }
        format!("{shown} ({label})")
    };
    let c = Content::Object(page, s.id);
    out.push(row(format!("object:{:?}", s.id), name, place.to_string(), Category::Object, c)
        .with_text(&words));
    if let ShapeKind::Group { children } = &s.kind {
        for child in children.iter().rev() {
            object_rows(child, page, place, left, out);
        }
    }
}

fn colors(app: &App, out: &mut Vec<Found>) {
    let mut add = |id: String, name: &str, place: &str, c: tracedraw_core::Color| {
        let mut f = row(
            id,
            crate::palette::shown_color_name(name, c),
            place.to_string(),
            Category::Color,
            Content::Color(c),
        )
        .with_english(name);
        f.swatch = Some(crate::canvas::to_color32(c));
        out.push(f);
    };
    for (p, palette) in app.palettes.iter().enumerate() {
        let place = palette.display_name();
        for (i, (name, c)) in palette.colors.iter().enumerate() {
            if !name.trim().is_empty() {
                add(format!("color:{p}:{i}"), name, &place, *c);
            }
        }
    }
    if app.has_document() {
        let place = tr("search.place_doc_palette");
        for (i, c) in app.doc().palette.iter().enumerate() {
            let name = app.color_name(*c);
            let name = if name.trim().is_empty() {
                crate::app::color_description_in(app.doc(), *c)
            } else {
                name
            };
            add(format!("color:doc:{i}"), &name, &place, *c);
        }
    }
}

/// The part of `html` between `open` and `close`.
fn between<'a>(html: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let from = html.find(open)? + open.len();
    let rest = &html[from..];
    Some(&rest[..rest.find(close)?])
}

/// The words of a piece of a Help page, without its tags.
fn plain(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut tag = false;
    for ch in html.chars() {
        match ch {
            '<' => {
                tag = true;
                out.push(' ');
            }
            '>' if tag => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The pages of the installed Help in `lang`, found by their title and
/// by their words. Read once for each language: the installed pages do
/// not change while the program runs.
fn help_pages(dir: &Path, lang: &str) -> Vec<Found> {
    use std::sync::Mutex;
    type Pages = Vec<(String, String, String)>;
    static READ: Mutex<Option<(std::path::PathBuf, String, Pages)>> = Mutex::new(None);
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    if !matches!(&*read, Some((d, l, _)) if d == dir && l == lang) {
        *read = Some((dir.to_path_buf(), lang.to_string(), read_help(dir, lang)));
    }
    let place = tr("search.place_help");
    let pages = read.as_ref().map(|r| r.2.as_slice()).unwrap_or_default();
    pages
        .iter()
        .map(|(topic, title, words)| {
            row(
                format!("help:{topic}"),
                title.clone(),
                place.clone(),
                Category::Help,
                Content::Help,
            )
            .with_text(words)
        })
        .collect()
}

fn read_help(dir: &Path, lang: &str) -> Vec<(String, String, String)> {
    let base = crate::help::page_in(dir, "index", lang).0;
    let Some(base) = base.parent() else {
        return Vec::new();
    };
    let mut files = Vec::new();
    let mut folders = vec![base.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let p = e.path();
            match e.file_type() {
                Ok(t) if t.is_dir() => folders.push(p),
                Ok(t) if t.is_file() && p.extension().is_some_and(|x| x == "html") => {
                    files.push(p)
                }
                _ => {}
            }
        }
    }
    files.sort();
    files
        .iter()
        .filter_map(|p| {
            let html = std::fs::read_to_string(p).ok()?;
            let body = between(&html, "<article", "</article>")?;
            let title = between(body, "<h1", "</h1>").map(|h| {
                plain(h.split_once('>').map_or(h, |(_, t)| t))
            })?;
            let topic = p.strip_prefix(base).ok()?.with_extension("");
            let topic = topic.to_string_lossy().replace('\\', "/");
            Some((topic, title, plain(body.split_once('>').map_or(body, |(_, t)| t))))
        })
        .collect()
}

/// Does what the row `f` says.
pub fn run(app: &mut App, key: &str, c: Content) {
    let named = |prefix: &str| key.strip_prefix(prefix).unwrap_or(key).to_string();
    match c {
        Content::Drawing(i) => app.switch_document(i),
        Content::Recent => app.open_path(named("file:").into()),
        Content::Page(i) => show_page(app, Some(i)),
        Content::Layer(page, id) => {
            show_page(app, page);
            app.pick_layer(id);
        }
        Content::Object(page, id) => {
            show_page(app, page);
            app.select(vec![id]);
            if app.selection.is_empty() {
                app.status = tr("search.object_locked");
            } else {
                app.zoom_to_selection();
            }
        }
        Content::Style(i) => app.apply_style(i),
        Content::Symbol => app.open_docker(DockerTab::Symbols),
        Content::Font => app.apply_text_font(&named("font:")),
        Content::Color(c) => app.apply_fill(Fill::Solid(c)),
        Content::Help => app.open_help(&named("help:")),
    }
}

fn show_page(app: &mut App, page: Option<usize>) {
    app.show_welcome = false;
    if let Some(i) = page.filter(|i| *i != app.page_index()) {
        app.goto_page(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::command_search::ranked;
    use tracedraw_core::Command;

    fn first(app: &App, q: &str) -> Found {
        let all = gather(app);
        let hits = ranked(&all, q);
        all[*hits.first().unwrap_or_else(|| panic!("{q} is not found"))].clone()
    }

    fn choose(app: &mut App, q: &str) {
        let f = first(app, q);
        let Target::Content(c) = f.target else {
            panic!("{f:?}")
        };
        run(app, &f.key, c);
    }

    fn rect(app: &mut App, name: &str) -> ShapeId {
        let id = app.engine.new_shape_id();
        let mut s = Shape::new(
            id,
            ShapeKind::Rect {
                rect: tracedraw_core::Rect::new(10.0, 10.0, 30.0, 20.0),
                radius: 0.0,
                corners: None,
            },
        );
        s.name = Some(name.into());
        let layer = app.doc().pages[0].layers[0].id;
        app.engine.run(&Command::AddShape { layer, shape: s }).unwrap();
        id
    }

    #[test]
    fn an_object_is_found_by_its_name_and_selected() {
        let mut app = App::headless();
        app.new_document();
        rect(&mut app, "Outro");
        let id = rect(&mut app, "Logotipo da frente");
        choose(&mut app, "logotipo");
        assert_eq!(app.selection, vec![id]);
    }

    #[test]
    fn a_page_a_layer_and_a_drawing_are_found_and_gone_to() {
        let mut app = App::headless();
        app.new_document();
        app.add_page();
        let (one, two) = (app.doc().pages[0].id, app.doc().pages[1].id);
        let layer = app.doc().pages[1].layers[0].id;
        for cmd in [
            Command::RenamePage { page: one, name: "Capa".into() },
            Command::RenamePage { page: two, name: "Verso".into() },
            Command::RenameLayer { layer, name: "Corte".into() },
        ] {
            app.engine.run(&cmd).unwrap();
        }
        choose(&mut app, "capa");
        assert_eq!(app.page_index(), 0);
        choose(&mut app, "corte");
        assert_eq!(app.page_index(), 1);
        assert_eq!(app.picked_layer, Some(app.doc().pages[1].layers[0].id));
        assert!(matches!(
            first(&app, &app.document_tab_title(0)).target,
            Target::Content(Content::Drawing(0))
        ));
    }

    #[test]
    fn a_colour_is_found_and_fills_the_selection() {
        let mut app = App::headless();
        app.new_document();
        let id = rect(&mut app, "Caixa");
        app.select(vec![id]);
        let f = first(&app, "powder blue");
        assert!(f.swatch.is_some());
        choose(&mut app, "powder blue");
        let Target::Content(Content::Color(c)) = f.target else {
            panic!()
        };
        assert_eq!(app.doc().shape(id).map(|s| s.1.fill.clone()).ok(), Some(Fill::Solid(c)));
    }

    #[test]
    fn a_font_and_a_recent_file_are_found() {
        let mut app = App::headless();
        app.font_families = vec!["Zyxwv Sans".into()];
        app.settings.recent_files = vec!["/tmp/Convite Maria.cdr".into()];
        choose(&mut app, "zyxwv");
        assert_eq!(app.text_font, "Zyxwv Sans");
        let f = first(&app, "convite maria");
        assert_eq!(f.key, "file:/tmp/Convite Maria.cdr");
    }

    #[test]
    fn help_pages_are_found_by_title_and_words() {
        let dir = std::env::temp_dir().join(format!("cd-search-help-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("en/objects")).unwrap();
        std::fs::write(
            dir.join("en/objects/group.html"),
            "<article lang=\"en\">\n<h1 id=\"a\">Group &amp; ungroup</h1><p>Keeps <b>objects</b> together.</p></article>",
        )
        .unwrap();
        let pages = help_pages(&dir, "en");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].key, "help:objects/group");
        assert_eq!(pages[0].name, "Group & ungroup");
        assert_eq!(ranked(&pages, "together").len(), 1);
    }
}
