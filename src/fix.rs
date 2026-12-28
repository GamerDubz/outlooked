//! Corrects what can be corrected without a choice. Browsers show the same email as before: what is added is either only for
//! Outlook (comments, mso- properties, a value before the one that browsers take), or what browsers do already.
//! Everything put in here was measured with Word; see `tools/cases9.py` to `tools/cases13.py`.

use crate::css::{self, colour, length, words};
use crate::dom::{Doc, parse};
use crate::json::quote;
use crate::word::{Kind, Look, OUTSIDE, SIDES, Show, Shown, kind, show};

pub struct Fixed {
    pub html: String,
    /// What was corrected, and how often.
    pub done: Vec<(&'static str, usize)>,
    /// What Outlook still does to it.
    pub left: Shown,
}

const IF: &str = "<!--[if mso]>";
const END: &str = "<![endif]-->";
const TABLE: &str = "<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"";

struct Fixer<'a> {
    src: &'a str,
    doc: &'a Doc,
    show: Show<'a>,
    /// From, to and the text to put there.
    edits: Vec<(usize, usize, String)>,
    done: Vec<(&'static str, usize)>,
    /// Elements that have their table.
    held: Vec<usize>,
}

/// Corrects an email. What needs a choice stays, and is in `left`.
pub fn fix(src: &str) -> Fixed {
    let (mut html, mut done) = (src.to_string(), vec![]);
    // A second look finds what only shows once the first things are right.
    for _ in 0..3 {
        let doc = parse(&html);
        let mut show = Show::new(&doc);
        show.page();
        let marks = std::mem::take(&mut show.marks);
        let mut f = Fixer {
            src: &html,
            doc: &doc,
            show,
            edits: vec![],
            done: vec![],
            held: vec![],
        };
        f.all(&marks);
        if f.edits.is_empty() {
            break;
        }
        f.edits.sort_by_key(|e| e.0);
        let (mut o, mut at) = (String::with_capacity(html.len() * 5 / 4), 0);
        for (from, to, text) in &f.edits {
            // Two changes of one place: the first one counts.
            if *from < at {
                continue;
            }
            o += &html[at..*from];
            o += text;
            at = *to;
        }
        o += &html[at..];
        for (code, n) in f.done {
            match done.iter_mut().find(|d: &&mut (&str, usize)| d.0 == code) {
                Some(d) => d.1 += n,
                None => done.push((code, n)),
            }
        }
        html = o;
    }
    let left = show(&html);
    Fixed { html, done, left }
}

impl Fixer<'_> {
    fn count(&mut self, code: &'static str) {
        match self.done.iter_mut().find(|d| d.0 == code) {
            Some(d) => d.1 += 1,
            None => self.done.push((code, 1)),
        }
    }
    fn put(&mut self, at: usize, text: String) {
        self.edits.push((at, at, text));
    }

    fn all(&mut self, marks: &[(&'static str, usize)]) {
        self.values();
        let mut tables: Vec<usize> = vec![];
        for &(code, id) in marks {
            let n = &self.doc.nodes[id];
            let fine = match code {
                "auto-margin" => {
                    n.attr("align").is_none() && self.attribute(id, " align=\"center\"")
                }
                "still-shown" => self.style(id, "mso-hide:all", false),
                "link-inherit" => {
                    n.attr("style").is_some_and(|s| s.contains("inherit")) && {
                        let c = self.handed(n.up, "color").unwrap_or("#000000".into());
                        self.style(id, &format!("color:{c}"), true)
                    }
                }
                "scaled" => {
                    matches!(n.tag.as_str(), "td" | "th" | "tr")
                        && n.attr("height")
                            .and_then(length)
                            .is_some_and(|h| h.1 == "px")
                        && {
                            let h = n.attr("height").and_then(length).unwrap().0;
                            self.style(id, &format!("height:{h}px"), true)
                        }
                }
                "image-size" => self.image(id),
                "image-percent" => self.plain_number(id),
                "flex" => self.columns(id),
                "columns" | "float" => self.columns(n.up),
                "link-padding" => self.button(id),
                "max-width" | "block-width" | "padding" => self.block(id),
                "times" | "lost-colour" | "lost-size" => {
                    let mut t = n.up;
                    while t != 0 && self.doc.nodes[t].tag != "table" {
                        t = self.doc.nodes[t].up;
                    }
                    if t != 0 && !tables.contains(&t) {
                        tables.push(t);
                    }
                    false
                }
                _ => false,
            };
            if fine {
                self.count(code);
            }
        }
        self.fonts(&tables);
    }

    /// Adds to the start tag, behind its name.
    fn attribute(&mut self, id: usize, text: &str) -> bool {
        let n = &self.doc.nodes[id];
        self.put(n.at + 1 + n.tag.len(), text.into());
        true
    }
    /// Adds to the style of an element, before or after what is there.
    fn style(&mut self, id: usize, css: &str, first: bool) -> bool {
        let n = &self.doc.nodes[id];
        let Some((from, to, q)) = attr_at(self.src, n.at, "style") else {
            return self.attribute(id, &format!(" style=\"{}\"", css.replace('"', "'")));
        };
        let css = if q == b'\'' {
            css.replace('\'', "\"")
        } else {
            css.replace('"', "'")
        };
        let old = self.src[from..to].trim();
        if q == 0 || old.contains(&css) {
            return false;
        }
        if first {
            self.put(from, format!("{css};"));
        } else {
            self.put(
                to,
                format!(
                    "{}{css}",
                    if old.is_empty() || old.ends_with(';') {
                        ""
                    } else {
                        ";"
                    }
                ),
            );
        }
        true
    }

    fn look(&mut self, id: usize) -> Look {
        let k = kind(&self.doc.nodes[id].tag);
        self.show.look(
            id,
            if k == Kind::Strange { Kind::Block } else { k },
            &OUTSIDE,
        )
    }
    /// What an element has from its own rules or from those around it, as browsers hand it down.
    fn handed(&mut self, mut id: usize, prop: &str) -> Option<String> {
        while id != 0 {
            let l = self.look(id);
            if let Some(v) = l.get(prop).filter(|v| *v != "inherit") {
                return Some(v.to_string());
            }
            id = self.doc.nodes[id].up;
        }
        None
    }
    fn size(&mut self, id: usize) -> f32 {
        if id == 0 {
            return 16.0;
        }
        let up = self.doc.nodes[id].up;
        match self.look(id).get("font-size").map(length) {
            Some(Some((n, "px"))) => n,
            Some(Some((n, "%"))) => n / 100.0 * self.size(up),
            Some(Some((n, _))) => n * self.size(up),
            _ => self.size(up),
        }
    }
    /// The text styles that a table for Outlook would take away from what is in it.
    fn text(&mut self, id: usize) -> String {
        let mut o = String::new();
        if let Some(f) = self.handed(id, "font-family") {
            o += &format!("font-family:{f};");
        }
        let n = self.size(id);
        if n != 16.0 {
            o += &format!("font-size:{n}px;");
        }
        for k in ["color", "font-weight", "line-height", "text-align"] {
            if let Some(v) = self.handed(id, k).filter(|v| {
                !matches!(
                    (k, v.as_str()),
                    ("font-weight" | "line-height", "normal") | ("text-align", "left")
                )
            }) {
                o += &format!("{k}:{v};");
            }
        }
        if !o.contains("line-height")
            && let Some(v) = self.fraction(id)
        {
            o += &format!("line-height:{v}%;");
        }
        o
    }
    fn fraction(&self, mut id: usize) -> Option<f32> {
        while id != 0 {
            if let Some(d) = css::matched(self.doc, &self.show.sheet, id)
                .iter()
                .rev()
                .find(|d| d.prop == "line-height")
            {
                return d.value.parse::<f32>().ok().map(|n| (n * 100.0).round());
            }
            id = self.doc.nodes[id].up;
        }
        None
    }
    fn decl(&self, id: usize, prop: &str) -> Option<String> {
        css::matched(self.doc, &self.show.sheet, id)
            .into_iter()
            .rev()
            .find(|d| d.prop == prop)
            .map(|d| d.value.to_ascii_lowercase())
    }
    /// Can a comment for Outlook stand around it?
    fn free(&self, id: usize) -> bool {
        let n = &self.doc.nodes[id];
        id != 0
            && n.end.is_some()
            && !n.secret
            && !self.held.contains(&id)
            && matches!(kind(&self.doc.nodes[n.up].tag), Kind::Block | Kind::Cell)
    }
    /// Its own padding and background, for the cell around it. Word keeps no padding on blocks, so it counts once.
    fn cell(&mut self, id: usize) -> (String, [f32; 4]) {
        let l = self.look(id);
        let border = SIDES.iter().any(|s| {
            l.get(&format!("border-{s}-style"))
                .is_some_and(|v| v != "none")
        });
        let pad = SIDES.map(|s| {
            if border {
                0.0
            } else {
                l.px(&format!("padding-{s}"))
            }
        });
        let mut o = String::new();
        if pad.iter().any(|p| *p > 0.0) {
            let [t, r, b, l] = pad;
            o += &match (t == b, r == l, t == r) {
                (true, true, true) => format!("padding:{t}px;"),
                (true, true, _) => format!("padding:{t}px {r}px;"),
                _ => format!("padding:{t}px {r}px {b}px {l}px;"),
            };
        }
        if let Some(c) = l.get("background").filter(|c| *c != "transparent") {
            o += &format!("background-color:{c};");
        }
        (o, pad)
    }

    /// A table around a block holds its width, its padding and its background.
    fn block(&mut self, id: usize) -> bool {
        let n = &self.doc.nodes[id];
        if self.held.contains(&id) {
            return true;
        }
        if !self.free(id)
            || !matches!(
                n.tag.as_str(),
                "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "center"
            )
        {
            return false;
        }
        let (own, pad) = self.cell(id);
        let l = self.look(id);
        let px = |v: Option<String>| {
            v.as_deref()
                .and_then(length)
                .filter(|v| v.1 == "px" && v.0 > 0.0)
                .map(|v| v.0)
        };
        let wide = [px(self.decl(id, "width")), px(self.decl(id, "max-width"))]
            .into_iter()
            .flatten()
            .reduce(f32::min);
        let wide = wide.map(|w| {
            if self
                .decl(id, "box-sizing")
                .is_some_and(|b| b == "border-box")
                || self.show.boxed()
            {
                w
            } else {
                w + pad[1] + pad[3]
            }
        });
        let centred = l.get("margin-left") == Some("auto") && l.get("margin-right") == Some("auto");
        let margin = self.margins(id, &l);
        let (from, to) = (n.at, n.end.unwrap());
        let text = self.text(n.up);
        let align = if centred { " align=\"center\"" } else { "" };
        let width = wide.map_or("100%".into(), |w| format!("{w}"));
        self.put(
            from,
            format!(
                "{IF}{TABLE} width=\"{width}\"{align}{margin}><tr><td style=\"{}\">{END}",
                inside(&format!("{text}{own}"))
            ),
        );
        self.put(to, format!("{IF}</td></tr></table>{END}"));
        self.held.push(id);
        true
    }
    /// The space above and below goes to the table: in its cell it would take the colour of the cell.
    fn margins(&mut self, id: usize, l: &Look) -> String {
        let [top, bottom] = ["margin-top", "margin-bottom"].map(|k| l.px(k).max(0.0));
        if top + bottom == 0.0
            || !self.style(id, "mso-margin-top-alt:0;mso-margin-bottom-alt:0", false)
        {
            return String::new();
        }
        format!(" style=\"margin-top:{top}px;margin-bottom:{bottom}px\"")
    }

    /// One row with a cell for each child.
    fn columns(&mut self, id: usize) -> bool {
        let n = &self.doc.nodes[id];
        let kids: Vec<usize> = n
            .kids
            .iter()
            .copied()
            .filter(|&k| {
                !self.doc.nodes[k].tag.is_empty() || !self.doc.nodes[k].text.trim().is_empty()
            })
            .collect();
        if kids.len() > 1 && kids.iter().all(|k| self.held.contains(k)) {
            return true;
        }
        let flex = self.decl(id, "display").is_some_and(|d| d.contains("flex"));
        let known = |f: &Self, k: usize| {
            ["width", "max-width", "flex-basis"].iter().find_map(|p| {
                f.decl(k, p)
                    .as_deref()
                    .and_then(length)
                    .filter(|v| v.0 > 0.0 && matches!(v.1, "px" | "%"))
            })
        };
        let free = |f: &Self, k: usize| {
            f.doc.nodes[k].end.is_some()
                && !f.doc.nodes[k].secret
                && !f.held.contains(&k)
                && !f.doc.nodes[k].tag.is_empty()
                && !f.doc.nodes[k].tag.contains(':')
        };
        if !(2..=6).contains(&kids.len())
            || !matches!(kind(&n.tag), Kind::Block | Kind::Cell)
            || !kids.iter().all(|&k| free(self, k))
        {
            return false;
        }
        let column = self
            .decl(id, "flex-direction")
            .is_some_and(|d| d.contains("column"));
        let hidden = kids
            .iter()
            .any(|&k| self.look(k).get("display") == Some("none"));
        if hidden || column || self.decl(id, "display").is_some_and(|d| d.contains("grid")) {
            return false;
        }
        let sizes: Vec<_> = kids.iter().map(|&k| known(self, k)).collect();
        if !flex {
            // They may be meant to wrap: only a row that is known to fit is one.
            let side = |f: &Self, k: usize| {
                f.decl(k, "display")
                    .is_some_and(|d| d.starts_with("inline-"))
                    || f.decl(k, "float").is_some_and(|d| d == "left")
            };
            let unit = sizes[0].map(|s| s.1);
            let sum: f32 = sizes.iter().flatten().map(|s| s.0).sum();
            let room = self.room(id);
            if !kids.iter().all(|&k| side(self, k))
                || sizes.iter().any(|s| s.map(|s| s.1) != unit || s.is_none())
                || sum
                    > if unit == Some("%") {
                        100.5
                    } else {
                        room.unwrap_or(700.0)
                    }
            {
                return false;
            }
        }
        let grow: Vec<f32> = kids
            .iter()
            .map(|&k| {
                self.decl(k, "flex")
                    .and_then(|f| f.split_whitespace().next().and_then(|n| n.parse().ok()))
                    .unwrap_or(if flex { 0.0 } else { 1.0 })
            })
            .collect();
        let total: f32 = grow.iter().sum();
        let gap = ["column-gap", "gap"]
            .iter()
            .find_map(|p| {
                self.decl(id, p)
                    .and_then(|g| words(&g).last().and_then(|g| length(g)))
            })
            .filter(|g| g.1 == "px" && g.0 > 0.0 && flex)
            .map(|g| g.0);
        let apart = self
            .decl(id, "justify-content")
            .is_some_and(|j| j == "space-between");
        let valign = match self.decl(id, "align-items").as_deref() {
            Some("center") => "middle",
            Some("end" | "flex-end") => "bottom",
            _ => "top",
        };
        let text = self.text(id);
        let last = kids.len() - 1;
        for (i, &k) in kids.iter().enumerate() {
            let (own, pad) = if kind(&self.doc.nodes[k].tag) == Kind::Block {
                self.cell(k)
            } else {
                (String::new(), [0.0; 4])
            };
            let width = match sizes[i] {
                Some((n, "px")) => format!(
                    " width=\"{}\"",
                    n + if self.show.boxed() {
                        0.0
                    } else {
                        pad[1] + pad[3]
                    }
                ),
                Some((n, u)) => format!(" width=\"{n}{u}\""),
                None if total > 0.0 && grow[i] > 0.0 => {
                    format!(" width=\"{}%\"", (grow[i] / total * 100.0).floor())
                }
                None => String::new(),
            };
            let side = if apart && i == last {
                "text-align:right;"
            } else {
                ""
            };
            let cell = format!(
                "<td{width} valign=\"{valign}\" style=\"{}\">",
                inside(&format!("{text}{side}{own}"))
            );
            let (from, to) = (self.doc.nodes[k].at, self.doc.nodes[k].end.unwrap());
            let before = match (i, gap) {
                (0, _) => {
                    let whole = if sizes.iter().all(|s| s.is_some_and(|s| s.1 == "px")) && !apart {
                        ""
                    } else {
                        " width=\"100%\""
                    };
                    format!("{TABLE}{whole}><tr>")
                }
                (_, Some(g)) => {
                    format!("</td><td style=\"padding:0 0 0 {g}px;font-size:0\">&nbsp;</td>")
                }
                _ => "</td>".into(),
            };
            self.put(from, format!("{IF}{before}{cell}{END}"));
            if i == last {
                self.put(to, format!("{IF}</td></tr></table>{END}"));
            }
            self.held.push(k);
        }
        true
    }
    /// The width that the nearest element around it with one leaves.
    fn room(&self, mut id: usize) -> Option<f32> {
        while id != 0 {
            let n = &self.doc.nodes[id];
            let w = ["max-width", "width"]
                .iter()
                .find_map(|p| self.decl(id, p).as_deref().and_then(length))
                .or(n.attr("width").and_then(length));
            if let Some((w, "px")) = w {
                return Some(w + 0.5);
            }
            id = n.up;
        }
        None
    }

    /// A link with padding that stands alone gets a cell with that padding and its colour.
    fn button(&mut self, id: usize) -> bool {
        let n = &self.doc.nodes[id];
        let up = &self.doc.nodes[n.up];
        let alone = up.kids.iter().all(|&k| {
            k == id || self.doc.nodes[k].tag.is_empty() && self.doc.nodes[k].text.trim().is_empty()
        });
        if !self.free(id) || !alone {
            return false;
        }
        let l = self.look(id);
        if SIDES.iter().any(|s| {
            l.get(&format!("border-{s}-style"))
                .is_some_and(|v| v != "none")
        }) {
            return false;
        }
        let (own, pad) = self.cell(id);
        let wide = self
            .decl(id, "width")
            .as_deref()
            .and_then(length)
            .filter(|w| w.1 == "px" && w.0 > 0.0)
            .map(|w| w.0 + pad[1] + pad[3]);
        let around = self.handed(n.up, "text-align").or(self.aligned(n.up));
        let align = around
            .filter(|a| matches!(a.as_str(), "center" | "right"))
            .map_or(String::new(), |a| format!(" align=\"{a}\""));
        let text = self.text(id);
        // The margins of a paragraph get lost around a table.
        let parent = self.look(n.up);
        let margin = if up.tag == "p" {
            [parent.px("margin-top"), parent.px("margin-bottom")]
        } else {
            [0.0; 2]
        };
        let margin = if margin[0] + margin[1] > 0.0 {
            format!(
                " style=\"margin-top:{}px;margin-bottom:{}px\"",
                margin[0], margin[1]
            )
        } else {
            String::new()
        };
        let width = wide.map_or(String::new(), |w| format!(" width=\"{w}\""));
        self.put(
            n.at,
            format!(
                "{IF}{TABLE}{width}{align}{margin}><tr><td align=\"center\" style=\"{}\">{END}",
                inside(&format!("{text}{own}"))
            ),
        );
        self.put(n.end.unwrap(), format!("{IF}</td></tr></table>{END}"));
        self.held.push(id);
        true
    }
    fn aligned(&self, mut id: usize) -> Option<String> {
        while id != 0 {
            let n = &self.doc.nodes[id];
            if n.tag == "center" {
                return Some("center".into());
            }
            if let Some(a) = n.attr("align").filter(|_| n.tag != "table") {
                return Some(a.to_ascii_lowercase());
            }
            if n.tag == "table" {
                return None;
            }
            id = n.up;
        }
        None
    }

    /// Widths and heights that only CSS has, as attributes. With only one of them Word stretches the picture.
    fn image(&mut self, id: usize) -> bool {
        let l = self.look(id);
        let get = |k: &str| {
            l.get(k)
                .and_then(length)
                .filter(|v| v.1 == "px" && v.0 >= 1.0)
                .map(|v| v.0.round())
        };
        let n = &self.doc.nodes[id];
        match (get("width"), get("height")) {
            (Some(w), Some(h)) if n.attr("width").is_none() && n.attr("height").is_none() => {
                self.attribute(id, &format!(" width=\"{w}\" height=\"{h}\""))
            }
            _ => false,
        }
    }
    fn plain_number(&mut self, id: usize) -> bool {
        let n = &self.doc.nodes[id];
        let Some(v) = n
            .attr("width")
            .and_then(|w| w.trim().strip_suffix("px"))
            .filter(|w| w.parse::<u32>().is_ok())
        else {
            return false;
        };
        let Some((from, to, _)) = attr_at(self.src, n.at, "width") else {
            return false;
        };
        self.edits.push((from, to, v.trim().into()));
        true
    }

    /// Fonts, colours and sizes that stop at a table: a rule for this table, which only Outlook reads.
    fn fonts(&mut self, tables: &[usize]) {
        let mut rules = String::new();
        let mut used: Vec<String> = self
            .doc
            .nodes
            .iter()
            .filter_map(|n| n.attr("id").map(str::to_ascii_lowercase))
            .collect();
        for &t in tables {
            let n = &self.doc.nodes[t];
            let up = n.up;
            let text = self.text(up);
            let css: String = text
                .split_inclusive(';')
                .filter(|d| {
                    ["font-family:", "font-size:", "color:"]
                        .iter()
                        .any(|k| d.starts_with(k))
                })
                .collect();
            if css.is_empty() {
                continue;
            }
            let name = match n.attr("id") {
                Some(i)
                    if !i.is_empty()
                        && i.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) =>
                {
                    i.to_string()
                }
                Some(_) => continue,
                None => {
                    let name = (1..)
                        .map(|i| format!("mso{i}"))
                        .find(|i| !used.contains(i))
                        .unwrap();
                    used.push(name.clone());
                    self.attribute(t, &format!(" id=\"{name}\""));
                    name
                }
            };
            rules += &format!(
                "#{name}{{{}}}\n",
                css.trim_end_matches(';').replace('<', "")
            );
            self.count("fonts");
        }
        if !rules.is_empty() {
            let at = self.head();
            self.put(at, format!("{IF}<style>\n{rules}</style>{END}\n"));
        }
    }
    /// The end of the head, or where the page starts.
    fn head(&self) -> usize {
        let low = self.src.to_ascii_lowercase();
        low.find("</head")
            .or_else(|| {
                self.doc
                    .nodes
                    .iter()
                    .find(|n| n.tag == "body")
                    .map(|n| n.at)
            })
            .or_else(|| {
                self.doc
                    .nodes
                    .get(1)
                    .map(|n| if n.tag.is_empty() { 0 } else { n.at })
            })
            .unwrap_or(0)
    }

    /// Values that Word does not read get one before them that it does.
    fn values(&mut self) {
        let mut places: Vec<(usize, usize)> = vec![];
        for (text, _, at) in &self.doc.styles {
            rules(text, |from, to, head| {
                if head.eq_ignore_ascii_case("@font-face") {
                    let start = at + text[..from].rfind('@').unwrap_or(from);
                    self.edits.push((start, start, "@media screen{".into()));
                    self.edits.push((at + to + 1, at + to + 1, "}".into()));
                    match self.done.iter_mut().find(|d| d.0 == "web-font") {
                        Some(d) => d.1 += 1,
                        None => self.done.push(("web-font", 1)),
                    }
                } else {
                    places.push((at + from, at + to));
                }
            });
        }
        for n in &self.doc.nodes {
            if n.attr("style").is_some()
                && let Some((from, to, q)) = attr_at(self.src, n.at, "style")
                && q != 0
            {
                places.push((from, to));
            }
        }
        // rem goes by the size of the page, if the page says one.
        let rem = !self
            .doc
            .styles
            .iter()
            .any(|(s, ..)| s.replace([' ', '\n'], "").contains("html{"));
        for (from, to) in places {
            let mut seen: Vec<(String, String)> = vec![];
            for (a, b) in declarations(&self.src[from..to]) {
                let d = &self.src[from + a..from + b];
                let Some((k, v)) = d.split_once(':') else {
                    continue;
                };
                let prop = k.trim().to_ascii_lowercase();
                let had = seen.iter().any(|s| {
                    s.0 == prop && css::read(&s.1)
                        || prop == "background" && s.0 == "background-color"
                });
                let v = v.trim();
                if prop == "line-height" {
                    if let Some(n) = v
                        .parse::<f32>()
                        .ok()
                        .filter(|n| n.fract() != 0.0 && *n > 0.0)
                        && !self.src[from..to].contains("mso-line-height-alt")
                    {
                        self.put(
                            from + b,
                            format!(";mso-line-height-alt:{}%", (n * 100.0).round()),
                        );
                        self.count("line-height");
                    }
                } else if !had
                    && !css::read(v)
                    && let Some((as_prop, new, code)) = better(&prop, v, rem)
                {
                    let start = from + a + (d.len() - d.trim_start().len());
                    self.put(start, format!("{as_prop}:{new};"));
                    self.count(code);
                }
                seen.push((prop, v.to_string()));
            }
        }
    }
}

/// The same value in words that Word knows, if there are any.
fn better(prop: &str, v: &str, rem: bool) -> Option<(String, String, &'static str)> {
    let base = prop.split('-').next().unwrap_or(prop);
    let sized = matches!(base, "margin" | "padding" | "width" | "height")
        || matches!(
            prop,
            "font-size" | "max-width" | "letter-spacing" | "text-indent"
        );
    if !(sized
        || matches!(
            prop,
            "color" | "background" | "background-color" | "font" | "background-image"
        )
        || base == "border"
            && !prop.contains("radius")
            && !prop.contains("image")
            && !prop.contains("spacing"))
    {
        return None;
    }
    let (v, strong) = match v.rfind('!') {
        Some(i) if v[i + 1..].trim().eq_ignore_ascii_case("important") => {
            (v[..i].trim(), "!important")
        }
        _ => (v, ""),
    };
    let low = v.to_ascii_lowercase();
    if base == "background" && low.contains("gradient(") {
        // Outlook shows no gradient: its first colour is better than nothing.
        let within = &v[low.find("gradient(")? + 9..];
        let c = split(within).into_iter().find_map(|p| {
            words(p.trim())
                .first()
                .and_then(|w| solid(w.trim_end_matches(')')).or_else(|| solid(w)))
        })?;
        return Some((
            "background-color".into(),
            format!("{c}{strong}"),
            "gradient",
        ));
    }
    let mut code = "unit";
    let new: Option<Vec<String>> = words(v)
        .into_iter()
        .map(|w| {
            if css::read(w) {
                return Some(w.to_string());
            }
            let l = w.to_ascii_lowercase();
            if let Some(c) = solid(w) {
                code = "colour-format";
                return Some(c);
            }
            let (size, high) = l
                .split_once('/')
                .map_or((l.as_str(), None), |(a, b)| (a, Some(b)));
            let n: f32 = size.strip_suffix("rem").filter(|_| rem)?.parse().ok()?;
            Some(format!(
                "{}px{}",
                n * 16.0,
                high.map_or(String::new(), |h| format!("/{h}"))
            ))
        })
        .collect();
    new.map(|w| (prop.to_string(), format!("{}{strong}", w.join(" ")), code))
}

/// Splits at commas outside brackets.
fn split(v: &str) -> Vec<&str> {
    let (mut o, mut from, mut deep) = (vec![], 0, 0);
    for (i, c) in v.char_indices() {
        match c {
            '(' => deep += 1,
            ')' => deep -= 1,
            ',' if deep == 0 => {
                o.push(&v[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    o.push(&v[from..]);
    o
}

/// A colour without transparency as #rrggbb.
fn solid(w: &str) -> Option<String> {
    if let Some(c) = colour(w) {
        return Some(c);
    }
    let l = w.to_ascii_lowercase();
    if let Some(h) = l
        .strip_prefix('#')
        .filter(|h| h.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        return match h.len() {
            4 if h.ends_with('f') => Some(format!("#{}", &h[..3])),
            8 if h.ends_with("ff") => Some(format!("#{}", &h[..6])),
            _ => None,
        };
    }
    let (name, rest) = l.split_once('(')?;
    let parts: Vec<&str> = rest
        .strip_suffix(')')?
        .split([',', ' ', '/'])
        .filter(|p| !p.is_empty())
        .collect();
    if !(3..=4).contains(&parts.len()) {
        return None;
    }
    let share = |p: &str, whole: f32| match p.strip_suffix('%') {
        Some(n) => n.parse::<f32>().ok().map(|n| n / 100.0),
        None => p
            .trim_end_matches("deg")
            .parse::<f32>()
            .ok()
            .map(|n| n / whole),
    };
    if parts.len() == 4 && share(parts[3], 1.0)? < 0.999 {
        return None;
    }
    let rgb = match name {
        "rgb" | "rgba" => [
            share(parts[0], 255.0)?,
            share(parts[1], 255.0)?,
            share(parts[2], 255.0)?,
        ],
        "hsl" | "hsla" => {
            let (h, s, l) = (
                share(parts[0], 360.0)?.rem_euclid(1.0) * 12.0,
                share(parts[1], 100.0)?.clamp(0.0, 1.0),
                share(parts[2], 100.0)?.clamp(0.0, 1.0),
            );
            [0.0, 8.0, 4.0].map(|n| {
                let k = (n + h) % 12.0;
                l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
            })
        }
        _ => return None,
    };
    let [r, g, b] = rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

/// For an attribute between double quotes.
fn inside(css: &str) -> String {
    css.trim_end_matches(';')
        .replace('"', "'")
        .replace('<', "")
        .replace("--", "")
}

/// Where the value of an attribute of the tag at `at` stands, and its quote; 0 if it has none.
fn attr_at(s: &str, at: usize, name: &str) -> Option<(usize, usize, u8)> {
    let b = s.as_bytes();
    let space = |c: u8| c.is_ascii_whitespace();
    let mut i = at + 1;
    while i < b.len() && !space(b[i]) && b[i] != b'>' && b[i] != b'/' {
        i += 1;
    }
    while i < b.len() && b[i] != b'>' {
        if space(b[i]) || b[i] == b'/' {
            i += 1;
            continue;
        }
        let from = i;
        while i < b.len() && !space(b[i]) && !matches!(b[i], b'>' | b'=') {
            i += 1;
        }
        let key = &s[from..i];
        let mut j = i;
        while j < b.len() && space(b[j]) {
            j += 1;
        }
        if b.get(j) != Some(&b'=') {
            continue;
        }
        i = j + 1;
        while i < b.len() && space(b[i]) {
            i += 1;
        }
        let q = b
            .get(i)
            .copied()
            .filter(|q| matches!(q, b'"' | b'\''))
            .unwrap_or(0);
        let start = i + (q != 0) as usize;
        i = start;
        while i < b.len()
            && if q != 0 {
                b[i] != q
            } else {
                !space(b[i]) && b[i] != b'>'
            }
        {
            i += 1;
        }
        if key.eq_ignore_ascii_case(name) {
            return Some((start, i, q));
        }
        i += (q != 0) as usize;
    }
    None
}

/// Calls `f` with the inside of each rule outside of @media, and with what stands before it.
fn rules(s: &str, mut f: impl FnMut(usize, usize, &str)) {
    let b = s.as_bytes();
    let (mut i, mut head, mut deep, mut open) = (0, 0, 0, 0);
    while i < b.len() {
        if b[i..].starts_with(b"/*") {
            i = s[i + 2..].find("*/").map_or(b.len(), |e| i + e + 4);
            if deep == 0 {
                head = i;
            }
            continue;
        }
        match b[i] {
            b'{' => {
                deep += 1;
                if deep == 1 {
                    open = i + 1;
                }
            }
            b'}' if deep > 0 => {
                deep -= 1;
                if deep == 0 {
                    let h = s[head..open - 1].trim().trim_start_matches("<!--").trim();
                    if !h.starts_with('@') || h.eq_ignore_ascii_case("@font-face") {
                        f(open, i, h);
                    }
                    head = i + 1;
                }
            }
            b';' if deep == 0 => head = i + 1,
            _ => {}
        }
        i += 1;
    }
}

/// Where each declaration stands. Entities like `&quot;` do not end one.
fn declarations(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let (mut o, mut from, mut quote, mut deep, mut i) = (vec![], 0, 0u8, 0, 0);
    while i < b.len() {
        match b[i] {
            b'/' if b[i..].starts_with(b"/*") => {
                i = s[i + 2..].find("*/").map_or(b.len(), |e| i + e + 4);
                if s[from..i.min(b.len())].trim_start().starts_with("/*") {
                    from = i.min(b.len());
                }
                continue;
            }
            b'&' if quote == 0 => {
                let end = s[i + 1..]
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '#')
                    .map_or(b.len(), |e| i + 1 + e);
                if b.get(end) == Some(&b';') {
                    i = end;
                }
            }
            c if quote != 0 => {
                if c == quote {
                    quote = 0;
                }
            }
            c @ (b'"' | b'\'') => quote = c,
            b'(' => deep += 1,
            b')' => deep -= 1,
            b';' if deep <= 0 => {
                o.push((from, i));
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let end = from + s[from..].trim_end().len();
    if end > from {
        o.push((from, end));
    }
    o
}

impl Fixed {
    pub fn count(&self) -> usize {
        self.done.iter().map(|d| d.1).sum()
    }
    pub fn json(&self, name: &str) -> String {
        let done: Vec<_> = self
            .done
            .iter()
            .map(|(c, n)| format!("{}:{n}", quote(c)))
            .collect();
        format!(
            "{{\"fixed\":{{{}}},\"left\":{}}}",
            done.join(","),
            self.left.json(name)
        )
    }
    pub fn text(&self) -> String {
        let done: Vec<_> = self
            .done
            .iter()
            .map(|(c, n)| {
                if *n > 1 {
                    format!("{c} x{n}")
                } else {
                    c.to_string()
                }
            })
            .collect();
        if done.is_empty() {
            "nothing here can be corrected without a choice\n".into()
        } else {
            format!("corrected: {}\n", done.join(", "))
        }
    }
}
