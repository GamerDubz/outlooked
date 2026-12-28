//! The part of CSS that Word understands. All of it was measured with Word 16; see `tools/`.

use crate::dom::Doc;

#[derive(Debug, Clone, PartialEq)]
pub struct Decl {
    pub prop: String,
    pub value: String,
    pub important: bool,
    pub line: usize,
    /// The same rule has a value before it that Word reads; that one stays.
    pub had: bool,
}

/// `tag.class` or `#id`; empty parts fit anything.
#[derive(Debug, Default, Clone)]
struct Simple {
    tag: String,
    class: String,
    id: String,
}
#[derive(Debug)]
pub struct Rule {
    path: Vec<Simple>,
    weight: usize,
    pub decls: std::rc::Rc<Vec<Decl>>,
}

#[derive(Default)]
pub struct Sheet {
    pub rules: Vec<Rule>,
    /// Families named by `@font-face`.
    pub fonts: Vec<String>,
    font_line: usize,
    /// Selectors and at-rules that Word skips, with their lines.
    pub skipped: Vec<(String, usize)>,
}

pub fn decls(s: &str, mut line: usize) -> Vec<Decl> {
    let (mut o, mut from, mut quote, mut deep) = (vec![], 0, None, 0);
    let mut add = |t: &str, line: usize| {
        if let Some((k, v)) = t.split_once(':') {
            let line = line + t[..t.len() - t.trim_start().len()].matches('\n').count();
            let v = v.trim();
            let cut = v
                .rfind('!')
                .filter(|&i| v[i + 1..].trim().eq_ignore_ascii_case("important"));
            let (prop, v, important) = (
                k.trim().to_ascii_lowercase(),
                v[..cut.unwrap_or(v.len())].trim(),
                cut.is_some(),
            );
            let had = o.iter().any(|d: &Decl| {
                (d.prop == prop || prop == "background" && d.prop == "background-color")
                    && read(&d.value)
            }) && !read(v);
            o.push(Decl {
                prop,
                value: v.into(),
                important,
                line,
                had,
            });
        }
    };
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), _) => {
                if c == q {
                    quote = None;
                }
            }
            (_, '"' | '\'') => quote = Some(c),
            (_, '(') => deep += 1,
            (_, ')') => deep -= 1,
            (_, ';') if deep <= 0 => {
                add(&s[from..i], line);
                line += s[from..i].matches('\n').count();
                from = i + 1;
            }
            _ => {}
        }
    }
    add(&s[from..], line);
    o
}

/// Does Word read all of this value? Not what only browsers know: functions, rem and the like.
pub fn read(v: &str) -> bool {
    words(v).iter().all(|w| {
        if w.starts_with('#') || w.contains('(') {
            return colour(w).is_some() || w.starts_with("url(");
        }
        !w.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
            || !w.contains(|c: char| c.is_ascii_digit())
            || length(w.split('/').next().unwrap_or(w)).is_some()
    })
}

/// The end of the block that opens at `s[at]`, which is `{`.
fn block(s: &str, at: usize) -> usize {
    let mut deep = 0;
    for (i, c) in s.as_bytes()[at..].iter().enumerate() {
        deep += (*c == b'{') as i32 - (*c == b'}') as i32;
        if deep == 0 {
            return at + i;
        }
    }
    s.len()
}

pub fn sheet(doc: &Doc) -> Sheet {
    let mut o = Sheet::default();
    for (text, first, _) in &doc.styles {
        // Comments become blanks, so that lines stay right.
        let mut s = text.replace("<!--", "    ").replace("-->", "   ");
        while let Some(i) = s.find("/*") {
            let end = s[i + 2..].find("*/").map_or(s.len(), |e| i + e + 4);
            let blank: String = s[i..end].chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect();
            s.replace_range(i..end, &blank);
        }
        let (mut at, mut line, mut counted) = (0, *first, 0);
        while let Some(open) = s[at..].find(['{', ';']).map(|i| at + i) {
            let head = s[at..open].trim();
            line += s[counted..at + (s[at..].len() - s[at..].trim_start().len())].matches('\n').count();
            counted = at + (s[at..].len() - s[at..].trim_start().len());
            if s.as_bytes()[open] == b';' {
                // @import and @charset; a stray ; is nothing.
                if head.starts_with('@') {
                    o.skipped.push((head.into(), line));
                }
                at = open + 1;
                continue;
            }
            let end = block(&s, open);
            let body = &s[open + 1..end];
            if head.starts_with('@') {
                if head.eq_ignore_ascii_case("@font-face") {
                    o.font_line = line;
                    o.fonts.extend(decls(body, line).iter().filter(|d| d.prop == "font-family").map(|d| d.value.trim_matches(['"', '\'']).to_lowercase()));
                } else if !head.starts_with("@page") {
                    o.skipped.push((head.into(), line));
                }
            } else {
                let d = std::rc::Rc::new(decls(body, line + s[counted..open + 1].matches('\n').count()));
                for sel in head.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    match path(sel) {
                        Some((path, weight)) => o.rules.push(Rule { path, weight, decls: d.clone() }),
                        None => o.skipped.push((sel.into(), line)),
                    }
                }
            }
            at = (end + 1).min(s.len());
        }
    }
    o
}

/// Names, classes and ids with spaces between; nothing else is understood.
fn path(sel: &str) -> Option<(Vec<Simple>, usize)> {
    let (mut o, mut weight) = (vec![], 0);
    for w in sel.split_ascii_whitespace() {
        let w = w.to_ascii_lowercase();
        // a:link and a.x:link are fine, .x:link is not.
        let w = w.strip_suffix(":link").filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic())).unwrap_or(&w);
        if w.contains([':', '[', '>', '+', '~', '*']) {
            return None;
        }
        let mut s = Simple::default();
        let cut = w.find(['.', '#']).unwrap_or(w.len());
        s.tag = w[..cut].into();
        match w[cut..].split_at_checked(1) {
            Some((".", c)) if !c.contains(['.', '#']) => s.class = c.into(),
            Some(("#", c)) if !c.contains(['.', '#']) => s.id = c.into(),
            None => {}
            _ => return None,
        }
        weight += (!s.id.is_empty()) as usize * 10000 + (!s.class.is_empty()) as usize * 100 + (!s.tag.is_empty()) as usize;
        o.push(s);
    }
    (!o.is_empty()).then_some((o, weight))
}

/// All that applies to an element, the strongest last.
pub fn matched(doc: &Doc, sheet: &Sheet, id: usize) -> Vec<Decl> {
    let node = &doc.nodes[id];
    let node_id = node.attr("id");
    // Word only considers the first class. Read it once for all target selectors.
    let node_class = node.attr("class").and_then(|c| c.split_ascii_whitespace().next());
    let fits = |s: &Simple, i: usize| {
        let n = &doc.nodes[i];
        (s.tag.is_empty() || s.tag == n.tag)
            && (s.id.is_empty() || n.attr("id").is_some_and(|v| v.eq_ignore_ascii_case(&s.id)))
            // Of several classes Word knows only the first.
            && (s.class.is_empty() || n.attr("class").and_then(|c| c.split_ascii_whitespace().next()).is_some_and(|c| c.eq_ignore_ascii_case(&s.class)))
    };
    let mut hit: Vec<(usize, &Rule)> = vec![];
    'rules: for r in &sheet.rules {
        let (last, before) = r.path.split_last().unwrap();
        if !last.tag.is_empty() && last.tag != node.tag
            || !last.id.is_empty() && !node_id.is_some_and(|v| v.eq_ignore_ascii_case(&last.id))
            || !last.class.is_empty() && !node_class.is_some_and(|v| v.eq_ignore_ascii_case(&last.class))
        {
            continue;
        }
        let mut up = node.up;
        for s in before.iter().rev() {
            while up != 0 && !fits(s, up) {
                up = doc.nodes[up].up;
            }
            if up == 0 {
                continue 'rules;
            }
            up = doc.nodes[up].up;
        }
        hit.push((r.weight, r));
    }
    hit.sort_by_key(|h| h.0);
    let mut o: Vec<Decl> = hit.iter().flat_map(|h| h.1.decls.iter().cloned()).collect();
    if let Some(s) = node.attr("style") {
        o.extend(decls(s, node.line));
    }
    o.sort_by_key(|d| d.important);
    o
}

/// A colour that Word reads: #rgb, #rrggbb, rgb(r, g, b) or a name.
pub fn colour(v: &str) -> Option<String> {
    let v = v.trim().to_ascii_lowercase();
    let good = match v.strip_prefix('#') {
        Some(h) => matches!(h.len(), 3 | 6) && h.bytes().all(|c| c.is_ascii_hexdigit()),
        None => match v.strip_prefix("rgb(").and_then(|r| r.strip_suffix(')')) {
            Some(r) => r.split(',').count() == 3 && r.split(',').all(|n| n.trim().parse::<u8>().is_ok()),
            None => (3..=20).contains(&v.len()) && v.bytes().all(|c| c.is_ascii_lowercase()) && !matches!(v.as_str(), "none" | "inherit" | "initial" | "unset" | "currentcolor" | "repeat" | "center" | "top" | "bottom" | "left" | "right" | "cover" | "contain" | "fixed" | "scroll" | "auto" | "revert"),
        },
    };
    good.then_some(v)
}
/// A length in pixels, or its percentage or em as they are.
pub fn length(v: &str) -> Option<(f32, &'static str)> {
    let v = v.trim();
    let cut = v.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(v.len());
    let n: f32 = v[..cut].trim().parse().ok().filter(|n: &f32| n.is_finite())?;
    let unit = match &v.as_bytes()[cut..] {
        [] => return Some((n, "px")),
        b"%" => return Some((n, "%")),
        &[a, b] => [a.to_ascii_lowercase(), b.to_ascii_lowercase()],
        _ => return None,
    };
    Some(match &unit {
        b"px" => (n, "px"),
        b"pt" => (n / 0.75, "px"),
        b"pc" => (n * 16.0, "px"),
        b"in" => (n * 96.0, "px"),
        b"cm" => (n * 96.0 / 2.54, "px"),
        b"mm" => (n * 9.6 / 2.54, "px"),
        b"em" => (n, "em"),
        b"ex" => (n / 2.0, "em"),
        _ => return None,
    })
}
/// Splits on blanks outside brackets.
pub fn words(v: &str) -> Vec<&str> {
    let (mut o, mut from, mut deep) = (vec![], 0, 0);
    for (i, c) in v.char_indices().chain([(v.len(), ' ')]) {
        deep += (c == '(') as i32 - (c == ')') as i32;
        if c.is_whitespace() && deep <= 0 {
            if i > from {
                o.push(&v[from..i]);
            }
            from = i + c.len_utf8();
        }
    }
    if from < v.len() {
        o.push(&v[from..]);
    }
    o
}

impl Sheet {
    pub fn has_class(&self, c: &str) -> bool {
        self.rules.iter().any(|r| r.path.last().is_some_and(|s| s.class == c))
    }
    pub fn font_line(&self) -> usize {
        self.font_line
    }
}

#[cfg(test)]
mod tests {
    use super::{decls, length};

    #[test]
    fn css_units_and_important_are_ascii_case_insensitive() {
        assert_eq!(length(" 12pT "), Some((16.0, "px")));
        assert_eq!(length("50%"), Some((50.0, "%")));
        assert_eq!(length("1PXextra"), None);
        let declarations = decls("padding: 12pT ! ImPoRtAnT; content: '!'", 1);
        assert_eq!(declarations[0].value, "12pT");
        assert!(declarations[0].important);
        assert_eq!(declarations[1].value, "'!'");
        assert!(!declarations[1].important);
    }
}
