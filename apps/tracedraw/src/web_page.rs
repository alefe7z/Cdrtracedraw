//! Web Page from Slices (File > Export For): a folder with a page
//! (`index.html`), its style (`style.css`) and a picture for each slice,
//! put back where it was on the drawing.
//!
//! The slices are the areas ticked in the Export panel's list that lie on
//! this page; without any, the boxes of the selected objects; with
//! nothing selected, the whole page. See docs/behavior/web-slices.md.

use crate::app::App;
use crate::export_assets::{file_stem, AssetSource};
use crate::i18n::{tr, trf};
use crate::ui::dialogs::{ExportState, EXPORT_FORMATS};
use std::fmt::Write as _;
use std::path::Path;
use tracedraw_core::geometry::Rect;

struct Slice {
    name: String,
    area: Rect,
    /// Its place in `EXPORT_FORMATS`.
    format: usize,
    dpi: f64,
    link: Option<String>,
}

fn escaped(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A name a web server takes as it is: plain letters, figures and dashes.
fn web_name(s: &str) -> String {
    let mut out = String::new();
    for c in file_stem(s).to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "slice".into()
    } else {
        out
    }
}

/// Only addresses a link may go to; `javascript:` and the like stay out.
fn safe_link(s: &str) -> Option<&str> {
    let s = s.trim();
    let head = s.split(['/', '?', '#']).next().unwrap_or("");
    let ok = match head.split_once(':') {
        Some((scheme, _)) => {
            ["http", "https", "mailto", "tel"].contains(&scheme.to_ascii_lowercase().as_str())
        }
        None => true,
    };
    (!s.is_empty() && ok).then_some(s)
}

impl App {
    /// The address of the object with a link that takes up most of `area`.
    fn link_in(&self, area: Rect) -> Option<String> {
        let page = self.doc().page(self.page).ok()?;
        let mut best: Option<(f64, String)> = None;
        for s in page.layers.iter().filter(|l| l.visible).flat_map(|l| &l.shapes) {
            let Some(link) = s.link.as_deref().and_then(safe_link).filter(|_| s.visible) else {
                continue;
            };
            let over = self.own_visual_bounds(s).intersect(area);
            let over = over.width().max(0.0) * over.height().max(0.0);
            if over > 0.0 && best.as_ref().is_none_or(|b| over >= b.0) {
                best = Some((over, link.to_string()));
            }
        }
        best.map(|b| b.1)
    }

    fn web_slices(&self) -> Vec<Slice> {
        let png = EXPORT_FORMATS.iter().position(|f| f.1 == "png").unwrap_or(0);
        let screen = self.document_dpi();
        let make = |name: String, area: Rect, format: usize, dpi: f64| Slice {
            name,
            area,
            format,
            dpi,
            link: self.link_in(area),
        };
        let mut out: Vec<Slice> = self
            .export_assets
            .assets
            .iter()
            .filter(|a| a.checked)
            .filter_map(|a| match &a.source {
                AssetSource::Area { page, rect } if *page == self.page => {
                    // Browsers show these; the rest go as PNG.
                    let shown = ["png", "jpg", "webp", "gif", "svg"];
                    let web = EXPORT_FORMATS.get(a.format).is_some_and(|f| shown.contains(&f.1));
                    Some(make(a.name.clone(), *rect, if web { a.format } else { png }, a.dpi))
                }
                _ => None,
            })
            .collect();
        if out.is_empty() {
            out = self
                .selected_shapes()
                .iter()
                .map(|s| {
                    let name = s.name.clone().unwrap_or_else(|| tr("export_docker.slice"));
                    make(name, self.own_visual_bounds(s), png, screen)
                })
                .collect();
        }
        if out.is_empty() {
            let name = self.doc().page(self.page).map(|p| p.name.clone()).unwrap_or_default();
            out.push(make(name, self.page_rect(), png, screen));
        }
        out.retain(|s| s.area.width() > 1e-6 && s.area.height() > 1e-6);
        out
    }

    /// Write the page into `folder`; how many pictures it has. A page of
    /// that name already there is left alone.
    pub fn web_page_to(&mut self, folder: &Path) -> Result<usize, String> {
        for name in ["index.html", "style.css"] {
            if folder.join(name).exists() {
                return Err(trf("web_page.exists", &[("name", name)]));
            }
        }
        let slices = self.web_slices();
        let Some(all) = slices.iter().map(|s| s.area).reduce(|a, b| a.union(b)) else {
            return Err(tr("web_page.nothing"));
        };
        // A pixel of the page is a pixel of the drawing.
        let px = self.document_dpi() / 25.4;
        let title = match self.doc().title.trim() {
            "" => tr("web_page.untitled"),
            t => t.to_string(),
        };
        let mut html = format!(
            "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
             <title>{}</title>\n<link rel=\"stylesheet\" href=\"style.css\">\n</head>\n<body>\n\
             <main class=\"page\">\n",
            escaped(&title)
        );
        let mut css = format!(
            "body {{ margin: 0; }}\n.page {{ position: relative; width: {:.0}px; height: {:.0}px; margin: 0 auto; }}\n\
             .page img {{ position: absolute; display: block; }}\n",
            (all.width() * px).ceil(),
            (all.height() * px).ceil()
        );
        let (page, selection) = (self.page, self.selection.clone());
        self.selection.clear();
        let mut used: Vec<String> = Vec::new();
        let mut failed = None;
        for s in &slices {
            let ext = EXPORT_FORMATS[s.format].1;
            let base = web_name(&s.name);
            let mut name = base.clone();
            let mut n = 2;
            while used.contains(&name) || folder.join(format!("{name}.{ext}")).exists() {
                name = format!("{base}-{n}");
                n += 1;
            }
            let st = ExportState {
                format: s.format,
                dpi: s.dpi.max(crate::ui::dialogs::MIN_EXPORT_DPI),
                area: Some(s.area),
                ..ExportState::default()
            };
            if let Err(e) = crate::export::export(self, &folder.join(format!("{name}.{ext}")), &st) {
                failed = Some(format!("{}: {e}", s.name));
                break;
            }
            // Whole pixels, so neighbours meet without a seam.
            let (x0, x1) = (((s.area.x0 - all.x0) * px).round(), ((s.area.x1 - all.x0) * px).round());
            let (y0, y1) = (((all.y1 - s.area.y1) * px).round(), ((all.y1 - s.area.y0) * px).round());
            let _ = writeln!(
                css,
                "#{name} {{ left: {x0:.0}px; top: {y0:.0}px; width: {:.0}px; height: {:.0}px; }}",
                x1 - x0,
                y1 - y0
            );
            let img = format!("<img id=\"{name}\" src=\"{name}.{ext}\" alt=\"{}\">", escaped(&s.name));
            let _ = match &s.link {
                Some(l) => writeln!(html, "<a href=\"{}\">{img}</a>", escaped(l)),
                None => writeln!(html, "{img}"),
            };
            used.push(name);
        }
        self.page = page;
        self.selection = selection;
        if let Some(e) = failed {
            return Err(e);
        }
        html.push_str("</main>\n</body>\n</html>\n");
        for (name, text) in [("style.css", css), ("index.html", html)] {
            crate::files::write(folder.join(name), text).map_err(|e| e.to_string())?;
        }
        Ok(used.len())
    }

    /// File > Export For > Web Page from Slices.
    pub(crate) fn export_web_page(&mut self) {
        if let crate::files::FolderAction::PickFolder(token) =
            crate::files::FolderUse::ExportAssets.action()
        {
            crate::files::pick_folder_with(token, None, |app, folder| {
                app.status = match app.web_page_to(&folder) {
                    Ok(n) => trf(
                        "web_page.done",
                        &[("n", &n.to_string()), ("folder", &folder.display().to_string())],
                    ),
                    Err(e) => e,
                };
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{Command, ShapeKind};

    #[test]
    fn slices_become_a_page_that_puts_them_back() {
        let mut app = App::headless();
        let mut ids = Vec::new();
        for (r, name, link) in [
            (Rect::new(0.0, 0.0, 25.4, 25.4), "Botão <1>", Some("https://example.com/?a=1&b=2")),
            (Rect::new(25.4, 0.0, 50.8, 25.4), "Botão <1>", Some("javascript:alert(1)")),
        ] {
            let id = app
                .new_shape(ShapeKind::Rect { rect: r, radius: 0.0, corners: None })
                .expect("rect");
            app.run(Command::SetStroke { shapes: vec![id], stroke: None });
            app.run(Command::SetShapeName { shape: id, name: Some(name.into()) });
            app.run(Command::SetLink { shapes: vec![id], link: link.map(str::to_string) });
            ids.push(id);
        }
        app.select(ids.clone());
        let dir = std::env::temp_dir().join(format!("cd-web-page-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(app.web_page_to(&dir), Ok(2));
        assert_eq!(app.selection, ids);
        let html = std::fs::read_to_string(dir.join("index.html")).unwrap();
        let css = std::fs::read_to_string(dir.join("style.css")).unwrap();
        assert!(html.contains("<a href=\"https://example.com/?a=1&amp;b=2\"><img id=\"bot-o-1\""), "{html}");
        assert!(html.contains("alt=\"Botão &lt;1&gt;\""));
        assert!(!html.contains("javascript"));
        let px = app.document_dpi().round();
        assert!(css.contains(&format!("#bot-o-1-2 {{ left: {px}px; top: 0px; width: {px}px;")), "{css}");
        assert!(dir.join("bot-o-1.png").exists() && dir.join("bot-o-1-2.png").exists());
        // What is there is never written over.
        assert!(app.web_page_to(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_web_addresses_are_links() {
        assert_eq!(safe_link(" https://a.b/c "), Some("https://a.b/c"));
        assert_eq!(safe_link("contato.html"), Some("contato.html"));
        assert_eq!(safe_link("a/b:c"), Some("a/b:c"));
        for bad in ["", "JavaScript:x", "data:text/html,x", "file:///c"] {
            assert_eq!(safe_link(bad), None, "{bad}");
        }
    }
}
