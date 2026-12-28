//! Reads HTML the way Word does: conditional comments decide what is there, and tags that are left open are closed.

/// The version that Word gives itself: 16 since 2016.
const MSO: f32 = 16.0;

#[derive(Default, Debug)]
pub struct Node {
    /// Lower case; empty for text.
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub kids: Vec<usize>,
    pub up: usize,
    pub line: usize,
    /// Where its tag starts in the source, and where the whole element ends; no end if no tag closes it.
    pub at: usize,
    pub end: Option<usize>,
    /// Inside a comment that only Outlook reads.
    pub secret: bool,
}
impl Node {
    pub fn attr(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
}

pub struct Doc {
    /// The first one holds everything.
    pub nodes: Vec<Node>,
    /// The text of each `<style>`, its line, and where it starts in the source.
    pub styles: Vec<(String, usize, usize)>,
}

/// Is what stands in `<!--[if ...]>` true for Outlook?
pub fn is_true(cond: &str) -> bool {
    let mut t = vec![];
    let mut word = String::new();
    for c in cond.chars().chain([' ']) {
        if c.is_alphanumeric() || c == '.' {
            word.push(c.to_ascii_lowercase());
            continue;
        }
        if !word.is_empty() {
            t.push(std::mem::take(&mut word));
        }
        if "!&|()".contains(c) {
            t.push(c.into());
        }
    }
    fn any(t: &[String], i: &mut usize, deep: usize) -> bool {
        let mut v = all(t, i, deep);
        while t.get(*i).is_some_and(|w| w == "|") {
            *i += 1;
            v |= all(t, i, deep);
        }
        v
    }
    fn all(t: &[String], i: &mut usize, deep: usize) -> bool {
        let mut v = one(t, i, deep);
        while t.get(*i).is_some_and(|w| w == "&") {
            *i += 1;
            v &= one(t, i, deep);
        }
        v
    }
    fn one(t: &[String], i: &mut usize, deep: usize) -> bool {
        let Some(w) = t.get(*i).filter(|_| deep < 50) else { return false };
        *i += 1;
        match w.as_str() {
            "!" => !one(t, i, deep + 1),
            "(" => {
                let v = any(t, i, deep + 1);
                *i += 1;
                v
            }
            "true" | "vml" => true,
            op @ ("gte" | "gt" | "lte" | "lt") => {
                let name = t.get(*i).is_some_and(|w| w == "mso");
                let n: f32 = t.get(*i + 1).and_then(|n| n.parse().ok()).unwrap_or(99.0);
                *i += 2;
                name && match op {
                    "gte" => MSO >= n,
                    "gt" => MSO > n,
                    "lte" => MSO <= n,
                    _ => MSO < n,
                }
            }
            w => {
                let n: Option<f32> = t.get(*i).and_then(|n| n.parse().ok());
                *i += n.is_some() as usize;
                w == "mso" && n.is_none_or(|n| n == MSO)
            }
        }
    }
    any(&t, &mut 0, 0)
}

/// Position of `what` in `s` from `at`, small and capital letters alike.
fn find(s: &str, at: usize, what: &str) -> Option<usize> {
    let (b, w) = (s.as_bytes(), what.as_bytes());
    (at..(b.len() + 1).saturating_sub(w.len())).find(|&i| b[i].eq_ignore_ascii_case(&w[0]) && b[i..i + w.len()].eq_ignore_ascii_case(w))
}

/// `&amp;` and the like.
pub fn plain(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        o += &rest[..i];
        rest = &rest[i + 1..];
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '#').unwrap_or(rest.len());
        let name = &rest[..end];
        let c = if let Some(n) = name.strip_prefix('#') {
            let n = n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok());
            n.and_then(char::from_u32).filter(|c| *c != '\0')
        } else {
            const NAMES: [(&str, char); 38] = [
                ("amp", '&'), ("lt", '<'), ("gt", '>'), ("quot", '"'), ("apos", '\''), ("nbsp", '\u{A0}'), ("copy", '©'), ("reg", '®'), ("trade", '™'), ("hellip", '…'), ("mdash", '—'), ("ndash", '–'), ("lsquo", '‘'),
                ("rsquo", '’'), ("ldquo", '“'), ("rdquo", '”'), ("bull", '•'), ("middot", '·'), ("rarr", '→'), ("larr", '←'), ("raquo", '»'), ("laquo", '«'), ("rsaquo", '›'), ("lsaquo", '‹'), ("euro", '€'), ("pound", '£'),
                ("yen", '¥'), ("cent", '¢'), ("sect", '§'), ("deg", '°'), ("times", '×'), ("zwnj", '\u{200C}'), ("zwj", '\u{200D}'), ("shy", '\u{AD}'), ("ensp", '\u{2002}'), ("emsp", '\u{2003}'), ("thinsp", '\u{2009}'), ("check", '✓'),
            ];
            NAMES.iter().find(|n| n.0 == name).map(|n| n.1)
        };
        match c {
            Some(c) => {
                o.push(c);
                rest = rest[end..].strip_prefix(';').unwrap_or(&rest[end..]);
            }
            None => o.push('&'),
        }
    }
    o + rest
}

fn empty(t: &str) -> bool {
    matches!(t, "br" | "img" | "hr" | "meta" | "link" | "input" | "area" | "base" | "col" | "embed" | "source" | "track" | "wbr" | "param" | "v:fill" | "v:stroke" | "v:imagedata" | "w:anchorlock")
}
/// Tags that a new block closes when they are open.
fn block(t: &str) -> bool {
    matches!(t, "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "dl" | "dt" | "dd" | "blockquote" | "pre" | "center" | "address" | "form" | "hr" | "table" | "fieldset")
}

pub fn parse(s: &str) -> Doc {
    let mut d = Doc { nodes: vec![Node::default()], styles: vec![] };
    let mut open = vec![0usize];
    let mut secret = false;
    let (mut at, mut line, mut counted) = (0, 1, 0);
    let b = s.as_bytes();
    while at < s.len() {
        line += b[counted..at].iter().filter(|c| **c == b'\n').count();
        counted = at;
        let rest = &s[at..];
        if !rest.starts_with('<') {
            let end = rest.find('<').unwrap_or(rest.len());
            text(&mut d, &open, &rest[..end], line);
            at += end;
        } else if rest.starts_with("<!--[if") || rest.starts_with("<![if") {
            // What is true is read like the rest of the page; what is not is skipped.
            let Some(end) = rest.find("]>") else { break };
            at += end + 2;
            if !is_true(&rest[rest.find("[if").unwrap() + 3..end]) {
                at = find(s, at, "<![endif]").unwrap_or(s.len());
            } else {
                secret = rest.starts_with("<!--")
                    && !s[at..].starts_with("<!-->")
                    && !s[at..].starts_with("-->");
            }
        } else if rest.len() > 8 && b[at..at + 9].eq_ignore_ascii_case(b"<![endif]") {
            at += 9;
            secret = false;
            at += if s[at..].starts_with("-->") {
                3
            } else {
                s[at..].starts_with('>') as usize
            };
        } else if rest.starts_with("<!-->") {
            at += 5;
        } else if rest.starts_with("<!--") {
            at += rest.find("-->").map_or(rest.len(), |e| e + 3);
        } else if rest.starts_with("<!") || rest.starts_with("<?") {
            at += rest.find('>').map_or(rest.len(), |e| e + 1);
        } else if rest.starts_with("</") {
            let end = rest.find('>').unwrap_or(rest.len());
            let t = rest[2..end].trim().to_ascii_lowercase();
            at += (end + 1).min(rest.len());
            if let Some(i) = close(&d, &mut open, &t) {
                d.nodes[i].end = Some(at);
            }
        } else if rest[1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            let (tag, attrs, len, shut) = start(rest);
            let from = at;
            at += len;
            if matches!(tag.as_str(), "style" | "script" | "title" | "textarea" | "xml") {
                let end = find(s, at, &format!("</{tag}")).unwrap_or(s.len());
                if tag == "style" {
                    d.styles.push((s[at..end].into(), line, at));
                }
                at = end + s[end..].find('>').map_or(s.len() - end, |e| e + 1);
                continue;
            }
            if matches!(tag.as_str(), "html" | "body") && d.nodes.iter().any(|n| n.tag == tag) {
                continue;
            }
            // What the new tag ends.
            let top = |open: &[usize]| d.nodes[*open.last().unwrap()].tag.clone();
            match tag.as_str() {
                "tr" => {
                    while matches!(top(&open).as_str(), "td" | "th" | "tr" | "p")
                        || !wall(&top(&open)) && inside(&d, &open, "tr")
                    {
                        open.pop();
                    }
                }
                "td" | "th" => {
                    while !wall(&top(&open)) && inside(&d, &open, "tr") && top(&open) != "tr"
                        || matches!(top(&open).as_str(), "td" | "th")
                    {
                        open.pop();
                    }
                }
                "tbody" | "thead" | "tfoot" => {
                    while !wall(&top(&open)) && inside(&d, &open, "table") {
                        open.pop();
                    }
                }
                "li" if inside(&d, &open, "li") => {
                    close(&d, &mut open, "li");
                }
                "option" if top(&open) == "option" => {
                    open.pop();
                }
                t if block(t) && inside(&d, &open, "p") => {
                    close(&d, &mut open, "p");
                }
                _ => {}
            }
            let (id, up) = (d.nodes.len(), *open.last().unwrap());
            let leaf = shut && tag.contains(':') || empty(&tag);
            d.nodes.push(Node {
                tag,
                attrs,
                up,
                line,
                at: from,
                end: leaf.then_some(at),
                secret,
                ..Default::default()
            });
            d.nodes[up].kids.push(id);
            if !leaf && open.len() < 400 {
                open.push(id);
            }
        } else {
            text(&mut d, &open, "<", line);
            at += 1;
        }
    }
    d
}

/// A tag whose inside does not close what is outside.
fn wall(t: &str) -> bool {
    matches!(t, "" | "table" | "html" | "body")
}
/// Is one open, inside the same table?
fn inside(d: &Doc, open: &[usize], tag: &str) -> bool {
    for &i in open.iter().rev() {
        let t = &d.nodes[i].tag;
        if t == tag {
            return true;
        }
        if matches!(t.as_str(), "table" | "td" | "th" | "") && tag != "tr" {
            return false;
        }
        if wall(t) || tag == "li" && matches!(t.as_str(), "ul" | "ol") {
            return false;
        }
    }
    false
}
/// Closes the innermost element with this tag, and says which one that was.
fn close(d: &Doc, open: &mut Vec<usize>, tag: &str) -> Option<usize> {
    if let Some(i) = open.iter().rposition(|&i| i > 0 && d.nodes[i].tag == tag) {
        // A stray end tag in a cell must not end the table around it.
        let cell = open
            .iter()
            .rposition(|&i| matches!(d.nodes[i].tag.as_str(), "td" | "th"))
            .unwrap_or(0);
        if i >= cell
            || matches!(
                tag,
                "table" | "tr" | "tbody" | "thead" | "tfoot" | "body" | "html"
            ) && i > 0
        {
            let id = open[i];
            open.truncate(i);
            return Some(id);
        }
    }
    None
}
fn text(d: &mut Doc, open: &[usize], t: &str, line: usize) {
    let (id, up) = (d.nodes.len(), *open.last().unwrap());
    let place = d.nodes[up].tag.as_str();
    if t.trim().is_empty() && matches!(place, "" | "html" | "head" | "table" | "tbody" | "thead" | "tfoot" | "tr") {
        return;
    }
    d.nodes.push(Node { text: plain(t), up, line, ..Default::default() });
    d.nodes[up].kids.push(id);
}

/// Name, attributes and length of the tag that `s` starts with, and if it ends in `/>`.
fn start(s: &str) -> (String, Vec<(String, String)>, usize, bool) {
    let b = s.as_bytes();
    let space = |c: u8| c.is_ascii_whitespace();
    let mut i = 1;
    while i < b.len() && !space(b[i]) && b[i] != b'>' && b[i] != b'/' {
        i += 1;
    }
    let (tag, mut attrs, mut shut) = (s[1..i].to_ascii_lowercase(), vec![], false);
    while i < b.len() && b[i] != b'>' {
        if space(b[i]) || b[i] == b'/' {
            shut = b[i] == b'/';
            i += 1;
            continue;
        }
        shut = false;
        let from = i;
        while i < b.len() && !space(b[i]) && !matches!(b[i], b'>' | b'=') && !(b[i] == b'/' && b.get(i + 1) == Some(&b'>')) {
            i += 1;
        }
        let k = s[from..i].to_ascii_lowercase();
        let mut j = i;
        while j < b.len() && space(b[j]) {
            j += 1;
        }
        let mut v = String::new();
        if b.get(j) == Some(&b'=') {
            i = j + 1;
            while i < b.len() && space(b[i]) {
                i += 1;
            }
            let from = i;
            if let Some(q @ (b'"' | b'\'')) = b.get(i).copied() {
                i += 1;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                v = plain(&s[from + 1..i]);
                i = (i + 1).min(b.len());
            } else {
                while i < b.len() && !space(b[i]) && b[i] != b'>' {
                    i += 1;
                }
                v = plain(&s[from..i]);
            }
        }
        if i == from {
            i += 1;
        }
        attrs.push((k, v));
    }
    (tag, attrs, (i + 1).min(s.len()), shut)
}
