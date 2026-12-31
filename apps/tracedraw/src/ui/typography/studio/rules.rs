//! Structured GSUB rules. Only the worker translates these into feature code.
use super::*;
#[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
pub(super) struct Rule {
    tag: String,
    left: String,
    src: String,
    right: String,
    dest: String,
    rtl: bool,
}
impl Rule {
    pub(super) fn style(&self) -> Option<u8> {
        let n = self.tag.strip_prefix("ss")?.parse::<u8>().ok()?;
        ((1..=20).contains(&n) && self.tag == format!("ss{n:02}")).then_some(n)
    }
    fn valid(&self) -> bool {
        let n = self.src.chars().count();
        let Ok(c) = self.dest.parse::<char>() else {
            return false;
        };
        if self.src == self.dest || self.src.is_empty() {
            return false;
        }
        if self.tag == "calt" {
            return n == 1
                && (!self.left.is_empty() || !self.right.is_empty())
                && self.left.chars().count() <= 12
                && self.right.chars().count() <= 12;
        }
        if !self.left.is_empty() || !self.right.is_empty() {
            return false;
        }
        if self.tag == "liga" {
            return (2..=12).contains(&n)
                && live::side(c).is_none()
                && !(0xfef5..=0xfefc).contains(&(c as u32));
        }
        self.style().is_some() && n == 1
    }
    fn example(&self) -> String {
        format!("{}{}{}", self.left, self.src, self.right)
    }
    fn test(&self, text: &mut String, live: &mut live::Preview) {
        *text = self.example();
        live.enabled = true;
        live.set_style(self.style().unwrap_or(0));
    }
    fn check(&self, p: &Project, editing: Option<&Rule>) -> Result<(), String> {
        if !self.valid() {
            return Err(tr("rules.invalid"));
        }
        if let Some(c) = self
            .example()
            .chars()
            .chain(self.dest.chars())
            .find(|c| !p.glyphs.contains_key(c))
        {
            return Err(format!("{} U+{:04X}", tr("lab.missing"), c as u32));
        }
        if editing.is_none() && p.substitutions.len() >= 512 {
            return Err(tr("rules.limit"));
        }
        if self.tag == "liga"
            && p.liga
                .split_whitespace()
                .any(|s| s.split_once('=').is_some_and(|(seq, _)| seq == self.src))
        {
            return Err(tr("rules.duplicate"));
        }
        for r in &p.substitutions {
            if Some(r) == editing || r.tag != self.tag {
                continue;
            }
            if r.src == self.src && r.left == self.left && r.right == self.right {
                return Err(tr("rules.duplicate"));
            }
            if self.tag == "liga"
                && r.dest == self.dest
                && (r.src.chars().count() != self.src.chars().count() || r.rtl != self.rtl)
            {
                return Err(tr("rules.conflict"));
            }
        }
        Ok(())
    }
}
pub(super) fn readable(p: &Project) -> bool {
    p.substitutions.len() <= 512 && p.substitutions.iter().all(Rule::valid)
}
pub(super) fn layout(p: &Project, c: char) -> (usize, bool) {
    if (0xfef5..=0xfefc).contains(&(c as u32)) {
        return (2, true);
    }
    p.substitutions
        .iter()
        .find(|r| r.tag == "liga" && r.dest.parse::<char>() == Ok(c))
        .map(|r| (r.src.chars().count(), r.rtl))
        .unwrap_or((1, false))
}
#[derive(Clone, Default)]
pub(super) struct Editor {
    pub(super) open: bool,
    draft: Rule,
    editing: Option<Rule>,
}
fn field(ui: &mut egui::Ui, k: &str, v: &mut String) {
    ui.label(tr(k));
    ui.add(
        egui::TextEdit::singleline(v)
            .desired_width(76.)
            .char_limit(12),
    );
}
impl Editor {
    #[cfg(test)]
    pub(super) fn example(&mut self, p: &mut Project) {
        self.open = true;
        for (src, dest) in [("AE", "Æ"), ("ae", "æ")] {
            p.substitutions.push(Rule {
                tag: "liga".into(),
                src: src.into(),
                dest: dest.into(),
                ..Default::default()
            });
        }
        self.draft = p.substitutions[0].clone();
        self.editing = Some(self.draft.clone());
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        p: &mut Project,
        letters: &str,
        text: &mut String,
        live: &mut live::Preview,
    ) {
        if self
            .editing
            .as_ref()
            .is_some_and(|old| !p.substitutions.contains(old))
        {
            self.editing = None;
        }
        let d = &mut self.draft;
        if d.tag.is_empty() {
            d.tag = "liga".into();
        }
        ui.horizontal_wrapped(|ui| {
            for (tag, label) in [
                ("liga", "rules.liga"),
                ("ss01", "rules.style"),
                ("calt", "rules.context"),
            ] {
                let selected = d.tag == tag || (tag == "ss01" && d.style().is_some());
                if ui.selectable_label(selected, tr(label)).clicked() && !selected {
                    d.tag = tag.into();
                    d.left.clear();
                    d.right.clear();
                    d.rtl = false;
                }
            }
            ui.separator();
            if let Some(mut n) = d.style() {
                ui.label("ss");
                ui.add(egui::DragValue::new(&mut n).range(1..=20));
                d.tag = format!("ss{n:02}");
            }
            if d.tag == "calt" {
                field(ui, "rules.left", &mut d.left);
            }
            field(ui, "fs.input", &mut d.src);
            if d.tag == "calt" {
                field(ui, "rules.right", &mut d.right);
            }
            field(ui, "fs.output", &mut d.dest);
            if ui
                .add_enabled(
                    letters.parse::<char>().is_ok(),
                    egui::Button::new(tr("rules.use")),
                )
                .clicked()
            {
                d.dest = letters.into();
            }
            if d.tag == "liga" {
                ui.checkbox(&mut d.rtl, tr("rules.rtl"));
            }
        });
        ui.horizontal_wrapped(|ui| {
            let check = d.check(p, self.editing.as_ref());
            let title = if self.editing.is_some() {
                "rules.save"
            } else {
                "rules.add"
            };
            if ui
                .add_enabled(check.is_ok(), egui::Button::new(tr(title)))
                .clicked()
            {
                if let Some(existing) = p
                    .substitutions
                    .iter_mut()
                    .find(|r| Some(&**r) == self.editing.as_ref())
                {
                    *existing = d.clone();
                } else {
                    p.substitutions.push(d.clone());
                }
                d.test(text, live);
                self.editing = None;
                *d = Rule::default();
            }
            if ui.button(tr("rules.clear")).clicked() {
                self.editing = None;
                *d = Rule::default();
            }
            if !d.src.is_empty() || !d.dest.is_empty() {
                if let Err(e) = check {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
            } else {
                ui.weak(tr("rules.hint"));
            }
        });
        let mut remove = None;
        egui::ScrollArea::vertical()
            .id_salt("ot-substitutions")
            .max_height(96.)
            .show(ui, |ui| {
                for (i, r) in p.substitutions.iter().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.monospace(&r.tag);
                            ui.label(format!(
                                "{}[{}]{} => {}  U+{:04X}",
                                r.left,
                                r.src,
                                r.right,
                                r.dest,
                                r.dest.chars().next().unwrap_or_default() as u32
                            ));
                            if ui.small_button(tr("rules.test")).clicked() {
                                r.test(text, live);
                            }
                            if ui.small_button(tr("desk.edit")).clicked() {
                                *d = r.clone();
                                self.editing = Some(r.clone());
                            }
                            if ui.small_button(tr("rules.remove")).clicked() {
                                remove = Some(i);
                            }
                            if ui.is_rect_visible(ui.min_rect()) {
                                if let Err(e) = r.check(p, Some(r)) {
                                    ui.colored_label(ui.visuals().error_fg_color, e);
                                }
                            }
                        })
                    });
                }
            });
        if let Some(i) = remove {
            p.substitutions.remove(i);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Project {
        let mut p = Project::default();
        for c in "ABCD".chars() {
            assign(
                &mut p,
                &c.to_string(),
                vec![BezPath::from_svg("M0 0H2V3Z").unwrap()],
            )
            .unwrap();
        }
        for (tag, left, src, right, dest) in [
            ("liga", "", "AAA", "", "D"),
            ("ss20", "", "A", "", "C"),
            ("calt", "B", "A", "B", "D"),
        ] {
            let rule = Rule {
                tag: tag.into(),
                left: left.into(),
                src: src.into(),
                right: right.into(),
                dest: dest.into(),
                rtl: false,
            };
            rule.check(&p, None).unwrap();
            p.substitutions.push(rule);
        }
        p
    }
    #[test]
    fn typography_rule_roundtrip() {
        let p = fixture();
        assert_eq!(layout(&p, 'D'), (3, false));
        let state = State {
            project: Arc::new(p.clone()),
            ..Default::default()
        };
        let restored = load_studio(&save_studio(&state).unwrap()).unwrap();
        assert!(restored.base == p);
        assert!(read(&serde_json::to_vec(&p).unwrap()).unwrap() == p);
        let mut r = p.substitutions[0].clone();
        assert!(r.check(&p, None).is_err());
        r.src = "ABZ".into();
        assert!(r.check(&p, None).is_err());
        r.tag = "ss21".into();
        assert!(!r.valid());
    }
    #[test]
    #[ignore = "Desktop Python and FontTools"]
    fn typography_visual_shaping() {
        let src = live::build(&fixture()).unwrap();
        for (text, style, expect) in [
            ("AAA", 0, "D"),
            ("A", 20, "C"),
            ("A", 0, "A"),
            ("BAB", 0, "BDB"),
            ("BA", 0, "BA"),
        ] {
            let proof = compose_with_style(
                &src,
                &Sample {
                    text: text.into(),
                    ..Default::default()
                },
                style,
            )
            .unwrap();
            assert_eq!(proof.details.len(), expect.len());
            for (info, c) in proof.details.iter().zip(expect.chars()) {
                assert!(info.ends_with(&format!("u{:05X}", c as u32)), "{info}");
            }
        }
    }
}
