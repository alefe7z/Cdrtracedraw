//! Object > Quote: a price for the selected art from its size, the
//! material, the cutting, the work and how many are wanted, and a page
//! (or PDF) with it for the client. The prices are the user's, kept in
//! the preferences of this computer.

use crate::app::App;
use crate::i18n::{tr, trf};
use crate::sheet::{money, today, Sheet, A4};
use crate::ui::dialogs::{window, Dialog};
use crate::ui::field::NumField;
use crate::ui::tips::{keyed, RichTip};
use egui::Context;
use serde::{Deserialize, Serialize};
use tracedraw_core::document::TextAlign;
use tracedraw_core::Fill;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    /// For a square metre.
    pub price: f64,
}

/// The prices, kept from one quote to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prices {
    /// The sign of the money; empty: the language's own.
    pub money: String,
    pub company: String,
    pub contact: String,
    pub materials: Vec<Material>,
    pub material: usize,
    /// More material than the art takes, percent.
    pub waste: f64,
    /// Printing, for a square metre.
    pub print: f64,
    /// The cutter's hour.
    pub machine_hour: f64,
    /// The cutter's speed, mm a second.
    pub speed: f64,
    /// An hour of work.
    pub work_hour: f64,
    /// Once for the whole order.
    pub setup: f64,
    /// Added to what it costs, percent.
    pub profit: f64,
    /// The least an order costs.
    pub least: f64,
    /// How many days the quote stands.
    pub days: u32,
}

impl Default for Prices {
    fn default() -> Self {
        Prices {
            money: String::new(),
            company: String::new(),
            contact: String::new(),
            materials: vec![Material { name: String::new(), price: 0.0 }],
            material: 0,
            waste: 10.0,
            print: 0.0,
            machine_hour: 0.0,
            speed: 50.0,
            work_hour: 0.0,
            setup: 0.0,
            profit: 50.0,
            least: 0.0,
            days: 10,
        }
    }
}

impl Prices {
    fn sign(&self) -> String {
        if !self.money.trim().is_empty() {
            return self.money.trim().to_string();
        }
        match crate::i18n::language().as_str() {
            "pt-BR" => "R$",
            "de" | "fr" | "it" | "es" | "nl" | "pt" | "fi" | "el" => "€",
            _ => "$",
        }
        .to_string()
    }
}

/// The order: the fields beside the prices.
#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub client: String,
    pub job: String,
    pub notes: String,
    pub count: u32,
    /// Minutes of work on the whole order.
    pub minutes: f64,
    /// The outline is cut.
    pub cut: bool,
    /// Percent taken off the price.
    pub discount: f64,
    pub prices: Prices,
}

impl Default for Quote {
    fn default() -> Self {
        Quote {
            client: String::new(),
            job: String::new(),
            notes: String::new(),
            count: 1,
            minutes: 0.0,
            cut: false,
            discount: 0.0,
            prices: Prices::default(),
        }
    }
}

/// What the art measures.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Measures {
    pub width: f64,
    pub height: f64,
    /// The length of its outlines, mm.
    pub cut: f64,
}

/// What each part of an order costs, for all its pieces.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Costs {
    pub material: f64,
    pub print: f64,
    pub cut: f64,
    pub work: f64,
    pub setup: f64,
    /// Cutting time, seconds.
    pub seconds: f64,
    pub cost: f64,
    pub price: f64,
}

pub fn costs(q: &Quote, m: &Measures) -> Costs {
    let p = &q.prices;
    let n = f64::from(q.count.max(1));
    let area = m.width * m.height / 1e6 * n;
    let taken = area * (1.0 + p.waste / 100.0);
    let mut c = Costs {
        material: taken * p.materials.get(p.material).map_or(0.0, |m| m.price),
        print: area * p.print,
        work: q.minutes / 60.0 * p.work_hour,
        setup: p.setup,
        ..Costs::default()
    };
    if q.cut {
        c.seconds = m.cut * n / p.speed.max(0.01);
        c.cut = c.seconds / 3600.0 * p.machine_hour;
    }
    c.cost = c.material + c.print + c.cut + c.work + c.setup;
    c.price = (c.cost * (1.0 + p.profit / 100.0) * (1.0 - q.discount / 100.0)).max(p.least);
    c
}

impl App {
    pub fn quote_measures(&self) -> Option<Measures> {
        let b = self.drawn_selection_box()?;
        let cut = self
            .tracecut_outlines(&self.selection)
            .iter()
            .flatten()
            .map(tracedraw_core::shaping::path_length)
            .sum();
        Some(Measures { width: b.width(), height: b.height(), cut })
    }

    pub fn open_quote(&mut self) {
        let mut q = (*self.more.quote).clone();
        q.prices = self.settings.quote.clone();
        if q.prices.materials.is_empty() {
            q.prices.materials = Prices::default().materials;
        }
        q.job = self.document_title().trim_end_matches('*').to_string();
        self.dialog = Dialog::Quote(Box::new(q));
    }

    /// The page for the client: what it is, how many and what it costs;
    /// not what it is made of.
    pub fn quote_page(&self, q: &Quote) -> Option<tracedraw_core::Document> {
        let m = self.quote_measures()?;
        let c = costs(q, &m);
        let sign = q.prices.sign();
        let n = f64::from(q.count.max(1));
        let (w, x) = (A4.width, 15.0);
        let mut s = Sheet::new(self, trf("quote.title", &[("job", q.job.trim())]), A4);
        s.text(x, 15.0, &tr("quote.heading"), 22.0, true, TextAlign::Left);
        s.text(w - x, 15.0, &q.prices.company, 12.0, true, TextAlign::Right);
        s.text(w - x, 21.0, &q.prices.contact, 9.0, false, TextAlign::Right);
        s.line(x, 28.0, w - x, 28.0, 0.4);
        s.text(w - x, 32.0, &format!("{}: {}", tr("approval.date"), today()), 11.0, false, TextAlign::Right);
        if !q.client.trim().is_empty() {
            s.text(x, 32.0, &format!("{}: {}", tr("approval.client"), q.client.trim()), 11.0, false, TextAlign::Left);
        }
        s.area(x, 42.0, w - 2.0 * x, 90.0, Fill::None, 0.2);
        let img = self.art_for_sheet(w - 2.0 * x - 10.0, 80.0)?;
        s.picture(x + 5.0, 47.0, w - 2.0 * x - 10.0, 80.0, &img, &q.job);
        let mut y = 142.0;
        let columns = [x, 125.0, 160.0, w - x];
        for (at, key, side) in [
            (columns[0], "quote.item", TextAlign::Left),
            (columns[1], "quote.count", TextAlign::Right),
            (columns[2], "quote.each", TextAlign::Right),
            (columns[3], "quote.total", TextAlign::Right),
        ] {
            s.text(at, y, &tr(key), 10.0, true, side);
        }
        y += 6.0;
        s.line(x, y, w - x, y, 0.3);
        y += 3.0;
        s.text(columns[0], y, q.job.trim(), 11.0, false, TextAlign::Left);
        s.text(columns[1], y, &q.count.max(1).to_string(), 11.0, false, TextAlign::Right);
        s.text(columns[2], y, &money(c.price / n, &sign), 11.0, false, TextAlign::Right);
        s.text(columns[3], y, &money(c.price, &sign), 11.0, false, TextAlign::Right);
        y += 6.0;
        let u = self.units;
        let mut words = format!(
            "{} x {}",
            crate::tracecut_cut::fmt_len(u, m.width),
            crate::tracecut_cut::fmt_len(u, m.height)
        );
        if let Some(k) = q.prices.materials.get(q.prices.material).filter(|k| !k.name.trim().is_empty()) {
            words = format!("{words}, {}", k.name.trim());
        }
        s.text(columns[0], y, &words, 9.0, false, TextAlign::Left);
        y += 8.0;
        s.line(x, y, w - x, y, 0.3);
        y += 4.0;
        s.text(w - x, y, &format!("{}: {}", tr("quote.total"), money(c.price, &sign)), 15.0, true, TextAlign::Right);
        y += 14.0;
        if q.prices.days > 0 {
            s.text(x, y, &trf("quote.stands", &[("n", &q.prices.days.to_string())]), 10.0, false, TextAlign::Left);
            y += 8.0;
        }
        if !q.notes.trim().is_empty() {
            s.paragraph(x, y, w - 2.0 * x, q.notes.trim(), 10.0);
        }
        Some(s.doc)
    }
}

pub fn dialog(app: &mut App, ctx: &Context, st: &mut Quote, close: &mut bool) {
    let mut make = None;
    // The outlines are measured again only when the selection changes.
    let id = egui::Id::new("quote_measures");
    type Kept = ((u64, Vec<tracedraw_core::ShapeId>), Option<Measures>);
    let key = (app.engine.revision(), app.selection.clone());
    let m = match ctx.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == key) {
        Some(k) => k.1,
        None => {
            let m = app.quote_measures();
            ctx.data_mut(|d| d.insert_temp(id, (key, m)));
            m
        }
    }
    .unwrap_or_default();
    let u = app.units;
    let title = tr("menu.object.quote");
    window(ctx, title.trim_end_matches('.').to_string()).show(ctx, |ui| {
        ui.set_width(560.0);
        let sign = st.prices.sign();
        let number = |ui: &mut egui::Ui, key: &str, v: &mut f64, hi: f64, unit: &str| {
            ui.label(tr(key));
            ui.add(NumField::new(v).range(0.0..=hi).speed(0.1).max_decimals(2).suffix(unit)).rich_tip(keyed(key));
            ui.end_row();
        };
        let words = |ui: &mut egui::Ui, key: &str, v: &mut String| {
            ui.label(tr(key));
            ui.add(egui::TextEdit::singleline(v).desired_width(150.0)).rich_tip(keyed(key));
            ui.end_row();
        };
        let per = |key: &str| format!(" {sign}{}", tr(key));
        ui.horizontal_top(|ui| {
            egui::Grid::new("quote_order").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                words(ui, "quote.client", &mut st.client);
                words(ui, "quote.job", &mut st.job);
                ui.label(tr("quote.count"));
                ui.add(NumField::new(&mut st.count).range(1..=1_000_000).speed(0.2)).rich_tip(keyed("quote.count"));
                ui.end_row();
                number(ui, "quote.minutes", &mut st.minutes, 1e6, " min");
                ui.label("");
                ui.checkbox(&mut st.cut, tr("quote.cut")).rich_tip(keyed("quote.cut"));
                ui.end_row();
                number(ui, "quote.discount", &mut st.discount, 100.0, " %");
                words(ui, "quote.company", &mut st.prices.company);
                words(ui, "quote.contact", &mut st.prices.contact);
                ui.label(tr("quote.notes"));
                ui.add(egui::TextEdit::multiline(&mut st.notes).desired_rows(3).desired_width(150.0))
                    .rich_tip(keyed("quote.notes"));
                ui.end_row();
            });
            ui.add_space(12.0);
            egui::Grid::new("quote_prices").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                let p = &mut st.prices;
                p.material = p.material.min(p.materials.len().saturating_sub(1));
                ui.label(tr("quote.material"));
                ui.horizontal(|ui| {
                    let name = |m: &Material| if m.name.trim().is_empty() { tr("quote.material_none") } else { m.name.clone() };
                    let shown = p.materials.get(p.material).map(name).unwrap_or_default();
                    egui::ComboBox::from_id_salt("quote_material")
                        .selected_text(shown)
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for i in 0..p.materials.len() {
                                let words = name(&p.materials[i]);
                                ui.selectable_value(&mut p.material, i, words);
                            }
                        })
                        .response
                        .rich_tip(keyed("quote.material"));
                    if ui.small_button("+").rich_tip(keyed("quote.material_add")).clicked() {
                        p.materials.push(Material { name: String::new(), price: 0.0 });
                        p.material = p.materials.len() - 1;
                    }
                    if ui
                        .add_enabled(p.materials.len() > 1, egui::Button::new("−").small())
                        .rich_tip(keyed("quote.material_remove"))
                        .clicked()
                    {
                        p.materials.remove(p.material);
                        p.material = p.material.min(p.materials.len() - 1);
                    }
                });
                ui.end_row();
                if let Some(k) = p.materials.get_mut(p.material) {
                    words(ui, "quote.material_name", &mut k.name);
                    number(ui, "quote.material_price", &mut k.price, 1e9, &per("quote.per_m2"));
                }
                number(ui, "quote.waste", &mut p.waste, 1000.0, " %");
                number(ui, "quote.print", &mut p.print, 1e9, &per("quote.per_m2"));
                number(ui, "quote.machine_hour", &mut p.machine_hour, 1e9, &per("quote.per_hour"));
                number(ui, "quote.speed", &mut p.speed, 1e5, " mm/s");
                number(ui, "quote.work_hour", &mut p.work_hour, 1e9, &per("quote.per_hour"));
                number(ui, "quote.setup", &mut p.setup, 1e9, &format!(" {sign}"));
                number(ui, "quote.profit", &mut p.profit, 1e5, " %");
                number(ui, "quote.least", &mut p.least, 1e9, &format!(" {sign}"));
                ui.label(tr("quote.days"));
                ui.add(NumField::new(&mut p.days).range(0..=3650).speed(0.2)).rich_tip(keyed("quote.days"));
                ui.end_row();
                words(ui, "quote.money", &mut p.money);
            });
        });
        ui.separator();
        let c = costs(st, &m);
        let n = f64::from(st.count.max(1));
        ui.label(format!(
            "{} x {}   {:.3} m²   {}",
            crate::tracecut_cut::fmt_len(u, m.width),
            crate::tracecut_cut::fmt_len(u, m.height),
            m.width * m.height / 1e6 * n,
            trf(
                "quote.cut_line",
                &[("m", &format!("{:.2}", m.cut * n / 1000.0)), ("min", &format!("{:.1}", c.seconds / 60.0))]
            ),
        ));
        ui.label(trf(
            "quote.costs",
            &[
                ("material", &money(c.material, &sign)),
                ("print", &money(c.print, &sign)),
                ("cut", &money(c.cut, &sign)),
                ("work", &money(c.work + c.setup, &sign)),
                ("cost", &money(c.cost, &sign)),
            ],
        ));
        ui.label(
            egui::RichText::new(trf(
                "quote.price",
                &[("each", &money(c.price / n, &sign)), ("total", &money(c.price, &sign))],
            ))
            .strong()
            .size(15.0),
        );
        ui.add_space(6.0);
        make = crate::approval_sheet::sheet_buttons(ui, close);
    });
    if make.is_some() || *close {
        // Cancel keeps the prices typed too: they are a list, not this
        // order's.
        if app.settings.quote != st.prices {
            app.settings.quote = st.prices.clone();
            app.settings.save();
        }
    }
    if let Some(pdf) = make {
        *close = true;
        app.more.quote = Box::new(st.clone());
        match app.quote_page(st) {
            Some(doc) => app.open_sheet(doc, pdf),
            None => app.status = tr("approval.nothing"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;
    use tracedraw_core::ShapeKind;

    #[test]
    fn the_price_adds_up() {
        let q = Quote {
            count: 10,
            minutes: 30.0,
            cut: true,
            discount: 10.0,
            prices: Prices {
                materials: vec![Material { name: "Vinyl".into(), price: 40.0 }],
                waste: 25.0,
                print: 20.0,
                machine_hour: 60.0,
                speed: 100.0,
                work_hour: 50.0,
                setup: 15.0,
                profit: 100.0,
                ..Prices::default()
            },
            ..Quote::default()
        };
        // Ten pieces of half a metre by a metre: 5 m².
        let c = costs(&q, &Measures { width: 1000.0, height: 500.0, cut: 3000.0 });
        assert!((c.material - 250.0).abs() < 1e-9);
        assert!((c.print - 100.0).abs() < 1e-9);
        assert!((c.seconds - 300.0).abs() < 1e-9 && (c.cut - 5.0).abs() < 1e-9);
        assert!((c.cost - (250.0 + 100.0 + 5.0 + 25.0 + 15.0)).abs() < 1e-9);
        assert!((c.price - 395.0 * 2.0 * 0.9).abs() < 1e-9);
        let least = Quote { prices: Prices { least: 5000.0, ..q.prices.clone() }, ..q };
        assert_eq!(costs(&least, &Measures::default()).price, 5000.0);
    }

    #[test]
    fn the_page_shows_the_price_and_not_the_costs() {
        let mut app = App::headless();
        let id = app
            .new_shape_styled(
                ShapeKind::Rect { rect: Rect::new(0.0, 0.0, 100.0, 100.0), radius: 0.0, corners: None },
                |s| s.stroke = None,
            )
            .expect("rect");
        app.select(vec![id]);
        let m = app.quote_measures().expect("measured");
        assert!((m.width - 100.0).abs() < 1e-6 && (m.cut - 400.0).abs() < 1e-3, "{m:?}");
        let q = Quote {
            job: "Sign".into(),
            prices: Prices { setup: 617.0, profit: 100.0, money: "X".into(), ..Prices::default() },
            ..Quote::default()
        };
        let doc = app.quote_page(&q).expect("page");
        let all: Vec<String> = doc.pages[0].layers[0]
            .shapes
            .iter()
            .filter_map(|s| match &s.kind {
                ShapeKind::Text { spans, .. } => Some(tracedraw_core::spans_text(spans)),
                _ => None,
            })
            .collect();
        let all = all.join("\n");
        assert!(all.contains("234") && all.contains("Sign"), "{all}");
        assert!(!all.contains("617"), "{all}");
    }
}
