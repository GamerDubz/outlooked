//! Rewrites an email so that any browser shows it as Outlook with the Word engine does, and notes what got lost.

use crate::css::{self, Sheet, colour, length, words};
use crate::dom::{Doc, parse};
use crate::json::quote;
use crate::remote;

/// 2: the layout breaks; 1: it looks different; 0: good to know.
const FACTS: &[(&str, u8, &str, &str)] = &[
    (
        "flex",
        2,
        "flex and grid are ignored: the items stand below each other",
        "use a table with one row and a cell for each column",
    ),
    (
        "columns",
        2,
        "inline-block is ignored: these blocks stand below each other",
        "put a table for Outlook around them: <!--[if mso]><table><tr><td><![endif]-->",
    ),
    (
        "float",
        2,
        "float is ignored: the block takes the full width, in the normal order",
        "use table cells, or align=\"left\" on a table",
    ),
    (
        "position",
        2,
        "position is ignored: the element stays in the normal order",
        "build the layout with tables",
    ),
    (
        "max-width",
        2,
        "max-width on a block is ignored: it gets as wide as the window",
        "put a table of fixed width for Outlook around it: <!--[if mso]><table width=\"600\" align=\"center\"><tr><td><![endif]-->",
    ),
    (
        "block-width",
        2,
        "width on a block is ignored: it gets as wide as its container",
        "set width on a table or a cell",
    ),
    (
        "image-size",
        2,
        "sizes from CSS are ignored on images: it shows at the size of its file",
        "add width and height attributes, in numbers: <img width=\"600\" height=\"300\">",
    ),
    (
        "image-percent",
        2,
        "a width attribute in % or px is ignored on images: it shows at the size of its file",
        "give the attribute as a plain number",
    ),
    (
        "image-wide",
        2,
        "the image is wider than its cell and pushes the table open",
        "make its width attribute no larger than the cell",
    ),
    (
        "still-shown",
        2,
        "this hidden text shows in Outlook",
        "add mso-hide:all to its style",
    ),
    (
        "svg",
        2,
        "Outlook shows nothing for this tag",
        "use a PNG or JPG image",
    ),
    (
        "padding",
        2,
        "padding on a block is ignored: Outlook only keeps it next to a border",
        "put the padding on a table cell",
    ),
    (
        "link-padding",
        2,
        "padding on links is ignored: the button shrinks to its text",
        "put the background and the padding on the table cell around the link, or use a VML button for Outlook",
    ),
    (
        "auto-margin",
        2,
        "margin:auto does not centre tables",
        "add align=\"center\" to the table",
    ),
    (
        "web-font",
        1,
        "a font from @font-face turns into Times New Roman, whatever comes after it in the list",
        "wrap the @font-face rule in @media screen { }, which Outlook skips",
    ),
    (
        "times",
        1,
        "fonts do not carry into tables: this text turns into Times New Roman",
        "set font-family on the table cells as well",
    ),
    (
        "link-inherit",
        1,
        "color:inherit on a link is ignored: the link turns blue",
        "write the colour itself on the link",
    ),
    (
        "lost-colour",
        1,
        "text colour does not carry into tables: this text turns black",
        "set color on the table cells as well",
    ),
    (
        "lost-size",
        1,
        "text size does not carry into tables: this text goes back to 16px",
        "set font-size on the table cells as well",
    ),
    (
        "background-image",
        1,
        "background images are not shown",
        "set a background colour as well, or draw the image with VML for Outlook",
    ),
    (
        "gradient",
        1,
        "a background with a gradient is dropped, together with any colour in the same rule",
        "set background-color on its own, before the gradient",
    ),
    (
        "colour-format",
        1,
        "Outlook does not read this colour: only #rrggbb, #rgb, rgb() and names",
        "write it as #rrggbb",
    ),
    (
        "radius",
        1,
        "corners are square: border-radius is ignored",
        "accept square corners, or use a VML roundrect for Outlook",
    ),
    (
        "line-height",
        1,
        "a line-height with a fraction and no unit is ignored",
        "add a value for Outlook: line-height:1.5;mso-line-height-alt:150%",
    ),
    (
        "unit",
        1,
        "Outlook does not read this value and skips the rule",
        "use px, pt, em or %, without calc() and var()",
    ),
    (
        "row-padding",
        1,
        "cells in one row share the largest top and bottom padding",
        "give all cells of the row the same top and bottom padding",
    ),
    (
        "html5-tag",
        1,
        "this tag is not known: its styles are ignored and it does not start a new line",
        "use a table or a div inside it",
    ),
    (
        "form",
        1,
        "form fields and buttons do not work: only their text may show",
        "link to a page with the form",
    ),
    (
        "margin-negative",
        1,
        "negative margins are ignored",
        "build the layout without overlaps",
    ),
    (
        "inline-box",
        1,
        "margin and padding on text are ignored",
        "use &nbsp; or a table cell for the space",
    ),
    (
        "image-space",
        1,
        "margin and padding on images are ignored",
        "put the space on the cell around the image",
    ),
    (
        "image-height",
        1,
        "with only one of width and height, Word stretches the image; reports about Outlook differ",
        "give both width and height",
    ),
    (
        "block-height",
        1,
        "height on a block is ignored",
        "set height on a table cell",
    ),
    (
        "opacity",
        1,
        "opacity and visibility are ignored: the element shows in full",
        "use a lighter colour, or display:none",
    ),
    (
        "effects",
        1,
        "shadows, transforms, filters and animations are ignored",
        "check that it looks right without them",
    ),
    (
        "bullets",
        1,
        "list-style and list margins are ignored: bullets stay, at Outlook's own distance",
        "build the list as a table if that matters",
    ),
    (
        "border-spacing",
        1,
        "border-spacing is ignored",
        "use the cellspacing attribute",
    ),
    (
        "second-class",
        1,
        "of several classes on one element Outlook only knows the first: these rules are lost",
        "put the class that matters for Outlook first, or use inline styles",
    ),
    (
        "scaled",
        0,
        "on a display set to 125 % or more this attribute comes out smaller than everything around it",
        "give the size in CSS: style=\"height:40px\" or \"padding:10px\"; --scale 125 shows the difference",
    ),
    (
        "selector",
        0,
        "these selectors are skipped",
        "Outlook knows tag, .class, tag.class, #id and those with spaces between",
    ),
    (
        "media",
        0,
        "@media and other @ rules are skipped: Outlook shows the desktop layout",
        "",
    ),
];

#[derive(Debug, Clone)]
pub struct Found {
    pub code: &'static str,
    pub lines: Vec<usize>,
    pub example: String,
}
impl Found {
    pub fn fact(&self) -> (u8, &'static str, &'static str) {
        FACTS.iter().find(|f| f.0 == self.code).map(|f| (f.1, f.2, f.3)).unwrap()
    }
}

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Kind {
    Block,
    Text,
    Table,
    Row,
    Cell,
    Image,
    /// Known to browsers only.
    Strange,
}

#[derive(Default, Clone)]
pub(crate) struct Look(Vec<(String, String)>);
impl Look {
    pub(crate) fn get(&self, k: &str) -> Option<&str> {
        self.0.iter().find(|p| p.0 == k).map(|p| p.1.as_str())
    }
    fn set(&mut self, k: &str, v: impl Into<String>) {
        match self.0.iter_mut().find(|p| p.0 == k) {
            Some(p) => p.1 = v.into(),
            None => self.0.push((k.into(), v.into())),
        }
    }
    /// A length in pixels; em counts as 16.
    pub(crate) fn px(&self, k: &str) -> f32 {
        match self.get(k).and_then(length) {
            Some((n, "px")) => n,
            Some((n, "em")) => n * 16.0,
            _ => 0.0,
        }
    }
}

/// What the surroundings hand down.
#[derive(Clone, Copy)]
pub(crate) struct Around {
    align: &'static str,
    /// Width of the cell or table, where it is known.
    room: Option<f32>,
    /// Font, colour and size: set outside the innermost table, and set inside it.
    out: [bool; 3],
    set: [bool; 3],
    /// Inside a drawing or a cell that stands in for a block's width.
    held: Option<f32>,
    line_shift: Option<LineShift>,
    /// Does a block around it have a colour? Then `transparent` shows what is behind that block.
    painted: bool,
}

#[derive(Clone, Copy)]
enum LineShift {
    Relative(f32),
    Length(f32, &'static str),
}

/// How the outermost element finds the page.
pub(crate) const OUTSIDE: Around = Around {
    align: "left",
    room: None,
    out: [false; 3],
    set: [false; 3],
    held: None,
    line_shift: None,
    painted: false,
};

pub(crate) const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

pub(crate) struct Show<'a> {
    doc: &'a Doc,
    pub(crate) sheet: Sheet,
    o: String,
    found: Vec<Found>,
    /// The colours of the page and of the cells around, the innermost last.
    ground: Vec<String>,
    images: bool,
    remote: usize,
    /// What sizes that count in dots of the screen are multiplied with.
    dots: f32,
    /// The element that is looked at, and every element that something was found about.
    at: usize,
    pub(crate) marks: Vec<(&'static str, usize)>,
}

pub struct Shown {
    pub html: String,
    /// How many pictures are on the web.
    pub remote: usize,
    pub found: Vec<Found>,
}

const RESET: &str = "table[style*=\"float:left\"]+table[style*=\"float:left\"]{margin-left:3.6px}table[style*=\"float:right\"]+table[style*=\"float:right\"]{margin-right:3.6px}body{margin:8px;font:16px \"Times New Roman\",Times,serif;color:#000;background:#fff;word-wrap:break-word}p,h1,h2,h3,h4,h5,h6{margin:18.67px 0}li>p:not([style*=margin]){margin:0}a[href]{color:#00f;text-decoration:underline}table{font:16px \"Times New Roman\",Times,serif;color:#000;text-align:left;text-indent:0;letter-spacing:normal;text-transform:none;border-spacing:0}td,th{padding:0;vertical-align:middle}td>p:first-child:not([style*=margin]),td>h1:first-child:not([style*=margin]),td>h2:first-child:not([style*=margin]),td>ul:first-child>li:first-child:not([style*=margin]),td>ol:first-child>li:first-child:not([style*=margin]){margin-top:0}td>p:last-child:not([style*=margin]),td>ul:last-child>li:last-child:not([style*=margin]),td>ol:last-child>li:last-child:not([style*=margin]){margin-bottom:0}ul,ol{margin:0;padding:0 0 0 48px}li:first-child{margin-top:18.67px}li:last-child{margin-bottom:18.67px}li li{margin:0!important}ul{list-style:disc}ol{list-style:decimal}hr{border:0;margin:0;height:18.4px;background:linear-gradient(#a0a0a0 50%,#e3e3e3 50%) center/100% 2px no-repeat}blockquote{margin:6.67px 48px}b.v{display:inline-flex;font-weight:inherit;vertical-align:bottom;box-sizing:border-box;background-size:cover;overflow:hidden}b.v>i{font-style:inherit;flex:1;min-width:0}pre,code,tt,kbd,samp{font-family:\"Courier New\",monospace;font-size:13.33px}pre{margin:0;white-space:pre-wrap}";

/// As Outlook shows it, without the pictures on the web.
pub fn show(html: &str) -> Shown {
    show_with(html, false)
}
/// `images` says whether the page may load pictures from the web.
pub fn show_with(html: &str, images: bool) -> Shown {
    show_at(html, images, 100)
}
/// `scale` is that of the display in percent. Word takes some attributes for dots of the screen, so they do not grow with the rest.
pub fn show_at(html: &str, images: bool, scale: u32) -> Shown {
    let doc = parse(html);
    let mut s = Show::new(&doc);
    (s.images, s.dots) = (images, 100.0 / scale.max(1) as f32);
    s.page();
    Shown {
        html: s.o,
        found: s.found,
        remote: s.remote,
    }
}

impl<'a> Show<'a> {
    pub(crate) fn new(doc: &'a Doc) -> Self {
        Show {
            doc,
            sheet: css::sheet(doc),
            o: String::new(),
            found: vec![],
            ground: vec![],
            images: false,
            remote: 0,
            dots: 1.0,
            at: 0,
            marks: vec![],
        }
    }
    /// Does the page count padding into every width?
    pub(crate) fn boxed(&self) -> bool {
        self.doc.styles.iter().any(|(s, ..)| {
            s.replace(char::is_whitespace, "")
                .contains("box-sizing:border-box")
        })
    }
    pub(crate) fn page(&mut self) {
        let (doc, images) = (self.doc, self.images);
        let s = self;
        s.o += &format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"{}\"><meta name=\"referrer\" content=\"no-referrer\"><style>",
            remote::policy(images)
        );
        s.o += RESET;
        s.o += "</style></head>";
        for (sel, line) in std::mem::take(&mut s.sheet.skipped) {
            // Rules for other programs, and states that a picture cannot show, are not worth a word.
            if sel.starts_with('@') {
                s.note("media", line, &sel);
            } else if !sel.contains([':', '['])
                && !sel.contains("u + ")
                && !sel.contains("u+")
                && sel != "*"
            {
                s.note("selector", line, &sel);
            }
        }
        let body = (1..doc.nodes.len()).find(|&i| doc.nodes[i].tag == "body");
        let mut a = OUTSIDE;
        match body {
            Some(b) => {
                let l = s.look(b, Kind::Block, &a);
                let mut css = String::new();
                let ground = s.back(&l, doc.nodes[b].attr("bgcolor"), &mut css);
                s.ground.extend(ground);
                for k in SIDES.map(|s| format!("margin-{s}")) {
                    if let Some(v) = l.get(&k) {
                        css += &format!("{k}:{v};");
                    }
                }
                s.words(&l, &mut css, &mut a);
                s.tag("body", &css, "");
            }
            None => s.o += "<body>",
        }
        s.kids(body.unwrap_or(0), a);
        s.o += "</body></html>";
        s.found.sort_by_key(|f| {
            (
                std::cmp::Reverse(f.fact().0),
                FACTS.iter().position(|x| x.0 == f.code),
            )
        });
    }
}

fn html(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub(crate) fn kind(tag: &str) -> Kind {
    match tag {
        "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "dl" | "dt" | "dd" | "blockquote" | "pre" | "center" | "address" | "form" | "body" | "hr" | "fieldset" | "" | "html" => Kind::Block,
        "table" => Kind::Table,
        "tr" => Kind::Row,
        "td" | "th" => Kind::Cell,
        "img" => Kind::Image,
        "section" | "article" | "header" | "footer" | "main" | "nav" | "aside" | "figure" | "figcaption" | "details" | "summary" | "button" | "label" | "mark" | "time" | "video" | "audio" | "picture" | "select" | "option" | "noscript" | "svg" => Kind::Strange,
        _ => Kind::Text,
    }
}

impl Show<'_> {
    fn note(&mut self, code: &'static str, line: usize, example: &str) {
        self.marks.push((code, self.at));
        match self.found.iter_mut().find(|f| f.code == code) {
            Some(f) => {
                if !f.lines.contains(&line) {
                    f.lines.push(line);
                }
            }
            None => self.found.push(Found { code, lines: vec![line], example: example.chars().take(90).collect() }),
        }
    }
    fn tag(&mut self, tag: &str, css: &str, more: &str) {
        self.o.push('<');
        self.o += tag;
        self.o += more;
        if !css.is_empty() {
            self.o += &format!(" style=\"{}\"", html(css.trim_end_matches(';')));
        }
        self.o.push('>');
    }
    /// How far hair spaces that only Outlook reads lift the text of a link, as React Email writes its buttons.
    fn lifted(&self, id: usize) -> Option<f32> {
        let n = &self.doc.nodes[id];
        if n.tag == "i"
            && n.secret
            && let Some(s) = n.attr("style").filter(|s| s.contains("mso-font-width"))
        {
            return Some(
                css::decls(s, 0)
                    .iter()
                    .find(|d| d.prop == "mso-text-raise")
                    .and_then(|d| length(&d.value))
                    .map_or(0.0, |v| v.0),
            );
        }
        n.kids
            .iter()
            .filter_map(|&k| self.lifted(k))
            .reduce(f32::max)
    }
    /// Is it in a cell with padding for Outlook only? Then that stands in for its own.
    fn padded(&self, id: usize) -> bool {
        let up = &self.doc.nodes[self.doc.nodes[id].up];
        matches!(up.tag.as_str(), "td" | "th")
            && up.attr("style").is_some_and(|s| {
                up.secret && s.contains("padding") || s.contains("mso-padding-alt")
            })
    }
    fn elements(&self, id: usize) -> usize {
        self.doc.nodes[id].kids.iter().filter(|&&k| !self.doc.nodes[k].tag.is_empty() || !self.doc.nodes[k].text.trim().is_empty()).count()
    }

    /// The styles of an element that Word keeps.
    pub(crate) fn look(&mut self, id: usize, kind: Kind, a: &Around) -> Look {
        self.at = id;
        let (doc, mut l) = (self.doc, Look::default());
        let n = &doc.nodes[id];
        if kind != Kind::Strange && let Some(c) = n.attr("class") {
            for c in c.split_ascii_whitespace().skip(1) {
                let c = format!(".{}", c.to_ascii_lowercase());
                if self.sheet.has_class(&c[1..]) {
                    self.note("second-class", n.line, &c);
                }
            }
        }
        let all = css::matched(doc, &self.sheet, id);
        let hidden = all.iter().any(|d| d.prop == "display" && d.value.eq_ignore_ascii_case("none") || d.prop == "mso-hide");
        if hidden {
            l.set("display", "none");
            return l;
        }
        // What only Outlook reads, and a line height with a fraction, which needs it.
        let mut alt: [Option<String>; 4] = [None, None, None, None];
        let mut fraction: Option<(usize, String)> = None;
        for d in all {
            let (v, low) = (d.value.as_str(), d.value.to_ascii_lowercase());
            let shown = || format!("{}:{}", d.prop, d.value);
            // A value before it that Word reads stands in for one that it does not.
            let mut say = |code| {
                if !d.had || !matches!(code, "colour-format" | "unit" | "link-inherit") {
                    self.note(code, d.line, &shown())
                }
            };
            let nothing = matches!(
                low.as_str(),
                "" | "0" | "0px" | "none" | "auto" | "normal" | "inherit" | "initial" | "unset"
            );
            // A name of a side at the end: margin-top, border-left-color.
            let (base, side) = d.prop.split_once('-').unwrap_or((&d.prop, ""));
            match d.prop.as_str() {
                "color" if low == "inherit" && n.tag == "a" && n.attr("href").is_some() => {
                    say("link-inherit");
                    if !d.had {
                        l.set("color", "#0000ff");
                    }
                }
                "color" if low == "inherit" => l.set("color", low),
                "color" => match colour(v) {
                    Some(c) => l.set("color", c),
                    None => say("colour-format"),
                },
                "background" | "background-color" => {
                    if low.contains("gradient(") {
                        say("gradient");
                        continue;
                    }
                    if low.contains("url(") {
                        say("background-image");
                    }
                    let w = words(v);
                    match w.iter().find_map(|w| colour(w)) {
                        Some(c) => l.set("background", c),
                        None if low.contains("rgb") || low.contains("hsl") || low.contains("var(") || low.starts_with('#') => say("colour-format"),
                        None if matches!(low.as_str(), "none" | "transparent" | "0" | "0 0" | "initial") => l.set("background", "transparent"),
                        None => {}
                    }
                }
                "background-image" if low.contains("gradient(") => say("gradient"),
                "background-image" if low.contains("url(") => say("background-image"),
                "font" => {
                    let w = words(v);
                    let Some(i) = w.iter().position(|w| length(w.split('/').next().unwrap()).is_some() && !w.bytes().all(|c| c.is_ascii_digit()) || matches!(*w, "0" | "0/0")) else { continue };
                    for w in &w[..i] {
                        match *w {
                            "bold" | "600" | "700" | "800" | "900" => l.set("font-weight", "bold"),
                            "italic" => l.set("font-style", "italic"),
                            _ => {}
                        }
                    }
                    let (size, high) = w[i].split_once('/').unwrap_or((w[i], ""));
                    l.set("font-size", size_of(size).unwrap_or_default());
                    match length(high) {
                        Some((_, "px")) if !high.ends_with(|c: char| c.is_ascii_alphabetic()) && high != "0" => say("line-height"),
                        Some(_) => l.set("line-height", high),
                        None => {}
                    }
                    l.set("font-family", w[i + 1..].join(" "));
                }
                "font-size" => match size_of(&low) {
                    Some(s) => l.set("font-size", s),
                    None => say("unit"),
                },
                "font-family" => l.set("font-family", v),
                "font-weight" => l.set("font-weight", if matches!(low.as_str(), "bold" | "bolder") || low.parse::<f32>().is_ok_and(|n| n >= 600.0) { "bold" } else { "normal" }),
                "font-style" => l.set("font-style", if low == "italic" || low == "oblique" { "italic" } else { "normal" }),
                "font-variant" if low == "small-caps" => l.set("font-variant", low),
                "line-height" if low == "normal" => l.set("line-height", low),
                "line-height" => match length(&low) {
                    // Whole numbers it knows.
                    Some((n, "px"))
                        if n > 0.0
                            && n.fract() == 0.0
                            && !low.ends_with(|c: char| c.is_ascii_alphabetic()) =>
                    {
                        l.set("line-height", format!("{}%", n * 100.0));
                        fraction = None;
                    }
                    Some((n, "px"))
                        if n != 0.0 && !low.ends_with(|c: char| c.is_ascii_alphabetic()) =>
                    {
                        l.set("line-height", "normal");
                        fraction = Some((d.line, shown()));
                    }
                    Some(_) => {
                        l.set("line-height", low);
                        fraction = None;
                    }
                    None => say("unit"),
                },
                "mso-line-height-alt" if length(&low).is_some() => alt[0] = Some(low),
                "mso-padding-alt" if matches!(kind, Kind::Cell | Kind::Table) => alt[3] = Some(low),
                "mso-margin-top-alt" if length(&low).is_some() => alt[1] = Some(low),
                "mso-margin-bottom-alt" if length(&low).is_some() => alt[2] = Some(low),
                "mso-line-height-rule" => l.set("rule", low),
                "text-align" if matches!(low.as_str(), "left" | "right" | "center" | "justify") => l.set("text-align", low),
                "text-decoration" | "text-decoration-line" => l.set("text-decoration", if low.contains("underline") { "underline" } else if low.contains("line-through") { "line-through" } else { "none" }),
                "text-transform" if matches!(low.as_str(), "uppercase" | "lowercase" | "capitalize" | "none") => l.set("text-transform", low),
                "letter-spacing" | "text-indent" => match length(&low) {
                    Some(_) => l.set(&d.prop, low),
                    None if low == "normal" => l.set(&d.prop, low),
                    None => say("unit"),
                },
                "vertical-align" => l.set("vertical-align", low),
                "width" | "height" | "max-width" => match kind {
                    Kind::Table | Kind::Cell | Kind::Row => match length(&low) {
                        Some((n, u)) if n >= 0.0 => l.set(&d.prop, format!("{n}{u}")),
                        None if !nothing => say("unit"),
                        _ => {}
                    },
                    Kind::Image => l.set(&d.prop, low),
                    // Fine if a table for Outlook around it holds the width.
                    Kind::Block => match length(&low) {
                        Some((n, "px")) if n > 0.0 && d.prop == "height" => say("block-height"),
                        Some((n, "px")) if n > 0.0 && a.held.is_none_or(|h| h > n * 1.1) && n < 2000.0 => say(if d.prop == "width" { "block-width" } else { "max-width" }),
                        _ => {}
                    },
                    _ => {}
                },
                "display" if low.contains("flex") || low.contains("grid") => {
                    if self.elements(id) > 1 {
                        self.note("flex", d.line, &shown());
                    }
                }
                "display" if low.starts_with("inline-") && matches!(kind, Kind::Block | Kind::Table) => {
                    if self.elements(n.up) > 1 {
                        self.note("columns", d.line, &shown());
                    }
                }
                "float" if !nothing && matches!(kind, Kind::Block | Kind::Table) => say("float"),
                "position" if low != "static" && low != "relative" => say("position"),
                "top" | "left" if low != "0" && length(&low).is_some_and(|l| l.0 != 0.0) => say("position"),
                "opacity" if low.parse::<f32>().is_ok_and(|n| n < 0.99) => say("opacity"),
                "visibility" if low == "hidden" => say("opacity"),
                "max-height" if length(&low).is_some_and(|l| l.0 == 0.0) && l.get("font-size").and_then(length).is_none_or(|l| l.0 != 0.0) => l.set("max-height", "0"),
                "box-shadow" | "text-shadow" | "transform" | "filter" | "clip-path" | "animation" | "mix-blend-mode" | "object-fit" if !nothing => say("effects"),
                "list-style" | "list-style-type" if low.contains("none") => say("bullets"),
                "border-collapse" => l.set("border-collapse", low),
                "border-spacing" if !nothing => say("border-spacing"),
                "white-space" if low == "nowrap" && kind == Kind::Cell => l.set("white-space", low),
                _ if d.prop.starts_with("border") && d.prop.contains("radius") => {
                    if !nothing && length(words(&low).first().unwrap_or(&"0")).is_none_or(|l| l.0 != 0.0) {
                        say("radius");
                    }
                }
                _ if matches!(base, "margin" | "padding") => {
                    let w = words(&low);
                    let four = match w.len() {
                        0 => continue,
                        1 => [0, 0, 0, 0],
                        2 => [0, 1, 0, 1],
                        3 => [0, 1, 2, 1],
                        _ => [0, 1, 2, 3],
                    };
                    let mut bad = false;
                    for (i, s) in SIDES.iter().enumerate().filter(|s| side.is_empty() || side == *s.1) {
                        let v = w[if side.is_empty() { four[i] } else { 0 }];
                        match length(v) {
                            Some((n, _)) if n < 0.0 => say("margin-negative"),
                            Some((n, u)) => l.set(&format!("{base}-{s}"), format!("{n}{u}")),
                            None if v == "auto" => l.set(&format!("{base}-{s}"), "auto"),
                            None => bad = true,
                        }
                    }
                    if bad {
                        say("unit");
                    }
                }
                _ if base == "border" => {
                    let (s, part) = side.split_once('-').unwrap_or((side, ""));
                    let (s, part) = if SIDES.contains(&s) { (s, part) } else { ("", s) };
                    let words = words(&low);
                    for (i, s) in SIDES.iter().enumerate().filter(|x| s.is_empty() || s == *x.1) {
                        let w = if part.is_empty() { &words[..] } else { let k = match words.len() { 0 => continue, 1 => 0, 2 => i % 2, 3 => [0, 1, 2, 1][i], _ => i }; &words[k..=k] };
                        if part.is_empty() {
                            l.set(&format!("border-{s}-width"), if w.iter().any(|w| matches!(*w, "none" | "0")) { "0px" } else { "2px" });
                        }
                        for w in w {
                            if let Some((n, u)) = length(w) {
                                l.set(&format!("border-{s}-width"), format!("{n}{u}"));
                            } else if matches!(*w, "solid" | "dashed" | "dotted" | "double" | "none" | "hidden" | "inset" | "outset" | "groove" | "ridge") {
                                l.set(&format!("border-{s}-style"), *w);
                            } else if let Some(c) = colour(w) {
                                l.set(&format!("border-{s}-color"), c);
                            } else if w.contains('(') {
                                say("colour-format");
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let [line, top, bottom, padding] = alt;
        if let Some(p) = padding {
            let w = words(&p);
            for (i, s) in SIDES.iter().enumerate() {
                let k = match w.len() {
                    1 => 0,
                    2 => i % 2,
                    3 => [0, 1, 2, 1][i],
                    _ => i,
                };
                if let Some((n, u)) = w.get(k).and_then(|v| length(v)) {
                    l.set(&format!("padding-{s}"), format!("{n}{u}"));
                }
            }
        }
        match (line, fraction) {
            (Some(v), Some(_)) => l.set("line-height", v),
            (Some(v), None) if l.get("line-height").is_none() => l.set("line-height", v),
            (None, Some((line, shown))) if kind != Kind::Text && kind != Kind::Image => {
                self.note("line-height", line, &shown)
            }
            _ => {}
        }
        for (k, v) in [("margin-top", top), ("margin-bottom", bottom)] {
            if let Some((n, u)) = v.as_deref().and_then(length) {
                l.set(k, format!("{n}{u}"));
            }
        }
        l
    }

    /// Text styles, and what they mean for the elements inside.
    fn words(&mut self, l: &Look, css: &mut String, a: &mut Around) {
        for (k, i) in [("font-family", 0), ("color", 1), ("font-size", 2)] {
            a.set[i] |= l.get(k).is_some();
        }
        if let Some(f) = l.get("font-family") {
            *css += "font-family:";
            *css += &self.family(f);
            css.push(';');
        }
        for k in ["color", "font-size", "font-weight", "font-style", "font-variant", "text-decoration", "text-transform", "letter-spacing", "text-indent"] {
            if let Some(v) = l.get(k) {
                *css += &format!("{k}:{v};");
            }
        }
    }
    /// Line height and alignment, which only blocks have.
    /// Word puts what a line has too much above the text, or below it with %; returns how far that moves text that stands alone.
    fn lines(&self, l: &Look, id: usize, css: &mut String, a: &mut Around) -> Option<String> {
        if let Some(v) = l.get("line-height") {
            a.line_shift = None;
            *css += "line-height:";
            *css += &match length(v) {
                Some((n, "%")) => {
                    a.line_shift = (n > 100.0).then_some(LineShift::Relative((100.0 - n) * 0.00575));
                    format!("{:.3}", n * 0.0115)
                }
                // Lines grow beyond this if their text is larger, unless told not to.
                Some((n, u)) if l.get("rule") != Some("exactly") && n > 0.0 => {
                    a.line_shift = Some(LineShift::Length(n, u));
                    format!("max(1.15em,{n}{u})")
                }
                Some((n, u)) => format!("{n}{u}"),
                None => "normal".into(),
            };
            css.push(';');
        }
        let attr = self.doc.nodes[id].attr("align").map(|v| v.to_ascii_lowercase());
        if let Some(v) = l.get("text-align").or(attr.as_deref()) {
            a.align = match v {
                "center" | "middle" => "center",
                "right" => "right",
                "justify" => "justify",
                _ => "left",
            };
            *css += &format!("text-align:{};", a.align);
        }
        let lone = |&k: &usize| {
            let t = self.doc.nodes[k].tag.as_str();
            t.is_empty() || kind(t) == Kind::Text && !t.starts_with("v:")
        };
        a.line_shift.filter(|_| self.doc.nodes[id].kids.iter().all(lone)).map(|shift| match shift {
            LineShift::Relative(n) => format!("{n:.3}em"),
            LineShift::Length(n, u) => format!("max(0px,({n}{u} - 1.15em)/2)"),
        })
    }
    /// What is inside, moved a little if its lines ask for it.
    fn inside(&mut self, id: usize, a: Around, shift: Option<String>) {
        if let Some(s) = &shift {
            self.o += &format!("<span style=\"position:relative;top:{s}\">");
        }
        self.kids(id, a);
        if shift.is_some() {
            self.o += "</span>";
        }
    }
    fn family(&mut self, f: &str) -> String {
        let mut o = vec![];
        for (i, n) in f.split(',').map(|n| n.trim().trim_matches(['"', '\''])).enumerate() {
            let low = n.to_lowercase();
            if i == 0 && self.sheet.fonts.contains(&low) {
                self.note("web-font", self.sheet.font_line(), f);
                return "\"Times New Roman\",Times,serif".into();
            }
            o.push(match low.as_str() {
                "sans-serif" => "Arial,sans-serif".into(),
                "serif" => "\"Times New Roman\",serif".into(),
                "monospace" => "\"Courier New\",monospace".into(),
                "-apple-system" | "blinkmacsystemfont" | "system-ui" | "ui-sans-serif" | "" | "inherit" => continue,
                _ => format!("\"{}\"", n.replace(['"', '\\'], "")),
            });
        }
        o.push("\"Times New Roman\"".into());
        o.join(",")
    }
    /// Adds the background; gives its colour, if it has one.
    fn back(&self, l: &Look, attr: Option<&str>, css: &mut String) -> Option<String> {
        let attr = attr.and_then(|c| colour(c).or_else(|| colour(&format!("#{c}"))));
        let c = l.get("background").or(attr.as_deref())?;
        *css += &format!("background:{c};");
        (c != "transparent").then(|| c.to_string())
    }
    /// The borders with a width, as CSS; returns their widths.
    fn borders(&self, l: &Look, css: &mut String) -> [f32; 4] {
        SIDES.map(|s| {
            let get = |k: &str| l.get(&format!("border-{s}-{k}"));
            let style = get("style").unwrap_or("none");
            // No border is wider than 6 points.
            let w = get("width").map_or(2.0, |_| l.px(&format!("border-{s}-width"))).min(8.0);
            if matches!(style, "none" | "hidden") || w <= 0.0 {
                return 0.0;
            }
            *css += &format!("border-{s}:{w}px {style} {};", get("color").unwrap_or("#000"));
            w
        })
    }

    fn kids(&mut self, id: usize, a: Around) {
        for &k in &self.doc.nodes[id].kids {
            self.node(k, a);
        }
    }

    fn node(&mut self, id: usize, mut a: Around) {
        let doc = self.doc;
        let n = &doc.nodes[id];
        if n.tag.is_empty() {
            if !n.text.trim().is_empty() {
                for (i, code) in ["times", "lost-colour", "lost-size"].into_iter().enumerate() {
                    if a.out[i] && !a.set[i] {
                        self.at = id;
                        self.note(code, n.line, n.text.trim());
                    }
                }
            }
            self.o += &html(&n.text);
            return;
        }
        let t = n.tag.as_str();
        if let Some(v) = t.strip_prefix("v:") {
            return self.drawing(id, v, a);
        }
        let k = kind(t);
        match t {
            "head" | "meta" | "link" | "base" | "col" | "colgroup" | "template" | "iframe" | "object" | "embed" | "source" | "track" | "param" | "area" | "map" => return,
            "svg" | "canvas" | "math" => return self.note("svg", n.line, &format!("<{t}>")),
            "input" => return self.note("form", n.line, "<input>"),
            "button" | "select" => self.note("form", n.line, &format!("<{t}>")),
            "br" => return self.o += "<br>",
            "hr" => return self.o += "<hr>",
            "table" => return self.table(id, a),
            "img" => return self.image(id, a),
            _ => {}
        }
        let l = self.look(id, k, &a);
        if l.get("display") == Some("none") {
            return;
        }
        let mut css = String::new();
        match k {
            Kind::Block => {
                if l.get("max-height").is_some() && !doc.nodes[id].kids.is_empty() {
                    self.note("still-shown", n.line, "max-height:0");
                }
                self.words(&l, &mut css, &mut a);
                if t == "center" {
                    a.align = "center";
                }
                let shift = self.lines(&l, id, &mut css, &mut a);
                match l.get("background") {
                    Some("transparent") if a.painted => {
                        let ground = self.ground.last().cloned().unwrap_or("#ffffff".into());
                        css += &format!("background:{ground};");
                        a.painted = false;
                    }
                    Some(c) => {
                        a.painted = c != "transparent";
                        self.back(&l, None, &mut css);
                    }
                    None => {}
                }
                let border = self.borders(&l, &mut css);
                let list = matches!(t, "ul" | "ol");
                for (i, s) in SIDES.iter().enumerate() {
                    let pad = l.px(&format!("padding-{s}"));
                    let mut m = l.get(&format!("margin-{s}")).filter(|m| *m != "auto").map(String::from);
                    if border[i] > 0.0 {
                        // The border is drawn outside the text, with its padding.
                        css += &format!("padding-{s}:{pad}px;");
                        if i % 2 == 1 {
                            m = Some(format!("{}px", l.px(&format!("margin-{s}")) - pad - border[i]));
                        }
                    } else if list && l.get(&format!("margin-{s}")).is_some() {
                        self.note("bullets", n.line, &format!("margin-{s}"));
                    } else if pad > 0.0 && !list && !self.padded(id) {
                        self.note("padding", n.line, &format!("padding-{s}:{pad}px"));
                    }
                    // A table ends the paragraph that it stands in, and with it its margins.
                    if t == "p"
                        && n.end.is_none()
                        && n.kids.is_empty()
                        && doc.nodes.get(id + 1).is_some_and(|k| k.tag == "table")
                    {
                        m = Some("0px".into());
                    }
                    if let Some(m) = m.filter(|_| !list) {
                        css += &format!("margin-{s}:{m};");
                    }
                }
                let more = n.attr("start").filter(|s| t == "ol" && s.parse::<u32>().is_ok()).map_or(String::new(), |s| format!(" start=\"{s}\""));
                let t = if matches!(t, "form" | "fieldset" | "address" | "html") { "div" } else { t };
                self.tag(t, &css, &more);
                self.inside(id, a, shift);
                self.o += &format!("</{t}>");
            }
            Kind::Strange => {
                if matches!(t, "section" | "article" | "header" | "footer" | "main" | "nav" | "aside" | "figure") && (n.attr("style").is_some() || n.attr("class").is_some()) {
                    self.note("html5-tag", n.line, &format!("<{t}>"));
                }
                self.o += "<span>";
                self.kids(id, a);
                self.o += "</span>";
            }
            _ => {
                if t == "font" {
                    a.set[0] |= n.attr("face").is_some();
                    a.set[1] |= n.attr("color").is_some();
                    a.set[2] |= n.attr("size").is_some();
                    let size = n.attr("size").and_then(|s| s.parse::<i32>().ok()).map(|s| [10, 13, 16, 18, 24, 32, 48][(s.clamp(1, 7) - 1) as usize]);
                    n.attr("face").iter().for_each(|f| css += &format!("font-family:{};", self.family(f)));
                    n.attr("color").and_then(colour).iter().for_each(|c| css += &format!("color:{c};"));
                    size.iter().for_each(|s| css += &format!("font-size:{s}px;"));
                }
                if t == "i"
                    && n.secret
                    && let Some(p) = n
                        .attr("style")
                        .and_then(|s| {
                            css::decls(s, 0)
                                .into_iter()
                                .find(|d| d.prop == "mso-font-width")
                        })
                        .and_then(|d| length(&d.value))
                        .filter(|p| p.1 == "%" && p.0 > 0.0)
                {
                    let spaces: usize = n
                        .kids
                        .iter()
                        .map(|&k| doc.nodes[k].text.matches('\u{200A}').count())
                        .sum();
                    self.o += &format!(
                        "<span style=\"display:inline-block;width:{:.3}em\"></span>",
                        spaces as f32 * 0.000825 * p.0
                    );
                    return;
                }
                self.words(&l, &mut css, &mut a);
                self.back(&l, None, &mut css);
                // Text has one border all round, or none.
                let mut all = String::new();
                if self.borders(&l, &mut all).iter().all(|w| *w > 0.0) {
                    css += &all;
                }
                let space = |b: &str| SIDES.iter().any(|s| l.px(&format!("{b}-{s}")) > 0.0);
                if t == "a" && space("padding") && self.padded(id) {
                    // The cell is the button.
                } else if let Some(up) = self.lifted(id).filter(|_| t == "a") {
                    css += &format!("display:inline-block;padding:{}px 0;", up / 2.0);
                } else if t == "a" && space("padding") {
                    self.note("link-padding", n.line, "padding on <a>");
                } else if space("padding") || l.px("margin-left") > 0.0 || l.px("margin-right") > 0.0 {
                    self.note("inline-box", n.line, &format!("<{t}>"));
                }
                if let Some(v) = l.get("vertical-align").filter(|v| matches!(*v, "sub" | "super")) {
                    css += &format!("vertical-align:{v};");
                }
                let link = n.attr("href").filter(|_| t == "a");
                let safe = link.map(|h| if ["http:", "https:", "mailto:", "tel:"].iter().any(|p| h.trim().to_ascii_lowercase().starts_with(p)) { h.trim() } else { "#" });
                let more = safe.map_or(String::new(), |h| format!(" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"", html(h)));
                let t = match t {
                    "a" | "b" | "strong" | "i" | "em" | "u" | "s" | "strike" | "del" | "ins" | "sub" | "sup" | "small" | "big" | "code" | "tt" | "kbd" | "samp" | "cite" | "var" => t,
                    _ => "span",
                };
                self.tag(t, &css, &more);
                self.kids(id, a);
                self.o += &format!("</{t}>");
            }
        }
    }

    fn table(&mut self, id: usize, a: Around) {
        let doc = self.doc;
        let n = &doc.nodes[id];
        let l = self.look(id, Kind::Table, &a);
        if l.get("display") == Some("none") {
            return;
        }
        let number = |k: &str| n.attr(k).and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok()).filter(|n| *n >= 0.0);
        let mut b = Around { align: "left", room: a.room, out: std::array::from_fn(|i| a.out[i] || a.set[i]), set: [false; 3], held: None, line_shift: None, painted: false };
        let mut css = String::new();
        self.words(&l, &mut css, &mut b);
        let deep = self.ground.len();
        let ground = self.back(&l, n.attr("bgcolor"), &mut css);
        self.borders(&l, &mut css);
        // max-width counts as the width here, and CSS counts more than the attribute.
        let wide = l.get("max-width").or(l.get("width")).map(String::from).or(n.attr("width").and_then(length).map(|(n, u)| format!("{n}{u}")));
        if let Some(w) = &wide {
            css += &format!("width:{w};");
            b.room = match length(w) {
                Some((n, "px")) => Some(n),
                Some((n, "%")) => a.room.map(|r| r * n / 100.0),
                _ => None,
            };
        } else {
            b.room = None;
        }
        for s in ["top", "bottom"] {
            if let Some(m) = l.get(&format!("margin-{s}")).filter(|m| *m != "auto") {
                css += &format!("margin-{s}:{m};");
            }
        }
        let side = n.attr("align").map(|v| v.to_ascii_lowercase());
        match side.as_deref().unwrap_or(a.align) {
            "center" => css += "margin-left:auto;margin-right:auto;",
            // Outlook leaves a small gap beside a table that others stand next to.
            "left" if side.is_some() => css += "float:left;margin-right:3.6px;",
            "right" if side.is_some() => css += "float:right;margin-left:3.6px;",
            "right" => css += "margin-left:auto;",
            _ if l.get("margin-left") == Some("auto") && l.get("margin-right") == Some("auto") && wide.as_deref() != Some("100%") => self.note("auto-margin", n.line, "margin:0 auto"),
            _ => {}
        }
        if l.get("border-collapse") == Some("collapse") {
            css += "border-collapse:collapse;";
        } else {
            css += &format!(
                "border-spacing:{}px;",
                number("cellspacing").map_or(2.0, |n| n * self.dots)
            );
        }
        if let Some(k) = ["cellspacing", "cellpadding"]
            .into_iter()
            .find(|k| number(k).is_some_and(|n| n > 1.0))
        {
            self.note("scaled", n.line, &format!("{k}=\"{}\"", number(k).unwrap()));
        }
        // Padding on the table goes to its cells.
        let pad = SIDES.map(|s| {
            if l.get(&format!("padding-{s}")).is_some() {
                l.px(&format!("padding-{s}"))
            } else {
                number("cellpadding").map_or(1.0, |n| n * self.dots)
            }
        });
        let line = n
            .attr("border")
            .map_or(0.0, |v| v.trim().parse::<f32>().unwrap_or(1.0));
        if line > 0.0 {
            css += &format!("border:{line}px outset #808080;");
        }
        let mut rows = vec![];
        for &k in &n.kids {
            match doc.nodes[k].tag.as_str() {
                "tr" => rows.push(k),
                "tbody" | "thead" | "tfoot" => {
                    for &r in &doc.nodes[k].kids {
                        if doc.nodes[r].tag == "tr" { rows.push(r) } else { self.node(r, a) }
                    }
                }
                // What does not belong in a table comes before it.
                _ => self.node(k, a),
            }
        }
        self.ground.extend(ground);
        self.tag("table", &css, "");
        for r in rows {
            self.row(r, b, pad, line > 0.0);
        }
        self.o += "</table>";
        self.ground.truncate(deep);
    }

    fn row(&mut self, id: usize, mut a: Around, pad: [f32; 4], lined: bool) {
        let doc = self.doc;
        let n = &doc.nodes[id];
        let l = self.look(id, Kind::Row, &a);
        if l.get("display") == Some("none") {
            return;
        }
        let mut css = String::new();
        self.words(&l, &mut css, &mut a);
        let deep = self.ground.len();
        let ground = self.back(&l, n.attr("bgcolor"), &mut css);
        self.ground.extend(ground);
        let dots = self.dots;
        let high = |l: &Look, n: &crate::dom::Node| {
            l.get("height")
                .and_then(length)
                .or(n.attr("height").and_then(length).map(|h| (h.0 * dots, h.1)))
                .filter(|h| h.1 == "px" && h.0 > 0.0)
        };
        let small = |l: &Look, n: &crate::dom::Node| {
            l.get("height").is_none()
                && n.attr("height")
                    .and_then(length)
                    .is_some_and(|h| h.1 == "px" && h.0 > 1.0)
        };
        if small(&l, n) {
            self.note(
                "scaled",
                n.line,
                &format!("height=\"{}\"", n.attr("height").unwrap()),
            );
        }
        if let Some((h, _)) = high(&l, n) {
            css += &format!("height:{h}px;");
        }
        let row = (l.get("text-align").or(n.attr("align")).unwrap_or("").to_ascii_lowercase(), n.attr("valign").map(|v| v.to_ascii_lowercase()));
        self.tag("tr", &css, "");
        let cells: Vec<(usize, Look, [f32; 4])> = n
            .kids
            .iter()
            .filter(|&&c| matches!(doc.nodes[c].tag.as_str(), "td" | "th"))
            .map(|&c| {
                let l = self.look(c, Kind::Cell, &a);
                let p = std::array::from_fn(|i| { let k = format!("padding-{}", SIDES[i]); if l.get(&k).is_some() { l.px(&k) } else { pad[i] } });
                (c, l, p)
            })
            .filter(|c| c.1.get("display") != Some("none"))
            .collect();
        // All cells of a row get its largest padding above and below.
        let most = [0, 2].map(|i| cells.iter().fold(0f32, |m, c| m.max(c.2[i])));
        if cells.len() > 1 && cells.iter().any(|c| (c.2[0] < most[0] - 1.0 || c.2[2] < most[1] - 1.0) && self.elements(c.0) > 0) {
            self.note("row-padding", n.line, "different padding in one row");
        }
        for (c, l, mut p) in cells {
            (p[0], p[2]) = (most[0], most[1]);
            let n = &doc.nodes[c];
            let (mut css, mut b) = (String::new(), a);
            self.words(&l, &mut css, &mut b);
            let deep = self.ground.len();
            let ground = self.back(&l, n.attr("bgcolor"), &mut css);
            self.ground.extend(ground);
            let border = self.borders(&l, &mut css);
            if lined && border == [0.0; 4] {
                css += "border:1px inset #808080;";
            }
            css += &format!(
                "padding:{}px {}px {}px {}px;box-sizing:border-box;",
                p[0], p[1], p[2], p[3]
            );
            let wide = l.get("width").map(String::from).or(n
                .attr("width")
                .and_then(length)
                .map(|(n, u)| format!("{n}{u}")));
            b.held = b.room.filter(|_| wide.is_none()).map(|r| r - p[1] - p[3]);
            b.room = None;
            if let Some(w) = wide {
                css += &format!("width:{w};");
                if let Some((n, "px")) = length(&w) {
                    b.held = Some(n - p[1] - p[3]);
                    b.room = Some(n - p[1] - p[3]);
                } else if let Some((n, "%")) = length(&w) {
                    b.held = a.room.map(|r| r * n / 100.0);
                }
            } else if n.up != 0 && doc.nodes[id].kids.iter().filter(|&&k| matches!(doc.nodes[k].tag.as_str(), "td" | "th")).count() == 1 {
                b.room = a.room.map(|r| r - p[1] - p[3]);
            }
            if small(&l, n) {
                self.at = c;
                self.note(
                    "scaled",
                    n.line,
                    &format!("height=\"{}\"", n.attr("height").unwrap()),
                );
            }
            if let Some((h, _)) = high(&l, n) {
                css += &format!("height:{h}px;");
            }
            if !row.0.is_empty() || n.tag == "th" {
                b.align = match row.0.as_str() { "center" => "center", "right" => "right", "left" => "left", _ => "center" };
                css += &format!("text-align:{};", b.align);
            }
            let shift = self.lines(&l, c, &mut css, &mut b);
            if let Some(v) = l.get("vertical-align").map(String::from).or(n.attr("valign").map(|v| v.to_ascii_lowercase())).or(row.1.clone()).filter(|v| matches!(v.as_str(), "top" | "bottom" | "middle" | "baseline")) {
                css += &format!("vertical-align:{v};");
            }
            if l.get("white-space").is_some() || n.attr("nowrap").is_some() {
                css += "white-space:nowrap;";
            }
            let mut more = String::new();
            for k in ["colspan", "rowspan"] {
                if let Some(v) = n.attr(k).and_then(|v| v.trim().parse::<u32>().ok()).filter(|v| (2..1000).contains(v)) {
                    more += &format!(" {k}=\"{v}\"");
                }
            }
            self.tag(&n.tag, &css, &more);
            self.inside(c, b, shift);
            self.o += &format!("</{}>", n.tag);
            self.ground.truncate(deep);
        }
        self.ground.truncate(deep);
        self.o += "</tr>";
    }

    fn image(&mut self, id: usize, a: Around) {
        let n = &self.doc.nodes[id];
        let l = self.look(id, Kind::Image, &a);
        if l.get("display") == Some("none") {
            return;
        }
        let number = |k: &str| n.attr(k).map(str::trim).filter(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit())).and_then(|v| v.parse::<u32>().ok()).filter(|v| *v > 0);
        let (w, h) = (number("width"), number("height"));
        let tag = format!("<img src=\"{}\">", n.attr("src").unwrap_or(""));
        if w.is_none() && h.is_none() {
            if n.attr("width").is_some_and(|w| !w.trim().is_empty() && w != "auto") {
                self.note("image-percent", n.line, &format!("width=\"{}\"", n.attr("width").unwrap()));
            } else if ["width", "max-width", "height"].iter().any(|k| l.get(k).is_some_and(|v| v != "auto")) {
                self.note("image-size", n.line, &tag);
            }
        } else if h.is_none() {
            self.note("image-height", n.line, &tag);
        }
        if let (Some(w), Some(r)) = (w, a.room)
            && w as f32 > r + 1.0
        {
            self.note("image-wide", n.line, &format!("{w}px in {r}px"));
        }
        if ["margin", "padding"].iter().any(|b| SIDES.iter().any(|s| l.px(&format!("{b}-{s}")) > 0.0)) {
            self.note("image-space", n.line, &tag);
        }
        let src = n.attr("src").unwrap_or("");
        self.remote += remote::is_remote(src) as usize;
        let src = remote::allowed(src, self.images).unwrap_or_else(|| remote::stand_in(w, h));
        let mut more = format!(" src=\"{}\" alt=\"{}\"", html(&src), html(n.attr("alt").unwrap_or("")));
        for (k, v) in [("width", w), ("height", h)] {
            if let Some(v) = v {
                more += &format!(" {k}=\"{v}\"");
            }
        }
        let css = match n.attr("align").map(|v| v.to_ascii_lowercase()).as_deref() {
            Some("left") => "float:left",
            Some("right") => "float:right",
            Some("middle" | "absmiddle") => "vertical-align:middle",
            Some("top") => "vertical-align:top",
            _ => "",
        };
        self.tag("img", css, &more);
    }

    /// VML: boxes, round boxes and pictures, as emails use them for buttons and backgrounds.
    fn drawing(&mut self, id: usize, what: &str, mut a: Around) {
        let doc = self.doc;
        let n = &doc.nodes[id];
        if !matches!(what, "rect" | "roundrect" | "oval" | "shape" | "image" | "background") {
            return self.kids(id, a);
        }
        let fill = n.kids.iter().map(|&k| &doc.nodes[k]).find(|k| k.tag == "v:fill" || k.tag == "v:imagedata");
        let get = |k: &str| fill.and_then(|f| f.attr(k)).or(n.attr(k));
        let style = css::decls(n.attr("style").unwrap_or(""), n.line);
        let of = |k: &str| {
            style
                .iter()
                .rev()
                .find(|d| d.prop == k)
                .map(|d| d.value.to_ascii_lowercase())
        };
        let dots = self.dots;
        let size = |k: &str| {
            of(k)
                .filter(|v| !v.is_empty())
                .and_then(|v| length(&v).map(|l| (l, v.trim().ends_with("px"))))
                .filter(|(l, _)| l.1 != "%" && l.0 > 0.0)
                .map(|(l, px)| {
                    l.0 * if l.1 == "em" {
                        16.0
                    } else if px {
                        dots
                    } else {
                        1.0
                    }
                })
        };
        let no = |v: Option<&str>| {
            matches!(
                v.map(|v| v.to_ascii_lowercase()).as_deref(),
                Some("f" | "false")
            )
        };
        let fits = n.kids.iter().any(|&k| {
            doc.nodes[k]
                .attr("style")
                .is_some_and(|s| s.contains("mso-fit-shape-to-text"))
        });
        let (w, h) = (size("width"), size("height"));
        let mut css = w.map_or(if of("mso-width-percent").is_some() { "width:100%;".into() } else { String::new() }, |w| format!("width:{w}px;"));
        if let Some(h) = h {
            css += &format!("{}height:{h}px;", if fits { "min-" } else { "" });
        }
        if !no(n.attr("fill")) && !no(n.attr("filled")) {
            let c = fill.and_then(|f| f.attr("color")).and_then(colour).or(n.attr("fillcolor").and_then(|c| colour(words(c).first().unwrap_or(&""))));
            css += &format!("background-color:{};", c.unwrap_or("#ffffff".into()));
        }
        let src = get("src").filter(|s| !s.contains(['"', '\'', ')', '\\']));
        self.remote += src.is_some_and(remote::is_remote) as usize;
        if let Some(src) = src.and_then(|s| remote::allowed(s, self.images)) {
            css += &format!("background-image:url('{src}');");
            if get("type") == Some("tile") {
                css += "background-size:auto;";
            }
        }
        if !no(n.attr("stroke")) && !no(n.attr("stroked")) && !matches!(what, "image" | "background") {
            css += &format!("border:1px solid {};", n.attr("strokecolor").and_then(colour).unwrap_or("#000".into()));
        }
        if what == "oval" {
            css += "border-radius:50%;";
        } else if what == "roundrect" {
            let r = n.attr("arcsize").map_or(0.2, |v| match v.strip_suffix('%') {
                Some(p) => p.parse().unwrap_or(20.0) / 100.0,
                None => v.strip_suffix('f').map_or(v.parse().unwrap_or(0.2), |f| f.parse().unwrap_or(13107.0) / 65536.0),
            });
            css += &format!("border-radius:{:.1}px;", w.unwrap_or(100.0).min(h.unwrap_or(100.0)) * f32::clamp(r, 0.0, 0.5));
        }
        css += match of("v-text-anchor").as_deref() {
            Some("middle") => "align-items:center;",
            Some("bottom") => "align-items:flex-end;",
            _ => "",
        };
        (a.room, a.held) = (w, w.or(a.held));
        let (tag, more) = match n.attr("href").filter(|h| h.starts_with("http")) {
            Some(h) => ("a", format!(" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"", html(h))),
            None => ("span", String::new()),
        };
        self.o += "<b class=\"v\"";
        self.o += &format!(" style=\"{}\"><i><{tag}{more} style=\"color:inherit;text-decoration:none\">", html(css.trim_end_matches(';')));
        self.kids(id, a);
        self.o += &format!("</{tag}></i></b>");
    }
}

/// A text size: a length above zero, or a word.
fn size_of(v: &str) -> Option<String> {
    match length(v) {
        // Word's smallest text has 1 point.
        Some((0.0, _)) => Some("1.33px".into()),
        Some((n, u)) if n >= 0.0 => Some(format!("{n}{u}")),
        _ => matches!(v, "xx-small" | "x-small" | "small" | "medium" | "large" | "x-large" | "xx-large" | "smaller" | "larger").then(|| v.into()),
    }
}

impl Shown {
    /// Findings that break the layout.
    pub fn breaks(&self) -> usize {
        self.found.iter().filter(|f| f.fact().0 == 2).count()
    }
    pub fn json(&self, name: &str) -> String {
        let l: Vec<_> = self
            .found
            .iter()
            .map(|f| {
                let (level, text, fix) = f.fact();
                let lines: Vec<_> = f.lines.iter().map(|l| l.to_string()).collect();
                format!(r#"{{"code":"{}","level":"{}","lines":[{}],"example":{},"text":{},"fix":{}}}"#, f.code, ["note", "differs", "breaks"][level as usize], lines.join(","), quote(&f.example), quote(text), quote(fix))
            })
            .collect();
        format!(r#"{{"file":{},"breaks":{},"web_images":{},"findings":[{}]}}"#, quote(name), self.breaks(), self.remote, l.join(","))
    }
    /// One line for each place, as GitHub Actions shows them next to the code.
    pub fn github(&self, name: &str) -> String {
        let safe = |t: &str| {
            t.replace('%', "%25")
                .replace('\r', "%0D")
                .replace('\n', "%0A")
        };
        let mut o = String::new();
        for f in &self.found {
            let (level, text, fix) = f.fact();
            for l in &f.lines {
                let fix = if fix.is_empty() {
                    String::new()
                } else {
                    format!("\nfix: {fix}")
                };
                o += &format!(
                    "::{} file={},line={l},title=outlooked {}::{}\n",
                    ["notice", "warning", "error"][level as usize],
                    safe(name).replace(':', "%3A").replace(',', "%2C"),
                    f.code,
                    safe(&format!("{text}{fix}"))
                );
            }
        }
        o
    }
    pub fn text(&self, name: &str) -> String {
        let count = |n: u8| self.found.iter().filter(|f| f.fact().0 == n).count();
        let mut o = match (count(2), count(1)) {
            (0, 0) => format!("{name}: looks the same in Outlook\n"),
            (0, d) => format!("{name}: holds together in Outlook, {d} small difference{}\n", if d == 1 { "" } else { "s" }),
            (b, d) => format!("{name}: BREAKS in Outlook: {b} thing{} break{}, {d} differ\n", if b == 1 { "" } else { "s" }, if b == 1 { "s" } else { "" }),
        };
        for f in &self.found {
            let (level, text, fix) = f.fact();
            let lines: Vec<_> = f.lines.iter().take(6).map(|l| l.to_string()).collect();
            o += &format!("  {:7} line {}{}: {text}\n          {}\n", ["note", "differs", "BREAKS"][level as usize], lines.join(", "), if f.lines.len() > 6 { "..." } else { "" }, f.example);
            if !fix.is_empty() {
                o += &format!("          fix: {fix}\n");
            }
        }
        o
    }
}

/// Every finding there is, for `spec`.
pub fn facts() -> String {
    let mut o = String::new();
    for (code, level, text, fix) in FACTS {
        o += &format!("  {code:17} {:8} {text}\n", ["note", "differs", "breaks"][*level as usize]);
        if !fix.is_empty() {
            o += &format!("  {:17} {:8} fix: {fix}\n", "", "");
        }
    }
    o
}
