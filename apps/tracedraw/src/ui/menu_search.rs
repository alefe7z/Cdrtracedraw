//! A search field at the top of every menu (owner, 2026-12-16): what is
//! typed keeps only the rows whose names hold it, the rows of the
//! menu's submenus too, shown in place under the submenu's name; Enter
//! runs the first row that can run. A submenu whose own name matches
//! shows all its rows.

use egui::Ui;
use std::cell::RefCell;

/// The filter of one menu body being drawn.
struct Filter {
    /// The words typed, folded (lower case, no accents).
    words: Vec<String>,
    /// Enter was pressed in the field: the first row that can run runs.
    enter: bool,
    /// The submenus whose rows are being shown in place, and whether
    /// their name was painted above their first row shown.
    captions: Vec<(String, bool)>,
}

thread_local! {
    /// The filters of the menu bodies being drawn, innermost last; None
    /// for a body that shows every row (nothing typed, or a submenu
    /// whose name matches).
    static STACK: RefCell<Vec<Option<Filter>>> = const { RefCell::new(Vec::new()) };
}

/// Lower case without accents, for matching ("Seleção" finds
/// "selecao").
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Whether `label` holds each of the folded `words`.
fn holds(words: &[String], label: &str) -> bool {
    let l = fold(label);
    words.iter().all(|w| l.contains(w.as_str()))
}

/// Whether a filter is on in the menu body being drawn.
pub fn active() -> bool {
    STACK.with(|s| matches!(s.borrow().last(), Some(Some(_))))
}

/// Run `f` with `query` filtering the rows it draws (`None` or blank:
/// every row). `enter`: Enter was pressed in the field.
pub fn with<R>(query: Option<&str>, enter: bool, f: impl FnOnce() -> R) -> R {
    let words: Vec<String> = query
        .map(|q| fold(q).split_whitespace().map(str::to_string).collect())
        .unwrap_or_default();
    let filter = (!words.is_empty()).then_some(Filter {
        words,
        enter,
        captions: Vec::new(),
    });
    STACK.with(|s| s.borrow_mut().push(filter));
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            STACK.with(|s| {
                s.borrow_mut().pop();
            });
        }
    }
    let _pop = Pop;
    f()
}

/// Whether the row named `label` is shown. The first row shown under a
/// submenu laid out in place paints the submenu's name above it.
pub fn shows(ui: &mut Ui, label: &str) -> bool {
    let matched = STACK.with(|s| match s.borrow().last() {
        Some(Some(f)) => Some(holds(&f.words, label)),
        _ => None,
    });
    match matched {
        None => true,
        Some(false) => false,
        Some(true) => {
            if let Some(names) = pending_captions() {
                caption(ui, &names);
            }
            true
        }
    }
}

/// The rows of the submenu `name` while a filter is on: drawn in place by
/// `add`, all of them, under its name, when `name` itself matches.
pub fn in_place<R>(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let name_matches = STACK.with(|s| match s.borrow().last() {
        Some(Some(f)) => holds(&f.words, name),
        _ => false,
    });
    if name_matches {
        // The submenu's name (and those of the submenus around it), then
        // all its rows.
        STACK.with(|s| {
            if let Some(Some(f)) = s.borrow_mut().last_mut() {
                f.captions.push((name.to_string(), false));
            }
        });
        let names = pending_captions();
        STACK.with(|s| {
            if let Some(Some(f)) = s.borrow_mut().last_mut() {
                f.captions.pop();
            }
        });
        if let Some(names) = names {
            caption(ui, &names);
        }
        return with(None, false, || add(ui));
    }
    STACK.with(|s| {
        if let Some(Some(f)) = s.borrow_mut().last_mut() {
            f.captions.push((name.to_string(), false));
        }
    });
    let r = add(ui);
    STACK.with(|s| {
        if let Some(Some(f)) = s.borrow_mut().last_mut() {
            f.captions.pop();
        }
    });
    r
}

/// The names of the submenus laid out in place whose names are not
/// painted yet, outermost first, marked painted.
fn pending_captions() -> Option<String> {
    STACK.with(|s| {
        let mut s = s.borrow_mut();
        let Some(Some(f)) = s.last_mut() else {
            return None;
        };
        let names: Vec<String> = f
            .captions
            .iter_mut()
            .filter(|(_, painted)| !*painted)
            .map(|(n, painted)| {
                *painted = true;
                n.clone()
            })
            .collect();
        (!names.is_empty()).then(|| names.join(" \u{203A} "))
    })
}

/// A submenu's name above its rows shown in place.
fn caption(ui: &mut Ui, names: &str) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.add_space(super::menus::GUTTER + 6.0);
        ui.label(
            egui::RichText::new(names)
                .small()
                .color(crate::theme::Tokens::menu_text_off()),
        );
    });
}

/// Enter was pressed in the field and no row has taken it yet: the row
/// asking runs (the first shown that can run).
pub fn take_enter() -> bool {
    STACK.with(|s| match s.borrow_mut().last_mut() {
        Some(Some(f)) if f.enter => {
            f.enter = false;
            true
        }
        _ => false,
    })
}

/// The field's text and whether it was seen last frame, kept per menu.
#[derive(Clone, Default)]
struct Field {
    text: String,
    frame: u64,
}

/// The search field at the top of a menu body: its text, and whether
/// Enter was pressed in it this frame. The text is forgotten when the
/// menu closes. The field fits in the `rows` width the menu's rows take,
/// so it never widens the menu (it took the whole room once: every menu
/// was drawn some 590 px wide).
pub fn field(ui: &mut Ui, rows: f32) -> (String, bool) {
    let id = ui.id().with("menu_search");
    let now = ui.ctx().cumulative_pass_nr();
    let mut st: Field = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    if st.frame + 2 < now {
        // Not drawn last frame: the menu was closed, it opens empty.
        st.text.clear();
    }
    st.frame = now;
    let mut enter = false;
    let row = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(super::menus::GUTTER, 22.0),
            egui::Sense::hover(),
        );
        let c = r.center();
        let ink = crate::theme::Tokens::menu_text_off();
        ui.painter()
            .circle_stroke(c + egui::vec2(-1.5, -1.5), 4.5, egui::Stroke::new(1.3, ink));
        ui.painter().line_segment(
            [c + egui::vec2(2.0, 2.0), c + egui::vec2(5.5, 5.5)],
            egui::Stroke::new(1.5, ink),
        );
        let resp = ui.add(
            egui::TextEdit::singleline(&mut st.text)
                .hint_text(crate::i18n::tr("menu.search_hint"))
                .desired_width((rows - super::menus::GUTTER - 10.0).max(120.0)),
        );
        if resp.has_focus() || resp.lost_focus() {
            enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        }
    });
    // A click on the field (or its magnifier) types there: the menu
    // stays open.
    if row.response.contains_pointer() && ui.input(|i| i.pointer.any_click()) {
        egui::keep_menu_open::set(ui.ctx());
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, st.clone()));
    (st.text, enter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_without_case_or_accents() {
        let w = |q: &str| fold(q).split_whitespace().map(str::to_string).collect::<Vec<_>>();
        assert!(holds(&w("selecionar"), "Selecionar iguais"));
        assert!(holds(&w("selecao"), "Seleção"));
        assert!(holds(&w("IGUAIS sel"), "Selecionar iguais"));
        assert!(!holds(&w("propriedades"), "Selecionar iguais"));
    }

    #[test]
    fn a_query_keeps_matching_rows_and_lays_submenus_out_in_place() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            // Nothing typed: every row, no filter.
            with(Some("  "), false, || {
                assert!(!active());
                assert!(shows(ui, "Anything"));
            });
            with(Some("selec"), true, || {
                assert!(active());
                assert!(!shows(ui, "Close Window"));
                // A submenu whose name does not match: only its matching rows.
                let shown = in_place(ui, "Dockers", |ui| {
                    [shows(ui, "Properties"), shows(ui, "Select Same")]
                });
                assert_eq!(shown, [false, true]);
                // A submenu whose name matches: all its rows.
                let all = in_place(ui, "Selection", |ui| {
                    assert!(!active());
                    shows(ui, "Unrelated")
                });
                assert!(all);
                // Enter goes to one row only.
                assert!(take_enter());
                assert!(!take_enter());
            });
            assert!(!active());
        });
        out.textures_delta.clear();
    }
    #[test]
    fn the_field_does_not_widen_the_menu() {
        let ctx = egui::Context::default();
        let mut width = 0.0;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::Area::new(egui::Id::new("menu_like")).show(ui.ctx(), |ui| {
                let _ = field(ui, super::super::menus::MENU_WIDTH);
                width = ui.min_rect().width();
            });
        });
        out.textures_delta.clear();
        assert!(width <= super::super::menus::MENU_WIDTH, "{width}");
    }
}
