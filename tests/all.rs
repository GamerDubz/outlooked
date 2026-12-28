//! What Word was measured to do, the findings, mail files, the MCP server and damaged input.

use outlooked::dom::{is_true, parse, plain};
use outlooked::fix::fix;
use outlooked::{mail, show, show_at};

fn body(s: &str) -> String {
    let h = show(s).html;
    h[h.find("<body").unwrap()..].to_string()
}
fn codes(s: &str) -> Vec<&'static str> {
    show(s).found.iter().map(|f| f.code).collect()
}
#[track_caller]
fn finds(s: &str, code: &str) {
    let c = codes(s);
    assert!(c.contains(&code), "{code} is not in {c:?}\n{s}");
}
#[track_caller]
fn clean(s: &str) {
    assert_eq!(codes(s), [""; 0], "{s}");
}
const T: &str = "<table cellpadding=0 cellspacing=0 border=0><tr>";

#[test]
fn conditional_comments_as_word_reads_them() {
    for t in ["mso", "gte mso 9", "mso 16", "mso | IE", "(gte mso 9)|(IE)", "(mso)&(gte mso 15)", "gt mso 14", "!(IE)", "true"] {
        assert!(is_true(t), "{t}");
    }
    for f in ["lte mso 15", "!mso", "IE", "mso 12", "lt mso 16", "!(mso)", "", "(((", "gte IE 9"] {
        assert!(!is_true(f), "{f}");
    }
    let b = body("<!--[if mso]>A<![endif]--><!--[if !mso]><!-->B<!--<![endif]--><![if !mso]>C<![endif]><!--[if !mso]>D<![endif]-->E<!-- F -->");
    assert!(b.contains(">AE<"), "{b}");
}

#[test]
fn html_is_read_as_browsers_do() {
    let tags = |s: &str| parse(s).nodes.iter().map(|n| format!("{}<{}", n.tag, n.up)).collect::<Vec<_>>().join(" ");
    assert_eq!(tags("<p>a<p>b"), "<0 p<0 <1 p<0 <3");
    assert_eq!(tags("<table><tr><td>a<td>b<tr><td>c</table>d"), "<0 table<0 tr<1 td<2 <3 td<2 <5 tr<1 td<7 <8 <0");
    assert_eq!(tags("<ul><li>a<li>b</ul>"), "<0 ul<0 li<1 <2 li<1 <4");
    assert_eq!(tags("<ul><li>a<ul><li>b</ul><li>c</ul>"), "<0 ul<0 li<1 <2 ul<2 li<4 <5 li<1 <7");
    // An end tag that closes nothing in this cell leaves the table alone.
    assert_eq!(tags("<div><table><tr><td></div>a</td></tr></table></div>"), "<0 div<0 table<1 tr<2 td<3 <4");
    assert_eq!(plain("a&amp;b&nbsp;&#65;&#x42;&zwnj;&foo;&"), "a&b\u{A0}AB\u{200C}&foo;&");
    let d = parse("<a href=x title='a \"b\"' disabled data-x = \"1>2\">t</a>");
    assert_eq!(d.nodes[1].attrs.iter().map(|a| a.1.as_str()).collect::<Vec<_>>(), ["x", "a \"b\"", "", "1>2"]);
}

#[test]
fn what_word_ignores_on_blocks() {
    for (css, code) in [
        ("max-width:600px", "max-width"), ("width:300px", "block-width"), ("padding:20px", "padding"), ("float:left", "float"), ("position:absolute", "position"), ("height:50px", "block-height"), ("border-radius:4px", "radius"),
        ("opacity:.5", "opacity"), ("box-shadow:0 0 4px #000", "effects"), ("margin-top:-10px", "margin-negative"), ("color:rgba(0,0,0,.5)", "colour-format"), ("background:linear-gradient(red,blue)", "gradient"),
        ("background:url(a.png) #fff", "background-image"), ("line-height:1.5", "line-height"), ("font-size:2rem", "unit"), ("margin:calc(1px + 2px)", "unit"),
    ] {
        finds(&format!("<div style=\"{css}\">a</div>"), code);
    }
    let b = body("<div style='padding:20px;width:100px;color:#123456;background:#ff0000 url(x)'>a</div>");
    assert!(!b.contains("padding") && !b.contains("width") && b.contains("color:#123456") && b.contains("background:#ff0000"), "{b}");
    // Next to a border the padding stays.
    assert!(body("<div style='border:1px solid #ff0000;padding:20px'>a</div>").contains("padding-top:20px"));
    clean("<div style='text-align:center;line-height:150%;margin:0 0 10px;font-weight:600;letter-spacing:1px;border:0;padding:0;border-radius:0'>a</div>");
}

#[test]
fn columns_need_company() {
    finds("<div style='display:flex'><div>a</div><div>b</div></div>", "flex");
    clean("<div style='display:flex'><div>a</div></div>");
    finds("<div><div style='display:inline-block'>a</div><div style='display:inline-block'>b</div></div>", "columns");
    // A table for Outlook holds the width.
    let held = |w| format!("<!--[if mso]><table width={w} cellpadding=0 cellspacing=0><tr><td><![endif]--><div style='max-width:600px'>a</div><!--[if mso]></td></tr></table><![endif]-->");
    clean(&held(600));
    finds(&held(900), "max-width");
}

#[test]
fn tables() {
    let b = body(&format!("{T}<td style='padding:10px'>a</td><td style='padding:30px 5px'>b</td></tr></table>"));
    assert_eq!(b.matches("padding:30px").count(), 2, "one row, one padding above: {b}");
    finds(&format!("{T}<td style='padding:10px'>a</td><td style='padding:30px 5px'>b</td></tr></table>"), "row-padding");
    assert!(body("<table style='max-width:300px;width:100%'><tr><td>a</table>").contains("width:300px"));
    assert!(body("<table style='padding:20px'><tr><td>a</table>").contains("padding:20px 20px 20px 20px"));
    assert!(body("<table><tr><td>a</table>").contains("border-spacing:2px"));
    assert!(body("<center><table><tr><td>a</table></center>").contains("margin-left:auto;margin-right:auto"));
    finds("<table style='margin:0 auto' width=300><tr><td>a</table>", "auto-margin");
    assert!(!body("<table style='margin:0 auto' width=300><tr><td>a</table>").contains("margin-left:auto"));
    clean("<table align=center width=600 cellpadding=0 cellspacing=0><tr><td width=300 style='padding:10px;font-family:Arial' bgcolor=eeeeee valign=top>a</td></tr></table>");
}

#[test]
fn fonts_stop_at_tables() {
    let s = |td: &str| format!("<body style='font-family:Arial;color:#333333;font-size:14px'>x<table><tr><td style='{td}'>a</td></tr></table></body>");
    assert_eq!(codes(&s("")), ["times", "lost-colour", "lost-size"]);
    clean(&s("font-family:Arial;color:#333333;font-size:14px"));
    finds("<style>@font-face{font-family:Foo;src:url(x)}</style><p style='font-family:Foo,Arial'>a</p>", "web-font");
    assert!(body("<p style='font-family:-apple-system,\"Segoe UI\",sans-serif'>a</p>").contains("font-family:&quot;Segoe UI&quot;,Arial"));
}

#[test]
fn images() {
    let i = |a: &str| format!("<img src=a.png {a}>");
    clean(&i("width=100 height=50"));
    finds(&i("style='width:100px'"), "image-size");
    finds(&i("width=100%"), "image-percent");
    finds(&i("width=100"), "image-height");
    finds(&i("width=100 height=50 style='margin:10px'"), "image-space");
    finds(&format!("{T}<td width=300>{}</td></tr></table>", i("width=600 height=300")), "image-wide");
    assert!(!body(&i("style='width:100px'")).contains("100px"));
}

#[test]
fn links_text_and_hiding() {
    finds("<a href='https://a.b' style='padding:10px 20px;background:#f00'>a</a>", "link-padding");
    finds("<div style='max-height:0;overflow:hidden'>hidden</div>", "still-shown");
    clean("<div style='display:none;max-height:0'>hidden</div>");
    assert!(!body("<div style='display:none'>hidden</div><p style='mso-hide:all'>hidden</p>").contains("hidden"));
    finds("<svg><path/></svg>", "svg");
    finds("<button>a</button>", "form");
}

#[test]
fn rules() {
    let red = |css: &str, h: &str| body(&format!("<style>{css}</style>{h}")).contains("color:#ff0000");
    let c = "{color:#ff0000}";
    for s in [".a", "p.a", "#i", "div .a", "div p", "p, h1", ".A", "div p.a"] {
        assert!(red(&format!("{s}{c}"), "<div><p class=a id=i>x</p></div>"), "{s}");
    }
    for s in ["div > p", "[class]", "p:first-child", ".a.b", "h1 + p", "*", ".b", "h1 .a"] {
        assert!(!red(&format!("{s}{c}"), "<div><p class='a b' id=i>x</p></div>"), "{s}");
    }
    finds("<style>.a{color:red}.b{color:blue}</style><p class='a b'>x</p>", "second-class");
    assert!(red("@media screen{.a{color:#000}} @import url(x); /* } */ .a{color:#ff0000}", "<p class=a>x</p>"));
    assert!(!red("@media screen{.a{color:#ff0000}}", "<p class=a>x</p>"));
    // The stronger rule, the later one, the style attribute, !important.
    assert!(red(".a{color:#ff0000} p{color:#000000}", "<p class=a>x</p>"));
    assert!(red("p{color:#000000} p{color:#ff0000}", "<p>x</p>"));
    assert!(red("p{color:#000000}", "<p style='color:#ff0000'>x</p>"));
    assert!(red("p{color:#ff0000 !important}", "<p style='color:#000000'>x</p>"));
}

#[test]
fn paragraph_inherits_table_cell_line_height_shift() {
    let result = body("<table><tr><td style='line-height:40px'><p style='margin:0'>One</p><p style='margin:0'>Two</p><p style='line-height:normal'>Three</p></td></tr></table>");
    let marker = "top:max(0px,(40px - 1.15em)/2)";
    assert_eq!(result.matches(marker).count(), 2, "{result}");
    assert!(result.contains("line-height:normal\">Three</p>"), "{result}");
}

#[test]
fn lines_point_at_the_cause() {
    let s = show("<html>\n<style>\n.a { color: red }\n/* two\nlines */\n.b {\n  display: flex;\n}\n</style>\n<body>\n<div class=\"b\"><i>1</i><i>2</i></div>\n<p style=\"color:red;\nopacity:.5\">a</p>");
    let line = |c: &str| s.found.iter().find(|f| f.code == c).unwrap().lines.clone();
    assert_eq!(line("flex"), [7]);
    assert_eq!(line("opacity"), [13]);
}

#[test]
fn nothing_runs() {
    let b = body("<script>alert(1)</script><p onclick='x()'>a</p><a href='javascript:x()'>b</a><img src=x onerror='x()'><iframe src=x></iframe><style></style><p style='color:red\"><script>x()</script>'>c</p><font face='\"><script>'>d</font><v:rect fillcolor='x\"><script>'>e</v:rect>");
    for bad in ["<script", "onclick", "onerror", "javascript", "<iframe"] {
        assert!(!b.contains(bad), "{bad} in {b}");
    }
}

#[test]
fn saved_messages() {
    let m = "From: a@b.c\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed;\r\n boundary=\"x\"\r\n\r\n--x\r\nContent-Type: multipart/alternative; boundary=yy\r\n\r\n--yy\r\nContent-Type: text/plain\r\n\r\nno\r\n--yy\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<p style=3D\"color:red\">caf=C3=A9 so=\r\nft</p>\r\n--yy--\r\n--x--\r\n";
    assert_eq!(mail::html(m.as_bytes()).unwrap().trim(), "<p style=\"color:red\">café soft</p>");
    assert_eq!(mail::html(b"Content-Type: text/html\nContent-Transfer-Encoding: base64\n\nPGI+\nYTwvYj4=\n").unwrap(), "<b>a</b>");
    assert_eq!(mail::html(b"<p>caf\xE9 \x93x\x94</p>").unwrap(), "<p>café “x”</p>");
    assert!(mail::html(b"From: a\n\nhello").is_err());
    assert!(mail::html(&[0xD0, 0xCF, 0x11, 0xE0, 1]).is_err());
    assert_eq!(mail::html(b"\xEF\xBB\xBF<p>x").unwrap(), "<p>x");
    assert_eq!(mail::html(b"\xFF\xFE<\0p\0>\0").unwrap(), "<p>");
    assert_eq!(mail::html(b"just text").unwrap(), "just text");
}

#[test]
fn whole_emails() {
    let read = |n: &str| std::fs::read_to_string(format!("tests/mail/{n}.html")).unwrap();
    assert_eq!(show(&read("plain")).breaks(), 0);
    assert_eq!(show(&read("receipt")).breaks(), 0, "{}", show(&read("receipt")).text("receipt"));
    assert_eq!(show(&read("hybrid")).breaks(), 0, "{}", show(&read("hybrid")).text("hybrid"));
    assert!(show(&read("divs")).breaks() >= 3);
    for n in ["plain", "receipt", "hybrid", "divs", "nested"] {
        let s = show(&read(n));
        assert!(outlooked::json::Json::parse(&s.json(n)).is_some());
        // Shown once more it looks the same: what Word ignores is gone.
        assert!(s.html.matches("<table").count() == s.html.matches("</table>").count());
    }
}

fn run(args: &[&str], input: &str) -> (i32, String, String) {
    use std::io::Write;
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_outlooked")).args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let _ = c.stdin.take().unwrap().write_all(input.as_bytes());
    let o = c.wait_with_output().unwrap();
    (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}

#[test]
fn command_line() {
    assert_eq!(run(&["-"], "<p>a</p>").0, 0);
    assert_eq!(run(&["-"], "<div style='max-width:600px'>a</div>").0, 1);
    assert_eq!(run(&["-"], "<div style='opacity:.5'>a</div>").0, 0);
    assert_eq!(run(&["-", "--strict"], "<div style='opacity:.5'>a</div>").0, 1);
    assert_eq!(run(&["nothing.html"], "").0, 2);
    assert_eq!(run(&["--what"], "").0, 2);
    assert_eq!(run(&["-", "-o"], "").0, 2);
    let (code, out, err) = run(&["nothing.html", "tests/mail/plain.html", "--json"], "");
    assert!(code == 2 && out.contains("\"breaks\":0") && err.contains("nothing.html"));
    let to = std::env::temp_dir().join(format!("outlooked-test-{}.html", std::process::id()));
    assert_eq!(run(&["-", "-o", to.to_str().unwrap()], "<p>a</p>").0, 0);
    assert!(std::fs::read_to_string(&to).unwrap().contains("<p>a</p>"));
    std::fs::remove_file(to).unwrap();
    assert!(run(&["spec"], "").1.contains("max-width") && run(&["--version"], "").1.starts_with("outlooked "));
}

#[test]
fn agents() {
    use outlooked::json::Json;
    let ask = |args: &[&str], l: &[&str]| run(args, &(l.join("\n") + "\n")).1.lines().map(|l| Json::parse(l).unwrap()).collect::<Vec<_>>();
    let call = |name: &str, a: &str| format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}","arguments":{a}}}}}"#);
    let r = ask(
        &["mcp", "--local"],
        &[
            r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
            &call("check", r#"{"html":"<div style='display:flex'><b>a</b><b>b</b></div>"}"#),
            &call("check", r#"{"path":"tests/mail/plain.html"}"#),
            &call("check", r#"{"path":"../anymanual/README.md"}"#),
            &call("check", "{}"),
            &call("show", r#"{"html":"a","width":5}"#),
            &call("spec", "{}"),
        ],
    );
    assert_eq!(r.len(), 8);
    let names: Vec<_> = (0..4)
        .map(|i| {
            r[1].get("result").get("tools").list()[i]
                .get("name")
                .str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(names, ["check", "show", "fix", "spec"]);
    let text = |i: usize| {
        r[i].get("result").get("content").list()[0]
            .get("text")
            .str()
            .unwrap()
            .to_string()
    };
    let bad = |i: usize| r[i].get("result").get("isError").to_string() == "true";
    assert!(text(2).contains("\"code\":\"flex\"") && !bad(2));
    assert!(text(3).contains("\"breaks\":0") && !bad(3));
    assert!(bad(4) && bad(5) && bad(6) && !bad(7));
}

/// Damaged emails: no crash, no endless loop, tables stay whole.
#[test]
fn damaged() {
    let seeds: Vec<String> = std::fs::read_dir("tests/mail").unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap()).collect();
    let n: u64 = std::env::var("FUZZ").ok().and_then(|n| n.parse().ok()).unwrap_or(3000);
    let mut r = 0x9E3779B97F4A7C15u64;
    let mut next = |m: usize| {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r >> 11) as usize % m.max(1)
    };
    let bits = ["<", ">", "</", "<table>", "</td>", "<!--[if mso]>", "<![endif]-->", "<!--", "\"", "'", "{", "}", ";", ":", "(", "&#x", "é", "\0", "<style>", "style=\"", "<v:rect ", "=", "/", "@media", "/*", "99999999999999999999px", "-1e39%", "<tr>", "</table>", "!important"];
    for _ in 0..n {
        let mut s = seeds[next(seeds.len())].clone().into_bytes();
        for _ in 0..=next(8) {
            let at = next(s.len());
            match next(4) {
                0 => { s.splice(at..at, bits[next(bits.len())].bytes()); }
                1 => { let e = (at + next(200)).min(s.len()); s.drain(at..e); }
                2 => { if let Some(c) = s.get_mut(at) { *c = next(256) as u8 } }
                _ => { let e = (at + next(300)).min(s.len()); let c = s[at..e].to_vec(); let to = next(s.len()); s.splice(to..to, c); }
            }
        }
        if let Ok(h) = mail::html(&s) {
            fix(&h);
            let o = show(&h);
            assert_eq!(o.html.matches("<table").count(), o.html.matches("</table>").count());
            assert!(!o.html.contains("<script"));
        }
    }
    // Very deep, very wide.
    show(&"<div>".repeat(100_000));
    show(&"<table><tr><td>".repeat(20_000));
    show(&"<p class=a>x".repeat(50_000));
    show(&format!("<style>{}</style>{}", ".a{".repeat(50_000), "<b>".repeat(50_000)));
}

#[test]
fn rules_from_the_last_comparison_with_word() {
    let b = body("<p style='color:#ff0000'><a href='http://a' style='color:inherit'>L</a></p>");
    assert!(b.contains("color:#0000ff"), "{b}");
    finds("<p><a href='http://a' style='color:inherit'>L</a></p>", "link-inherit");
    // Without an address it is no link, and a span is none either.
    clean("<p><a style='color:inherit'>L</a><span style='color:inherit'>L</span></p>");
    let green = |sel: &str| body(&format!("<style>{sel}{{color:#00aa00}}</style><p><a class='k' href='http://a'>L</a></p>")).contains("#00aa00");
    assert!(green("a:link") && green("a.k:link") && green("p a:link"));
    assert!(!green(".k:link") && !green("a.k:visited"));
}

const WEB: &str = "<img src='https://example.com/a.png' width='300' height='100'><img src='//example.com/b.png'><img src='data:image/gif;base64,R0lGODlhAQABAAAAACw='><img src='local.png'>";

#[test]
fn pictures_on_the_web_wait_for_a_yes() {
    use outlooked::{remote, show_with};
    let s = show(WEB);
    assert_eq!(s.remote, 2);
    assert!(!s.html.contains("example.com") && s.html.contains("img-src data: blob:;") && s.html.contains("local.png"));
    assert!(s.html.contains("width='300' height='100'"));
    let s = show_with(WEB, true);
    assert!(s.remote == 2 && s.html.contains("https://example.com/a.png") && s.html.contains("https://example.com/b.png") && s.html.contains("img-src http: https:"));

    for away in ["http://a", " HTTPS://a", "//a/b", "\\\\server\\share\\a.png", "/\\a", "ht\ntps://a", "file://server/a.png", "ftp://a/b"] {
        assert!(remote::is_remote(away), "{away}");
    }
    for here in ["a.png", "/a.png", "data:image/png;base64,", "cid:1", "file:///C:/a.png", ""] {
        assert!(!remote::is_remote(here), "{here}");
    }
    // Paths to other computers in the network stay away even with a yes, as Windows would send them a name.
    assert_eq!(remote::allowed("\\\\server\\a.png", true), None);

    let page = "<!DOCTYPE html><html><head><base href='https://example.com/'><link rel=stylesheet href='https://example.com/a.css'></head><body background='https://example.com/bg.png'><IMG alt=\"a>b\" SRC=https://example.com/a.png srcset='https://example.com/2.png 2x'>text</body></html>";
    let g = remote::guard(page, false);
    assert!(g.starts_with("<!DOCTYPE html><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none';img-src data: blob:;"), "{g}");
    assert!(!g.contains("a.css") && !g.contains("<base") && !g.contains("a.png") && !g.contains("2.png") && g.contains("alt=\"a>b\"") && g.contains(">text<"), "{g}");
    assert!(remote::guard(page, true).ends_with(&page[15..]));
    // Broken tags end the page and nothing else.
    for s in ["<img", "<", "<img src='https://a", "ä<img alt=\"", "<!doctype"] {
        remote::guard(s, false);
    }
}

/// Pictures need Edge or Chrome, so this one is left out where there is none.
#[test]
fn views_side_by_side() {
    let dir = std::env::temp_dir().join(format!("outlooked-beside-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = |n: &str| dir.join(n).display().to_string();
    let mail = |colour: &str| format!("<table width=300><tr><td height=60 bgcolor='#112233'></td></tr><tr><td height=100 bgcolor='{colour}'></td></tr></table>");
    std::fs::write(p("a.html"), mail("#eeeeee")).unwrap();
    std::fs::write(p("b.html"), mail("#cc2200")).unwrap();
    let (code, _, err) = run(&[&p("a.html"), "--width", "400", "-o", &p("a.png")], "");
    if err.contains("needs Edge or Chrome") {
        return;
    }
    assert_eq!(code, 0, "{err}");
    assert_eq!(run(&[&p("b.html"), "--width", "400", "-o", &p("b.png")], "").0, 0);
    let (_, same, _) = run(&[&p("a.html"), "--width", "400", "--outlook", &p("a.png"), "-o", &p("same.png")], "");
    assert!(same.contains("100% looks like") && !same.contains("differs from"), "{same}");
    let (_, other, _) = run(&[&p("a.html"), "--width", "400", "--outlook", &p("b.png"), "-o", &p("other.png")], "");
    assert!(other.contains("differs from") && !other.contains("100% looks"), "{other}");
    let (code, _, err) = run(&[&p("a.html"), "--outlook", &p("a.html"), "-o", &p("x.png")], "");
    assert!(code == 2 && err.contains("not a PNG or JPEG"), "{err}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn whole_numbers_and_values_for_outlook_alone() {
    // tools/cases11.py and cases13.py: 2 is read, 1.5 is not and resets what was there.
    clean("<p style='line-height:2'>a</p>");
    assert!(body("<p style='line-height:2'>a</p>").contains("line-height:2.300"));
    finds(
        "<p style='line-height:150%;line-height:1.5'>a</p>",
        "line-height",
    );
    for s in [
        "line-height:1.5;mso-line-height-alt:150%",
        "mso-line-height-alt:150%;line-height:1.5",
    ] {
        clean(&format!("<p style='{s}'>a</p>"));
        assert!(
            body(&format!("<p style='{s}'>a</p>")).contains("line-height:1.725"),
            "{s}"
        );
    }
    // cases9.py: the value before one that Word does not read stays.
    for (s, want) in [
        ("color:#112233;color:hsl(1 2% 3%)", "color:#112233"),
        ("font-size:24px;font-size:1.5rem", "font-size:24px"),
        ("margin:8px;margin:.5rem", "margin-top:8px"),
    ] {
        clean(&format!("<p style='{s}'>a</p>"));
        assert!(body(&format!("<p style='{s}'>a</p>")).contains(want), "{s}");
    }
    finds(
        "<p style='color:hsl(1 2% 3%);color:var(--x)'>a</p>",
        "colour-format",
    );
    // cases14.py: MJML's and React Email's buttons.
    let b = body(
        "<table cellpadding=0 cellspacing=0><tr><td style='padding:40px;mso-padding-alt:10px 25px'>a</td></tr></table>",
    );
    assert!(b.contains("padding:10px 25px 10px 25px"), "{b}");
    clean(
        "<table cellpadding=0 cellspacing=0><tr><td style='mso-padding-alt:10px 25px'><a href='https://a.b' style='padding:10px 25px'>a</a></td></tr></table>",
    );
    clean(
        "<a href='https://a.b' style='padding:12px 20px'><!--[if mso]><i style='mso-font-width:500%;mso-text-raise:18'>&#8202;&#8202;</i><![endif]-->a</a>",
    );
}

#[test]
fn a_scaled_display_shrinks_attributes_only() {
    let s = "<table cellpadding=10 cellspacing=0><tr><td height=100>a</td><td style='height:100px;padding:10px'>b</td></tr></table>";
    let at = |n| show_at(s, false, n).html;
    assert!(
        at(100).matches("height:100px").count() == 2
            && at(100).matches("padding:10px").count() == 2
    );
    assert!(
        at(125).contains("height:80px") && at(125).contains("height:100px"),
        "{}",
        at(125)
    );
    finds(s, "scaled");
}

#[test]
fn corrections() {
    let left = |s: &str| fix(s).left.found.iter().map(|f| f.code).collect::<Vec<_>>();
    for (s, has) in [
        (
            "<p style=\"line-height:1.6\">a</p>",
            "line-height:1.6;mso-line-height-alt:160%",
        ),
        (
            "<p style=\"color:rgb(10 20 30 / 100%)\">a</p>",
            "color:#0a141e;color:rgb(10 20 30 / 100%)",
        ),
        (
            "<p style=\"color:hsl(120, 100%, 25%)\">a</p>",
            "color:#008000;color:hsl(",
        ),
        (
            "<p style=\"margin:0 0 1.5rem\">a</p>",
            "margin:0 0 24px;margin:0 0 1.5rem",
        ),
        (
            "<style>p{font:bold 1rem/1.4 Arial}</style><p>a</p>",
            "font:bold 16px/1.4 Arial;font:bold 1rem",
        ),
        (
            "<style>@font-face{font-family:F;src:url(x)}</style><p style='font-family:F,Arial'>a</p>",
            "@media screen{@font-face{font-family:F;src:url(x)}}",
        ),
        (
            "<table width=300 style='margin:0 auto'><tr><td>a</table>",
            "<table align=\"center\" width=300",
        ),
        (
            "<img src=a.png style='width:120px;height:40px'>",
            "<img width=\"120\" height=\"40\" src=a.png",
        ),
        ("<img src=a.png width='120px'>", "width='120'>"),
        (
            "<div style='max-height:0'>a</div>",
            "max-height:0;mso-hide:all",
        ),
        (
            "<p style='color:#123456'><a href='https://a.b' style='color:inherit'>a</a></p>",
            "color:#123456;color:inherit",
        ),
        (
            "<div style='background:linear-gradient(90deg, #123456 10%, #fff)'>a</div>",
            "background-color:#123456;background:linear",
        ),
        (
            "<div style='max-width:600px;margin:0 auto;padding:20px'>a</div>",
            "width=\"640\" align=\"center\"><tr><td style=\"padding:20px\"><![endif]--><div",
        ),
        (
            "<div style='text-align:center'><a href='https://a.b' style='padding:10px 20px;background:#123456'>a</a></div>",
            "align=\"center\"><tr><td align=\"center\" style=\"text-align:center;padding:10px 20px;background-color:#123456\"><![endif]--><a",
        ),
        (
            "<div style='font-family:Arial'><table><tr><td>a</table></div>",
            "<!--[if mso]><style>\n#mso1{font-family:Arial}\n</style><![endif]-->",
        ),
    ] {
        let f = fix(s);
        assert!(f.html.contains(has), "{s}\n{}", f.html);
        assert_eq!(f.left.breaks(), 0, "{s}\n{}", f.html);
        assert_eq!(fix(&f.html).html, f.html, "once is enough: {s}");
    }
    let row = fix("<div style='display:flex;gap:16px'><div style='flex:1'>a</div><div style='flex:2'>b</div></div>").html;
    assert!(
        row.contains("width=\"33%\"")
            && row.contains("padding:0 0 0 16px")
            && row.contains("width=\"66%\""),
        "{row}"
    );
    // What needs a choice stays as it is: half transparent colours, columns that may wrap, two links side by side.
    for s in [
        "<p style='color:rgba(0,0,0,.5)'>a</p>",
        "<div style='width:300px'><p>x</p></div>",
        "<p style='width:calc(100% - 2px)'>a</p>",
    ] {
        let f = fix(s);
        assert!(
            f.html
                .contains(&s[s.find("style").unwrap()..s.rfind('>').unwrap() - 3]),
            "{}",
            f.html
        );
    }
    let wrap = "<table width=400 cellpadding=0 cellspacing=0><tr><td><div style='display:inline-block;width:300px'>a</div><div style='display:inline-block;width:300px'>b</div></td></tr></table>";
    assert!(!fix(wrap).html.contains("<td width"), "{}", fix(wrap).html);
    // Nothing goes into a comment that is for Outlook already, and nothing changes in a clean email.
    assert!(
        !fix("<!--[if mso]><div style='padding:20px'>a</div><![endif]-->").html[14..]
            .contains("<!--[if")
    );
    assert_eq!(left("<p style='line-height:1.6'>a</p>"), [""; 0]);
    let fine = include_str!("mail/plain.html");
    assert_eq!(fix(fine).left.breaks(), 0);
}
