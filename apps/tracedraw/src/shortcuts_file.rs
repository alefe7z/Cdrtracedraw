//! Shortcut keys out of and into a file (Options > Customization >
//! Commands): a `.cdkeys` file CD Draw reads back (the user's own keys of
//! every table), and a list to read, as plain text or as a PDF.

use crate::settings::Settings;
use serde::{Deserialize, Serialize};

/// What a `.cdkeys` file says it is.
pub const FORMAT: &str = "cd-draw-shortcuts";
/// The extension of the file CD Draw reads back.
pub const EXTENSION: &str = "cdkeys";

/// The user's shortcut tables as kept in a `.cdkeys` file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShortcutFile {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub shortcuts: Vec<(String, String)>,
    #[serde(default)]
    pub node_shortcuts: Vec<(String, String)>,
    #[serde(default)]
    pub text_shortcuts: Vec<(String, String)>,
    #[serde(default)]
    pub effect_shortcuts: Vec<(String, String)>,
    #[serde(default)]
    pub space_shortcut: bool,
}

impl ShortcutFile {
    /// The user's keys of `s`.
    pub fn of(s: &Settings) -> Self {
        ShortcutFile {
            format: FORMAT.into(),
            version: 1,
            shortcuts: s.shortcuts.clone(),
            node_shortcuts: s.node_shortcuts.clone(),
            text_shortcuts: s.text_shortcuts.clone(),
            effect_shortcuts: s.effect_shortcuts.clone(),
            space_shortcut: s.space_shortcut,
        }
    }

    /// The file's text.
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// A file's text read back; an error for one that is not a shortcut
    /// file.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: ShortcutFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if f.format != FORMAT {
            return Err(format!("not a {FORMAT} file"));
        }
        Ok(f)
    }

    /// Put these keys in `s` in place of the user's own.
    pub fn apply(self, s: &mut Settings) {
        s.shortcuts = self.shortcuts;
        s.node_shortcuts = self.node_shortcuts;
        s.text_shortcuts = self.text_shortcuts;
        s.effect_shortcuts = self.effect_shortcuts;
        s.space_shortcut = self.space_shortcut;
    }

    /// How many keys the user set, in every table.
    pub fn count(&self) -> usize {
        self.shortcuts.len()
            + self.node_shortcuts.len()
            + self.text_shortcuts.len()
            + self.effect_shortcuts.len()
    }
}

/// One line of the list to read: the keys, the command, where it is,
/// and whether the user set the keys.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub keys: String,
    pub name: String,
    pub place: String,
    pub mine: bool,
}

/// The list as lines of text: a title, a line under it, then a line a
/// command with its keys first, the user's own marked with `*` (and the
/// mark explained at the end when one is).
pub fn report_lines(title: &str, mine_note: &str, rows: &[Row]) -> Vec<String> {
    let w = rows
        .iter()
        .map(|r| r.keys.chars().count() + if r.mine { 2 } else { 0 })
        .max()
        .unwrap_or(0)
        .clamp(8, 28);
    let mut out = vec![title.to_string(), "=".repeat(title.chars().count()), String::new()];
    for r in rows {
        let keys = format!("{}{}", r.keys, if r.mine { " *" } else { "" });
        let pad = (w + 2).saturating_sub(keys.chars().count()).max(2);
        let place = if r.place.is_empty() || r.place == r.name {
            String::new()
        } else {
            format!("   ({})", r.place)
        };
        out.push(format!("{keys}{}{}{place}", " ".repeat(pad), r.name));
    }
    if rows.iter().any(|r| r.mine) {
        out.push(String::new());
        out.push(format!("* {mine_note}"));
    }
    out
}

/// The list as a text file (Windows line ends, so Notepad shows them).
pub fn report_text(lines: &[String]) -> String {
    let mut s = lines.join("\r\n");
    s.push_str("\r\n");
    s
}

/// The list as a PDF: A4 pages of lines in Courier 9 pt, the letters a
/// Western code page has (accents too); others become `?`.
pub fn report_pdf(lines: &[String]) -> Vec<u8> {
    const W: f64 = 595.0;
    const H: f64 = 842.0;
    const MARGIN: f64 = 42.0;
    const SIZE: f64 = 9.0;
    const LEAD: f64 = 12.0;
    // Courier 9 pt is 5.4 pt a letter: the lines are cut to the page.
    let per_line = ((W - 2.0 * MARGIN) / (SIZE * 0.6)) as usize;
    let mut wrapped: Vec<String> = Vec::new();
    for l in lines {
        let chars: Vec<char> = l.chars().collect();
        if chars.is_empty() {
            wrapped.push(String::new());
        }
        for (i, part) in chars.chunks(per_line.max(1)).enumerate() {
            let s: String = part.iter().collect();
            wrapped.push(if i == 0 { s } else { format!("      {s}") });
        }
    }
    let per_page = ((H - 2.0 * MARGIN) / LEAD) as usize;
    let pages: Vec<&[String]> = if wrapped.is_empty() {
        vec![&[][..]]
    } else {
        wrapped.chunks(per_page.max(1)).collect()
    };
    let encode = |s: &str| -> Vec<u8> {
        let mut b = Vec::new();
        for ch in s.chars() {
            let mut buf = [0u8; 4];
            let (enc, _, bad) = encoding_rs::WINDOWS_1252.encode(ch.encode_utf8(&mut buf));
            let c = if bad || enc.len() != 1 { b'?' } else { enc[0] };
            if matches!(c, b'(' | b')' | b'\\') {
                b.push(b'\\');
            }
            b.push(c);
        }
        b
    };
    // Objects: 1 catalog, 2 pages, 3 font, then a page and its content
    // for each page.
    let n = pages.len();
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
    objects.push(format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).into_bytes());
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    for (i, page) in pages.iter().enumerate() {
        let mut content = Vec::new();
        content.extend_from_slice(
            format!("BT /F1 {SIZE} Tf {LEAD} TL {MARGIN} {} Td\n", H - MARGIN - SIZE).as_bytes(),
        );
        for l in page.iter() {
            content.push(b'(');
            content.extend(encode(l));
            content.extend_from_slice(b") Tj T*\n");
        }
        content.extend_from_slice(b"ET\n");
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W} {H}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                5 + 2 * i
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend(content);
        stream.extend_from_slice(b"endstream");
        objects.push(stream);
    }
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).into_bytes());
        out.extend(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).into_bytes());
    for o in offsets {
        out.extend(format!("{o:010} 00000 n \n").into_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .into_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_file_reads_back_what_it_wrote() {
        let mut s = Settings::default();
        s.shortcuts = vec![("menu.file.save".into(), "Ctrl+Alt+S".into())];
        s.node_shortcuts = vec![("tool:shape".into(), "F9".into())];
        s.space_shortcut = true;
        let text = ShortcutFile::of(&s).to_text();
        let back = ShortcutFile::parse(&text).expect("a shortcut file");
        assert_eq!(back.count(), 2);
        let mut t = Settings::default();
        back.apply(&mut t);
        assert_eq!(t.shortcuts, s.shortcuts);
        assert_eq!(t.node_shortcuts, s.node_shortcuts);
        assert!(t.space_shortcut);
        assert!(ShortcutFile::parse("{\"format\":\"other\",\"version\":1}").is_err());
        assert!(ShortcutFile::parse("not json").is_err());
    }

    #[test]
    fn the_list_reads_as_text_and_as_a_pdf() {
        let rows = vec![
            Row {
                keys: "Ctrl+S".into(),
                name: "Salvar".into(),
                place: "Arquivo > Salvar".into(),
                mine: false,
            },
            Row {
                keys: "Q".into(),
                name: "Quebrar vínculo (texto)".into(),
                place: "Objeto > Quebrar vínculo".into(),
                mine: true,
            },
        ];
        let lines = report_lines("CD Draw: teclas de atalho", "seu atalho", &rows);
        let text = report_text(&lines);
        assert!(text.contains("Ctrl+S"));
        assert!(text.contains("Q *"));
        assert!(text.contains("* seu atalho"));
        let pdf = report_pdf(&lines);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        // The accent in Windows-1252, the brackets escaped.
        assert!(pdf.windows(3).any(|w| w == b"v\xEDn"));
        assert!(pdf.windows(2).any(|w| w == b"\\("));
        // Many lines give more than one page.
        let many: Vec<String> = (0..200).map(|i| format!("line {i}")).collect();
        let pdf = report_pdf(&many);
        let s = String::from_utf8_lossy(&pdf);
        // 63 lines a page.
        assert!(s.contains("/Count 4"), "{s}");
    }
}
