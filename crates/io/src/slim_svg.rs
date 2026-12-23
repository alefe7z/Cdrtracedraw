//! A smaller SVG: the same drawing without comments, descriptions,
//! spaces between elements, attributes left at their first value and
//! digits past a thousandth of a unit.

/// Attributes whose value is what a reader takes without them.
const FIRST_VALUES: &[(&str, &str)] = &[
    ("fill-opacity", "1"),
    ("stroke-opacity", "1"),
    ("opacity", "1"),
    ("stop-opacity", "1"),
    ("stroke-dashoffset", "0"),
];

/// Attributes made of lengths and coordinates.
const LENGTHS: &[&str] = &[
    "d", "points", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "fx", "fy",
    "stroke-width", "stroke-dasharray", "stroke-dashoffset", "width", "height",
];

/// `svg` made smaller. Text that is not SVG is given back as it is.
pub fn slim(svg: &str) -> String {
    let Ok(doc) = roxmltree::Document::parse(svg) else {
        return svg.to_string();
    };
    let mut out = String::with_capacity(svg.len() / 2);
    let mut at = 0;
    // Only what lies between and inside tags is changed, on the source
    // itself, so names, entities and embedded files stay as written.
    let b = svg.as_bytes();
    let text_ranges: Vec<_> = doc
        .descendants()
        .filter(|n| n.is_element() && matches!(n.tag_name().name(), "text" | "style"))
        .map(|n| n.range())
        .collect();
    while at < b.len() {
        let rest = &svg[at..];
        if let Some(r) = rest.strip_prefix("<!--") {
            at += 4 + r.find("-->").map_or(r.len(), |i| i + 3);
        } else if rest.starts_with("<title") || rest.starts_with("<desc") || rest.starts_with("<metadata") {
            let name = &rest[1..rest.find([' ', '>', '/']).unwrap_or(rest.len())];
            let close = format!("</{name}>");
            at += rest.find(&close).map_or(rest.len(), |i| i + close.len());
        } else if rest.starts_with('<') {
            let end = tag_end(rest);
            tag(&rest[..end], &mut out);
            at += end;
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = &rest[..end];
            if !text.trim().is_empty() || text_ranges.iter().any(|r| r.contains(&at)) {
                out.push_str(text);
            }
            at += end;
        }
    }
    // A slip here must never cost the drawing.
    if roxmltree::Document::parse(&out).is_ok() {
        out
    } else {
        svg.to_string()
    }
}

/// Where the tag at the start of `s` ends, past quoted values.
fn tag_end(s: &str) -> usize {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return i + 1,
            _ => {}
        }
    }
    s.len()
}

fn tag(s: &str, out: &mut String) {
    let name_end = s
        .find(|c: char| c.is_whitespace() || c == '>' || (c == '/' && !s.starts_with("</")))
        .unwrap_or(s.len());
    if s.starts_with("</") || s.starts_with("<?") || s.starts_with("<!") {
        out.push_str(s);
        return;
    }
    out.push_str(&s[..name_end]);
    let root = &s[..name_end] == "<svg";
    let mut rest = &s[name_end..];
    while let Some(eq) = rest.find('=') {
        let name = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let Some(q) = after.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            break;
        };
        let Some(end) = after[1..].find(q) else { break };
        let value = &after[1..1 + end];
        rest = &after[end + 2..];
        if FIRST_VALUES.contains(&(name, value)) {
            continue;
        }
        out.push(' ');
        out.push_str(name);
        out.push('=');
        out.push(q);
        if !root && LENGTHS.contains(&name) {
            numbers(value, 3, out);
        } else if name.ends_with("ransform") {
            numbers(value, 6, out);
        } else {
            out.push_str(value);
        }
        out.push(q);
    }
    out.push_str(rest.trim());
}

/// `s` with each number at `places` decimals and no space it can do
/// without.
fn numbers(s: &str, places: usize, out: &mut String) {
    let b = s.as_bytes();
    let mut i = 0;
    // Whether the last thing written was a number.
    let mut after_number = false;
    let mut gap = false;
    while i < b.len() {
        let c = b[i];
        let starts = c.is_ascii_digit()
            || (matches!(c, b'-' | b'+' | b'.')
                && b.get(i + 1).is_some_and(|n| n.is_ascii_digit() || *n == b'.'));
        if starts {
            let from = i;
            i += 1;
            let mut dot = c == b'.';
            while i < b.len() {
                match b[i] {
                    b'0'..=b'9' => {}
                    b'.' if !dot => dot = true,
                    b'e' | b'E'
                        if b.get(i + 1).is_some_and(|n| {
                            n.is_ascii_digit() || matches!(n, b'-' | b'+')
                        }) =>
                    {
                        dot = true;
                        i += 1;
                    }
                    _ => break,
                }
                i += 1;
            }
            let text = &s[from..i];
            let short = match text.parse::<f64>() {
                Ok(v) => {
                    let mut t = format!("{v:.places$}");
                    if t.contains('.') {
                        t.truncate(t.trim_end_matches('0').trim_end_matches('.').len());
                    }
                    if t == "-0" {
                        t = "0".into();
                    }
                    t.replacen("0.", ".", usize::from(t.starts_with("0.") || t.starts_with("-0.")))
                }
                Err(_) => text.to_string(),
            };
            if after_number && gap && !short.starts_with('-') {
                out.push(' ');
            }
            out.push_str(&short);
            after_number = true;
            gap = false;
            continue;
        }
        if c.is_ascii_whitespace() || c == b',' {
            gap = true;
            i += 1;
            continue;
        }
        // A letter, a bracket or a unit.
        let ch = s[i..].chars().next().unwrap_or(' ');
        if gap && !after_number && ch.is_alphabetic() && out.ends_with(')') {
            out.push(' ');
        }
        out.push(ch);
        i += ch.len_utf8();
        after_number = false;
        gap = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_smaller_and_draws_the_same() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100mm\" height=\"50mm\" viewBox=\"0 0 100 50\">\n  <title>A</title>\n  <!-- note -->\n  <g opacity=\"1\">\n    <path d=\"M 10.123456 -0.5 L 0.1234567, 20 C 1 2 -3 4 5.00001 6 Z\" fill=\"#ff0000\" transform=\"translate(1.5, 2) rotate(30.1234567891)\"/>\n  </g>\n  <text x=\"1\">a  b</text>\n</svg>";
        let s = slim(svg);
        assert!(s.len() < svg.len() * 3 / 4, "{s}");
        assert!(s.contains("d=\"M10.123-.5L.123 20C1 2-3 4 5 6Z\""), "{s}");
        assert!(s.contains("translate(1.5 2) rotate(30.123457)"), "{s}");
        assert!(s.contains("a  b") && !s.contains("note") && !s.contains("<title"), "{s}");
        assert!(roxmltree::Document::parse(&s).is_ok());
    }

    #[test]
    fn a_page_reads_back_the_same_size() {
        let mut doc = tracedraw_core::Document::new("x", tracedraw_core::geometry::Size::new(50.0, 40.0));
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"50mm\" height=\"40mm\" viewBox=\"0 0 50 40\"><path d=\"M1.23456 2 L30.98765 5.5 Q 10 20 3.3333333 33 Z\"/></svg>";
        let ids = &mut tracedraw_core::id::IdSource::default();
        doc.pages[0].layers[0].shapes = crate::svg_import::parse(svg, ids).unwrap().shapes;
        let long = crate::svg::page_to_svg(&doc, 0);
        let a = crate::svg_import::parse(&long, ids).unwrap().shapes;
        let b = crate::svg_import::parse(&slim(&long), ids).unwrap().shapes;
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            let (a, b) = (a.bounds(), b.bounds());
            assert!((a.x0 - b.x0).abs() < 0.002 && (a.y1 - b.y1).abs() < 0.002);
        }
    }

    #[test]
    fn anything_else_comes_back_untouched() {
        for s in ["", "<svg", "not xml", "<a b='1'"] {
            assert_eq!(slim(s), s);
        }
    }
}
