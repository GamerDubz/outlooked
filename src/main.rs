//! The command line, the MCP server and the web server.

use outlooked::http::Reply;
use outlooked::json::{Json, quote};
use outlooked::mcp::Content;
use outlooked::{Shown, fix, http, mail, mcp, remote, shot, show, show_at, word};
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "outlooked: shows what classic Outlook does to an HTML email

  outlooked FILE...              list what breaks or changes in Outlook, with lines and fixes
      -o OUT.html                also write the email as Outlook shows it, for any browser
      -o OUT.png                 the same as a picture (uses the Edge or Chrome on this computer)
      --fix OUT.html             write a corrected email, which looks the same as before in browsers; then lists what is left
      --scale N                  show it as on a display set to N percent (100): some sizes do not grow with the rest
      --width N                  width of the picture (800)
      --beside                   the picture has the email in a browser next to it
      --outlook SHOT.png         and next to that your screenshot of the message in Outlook, with the places that differ marked
      --images                   load pictures from the web; without it grey boxes stand in, so that no sender hears of it
      --json                     the list as JSON, one line for each file
      --github                   the list as annotations for GitHub Actions
      --strict                   small differences count as a failure too
  outlooked mcp [--local]        MCP server for AI agents; --local keeps it to files in this folder
  outlooked serve [HOST:PORT]    the web page on this computer (127.0.0.1:8092)
  outlooked spec                 the rules, and every finding there is

FILE is .html or .eml, or - for standard input. Exit code: 0 fine, 1 something breaks, 2 could not be read.
";

const SPEC: &str = "What it stands for
  Classic Outlook for Windows (2016 to 2024 and Microsoft 365), which draws mail with Word. The new Outlook, Outlook on the web
  and Outlook for Mac draw like a browser and are not meant here.
  The rules were measured with Word 16 on Windows using 496 test pages and emails.

What Word keeps
  Text     font-family font-size font-weight (600 and up is bold) font-style color text-decoration text-transform letter-spacing
  Blocks   text-align line-height (with a unit) background-color border margin; padding only next to a border
  Tables   width max-width height, cell padding, bgcolor, border, align, valign, cellspacing, cellpadding, colspan, rowspan
  Images   the width, height and align attributes, as plain numbers
  Only it  mso-line-height-alt, mso-margin-top-alt, mso-margin-bottom-alt, and mso-padding-alt on cells; browsers skip them
  Values   the last one that it reads: color:#112233;color:hsl(210 50% 13%) is dark blue in both
  Colours  #rgb #rrggbb rgb() and names
  Rules    tag .class tag.class #id and those with spaces between; of several classes only the first; no @media
  Comments <!--[if mso]> is read as Outlook 16 does; VML boxes are drawn roughly

What this cannot tell
  Exact line breaks, dark mode, signatures, and what a mail service changes on the way.

Findings
";

const TOOLS: &str = r#"[{"name":"check","description":"List what classic Outlook for Windows (Word engine) breaks or changes in an HTML email, with line numbers and fixes. Give path (.html or .eml) or html.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"html":{"type":"string"}}},"annotations":{"readOnlyHint":true}},{"name":"show","description":"See an HTML email as classic Outlook for Windows shows it: returns a picture (needs Edge or Chrome on this computer). With out, writes that .html or .png instead.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"html":{"type":"string"},"width":{"type":"integer","description":"window width, 800"},"out":{"type":"string","description":"file to write: .html or .png"},"beside":{"type":"boolean","description":"put the email as a browser shows it next to it"},"scale":{"type":"integer","description":"display scaling in percent, 100"},"outlook":{"type":"string","description":"a PNG or JPEG screenshot of the message in the real Outlook, cut to the message: goes next to both, and the places that differ are marked and listed"},"images":{"type":"boolean","description":"load pictures from the web, which can tell the sender; grey boxes stand in without it"}}}},{"name":"fix","description":"Correct an HTML email for classic Outlook without changing how browsers show it. Writes it to out, or returns it. Also returns what was corrected and which findings are left for you.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"html":{"type":"string"},"out":{"type":"string","description":"file to write: .html"}}}},{"name":"spec","description":"The rules of Outlook's engine, and every finding with its fix","inputSchema":{"type":"object","properties":{}},"annotations":{"readOnlyHint":true}}]"#;

const PAGE: &str = include_str!("../web/index.html");
const WASM: &[u8] = include_bytes!("../web/outlooked.wasm");

fn read(path: &str) -> Result<String, String> {
    let mut b = vec![];
    if path == "-" {
        std::io::stdin().read_to_end(&mut b).map(|_| ())
    } else {
        std::fs::read(path).map(|d| b = d)
    }
    .map_err(|e| format!("{path}: {e}"))?;
    mail::html(&b).map_err(|e| format!("{path}: {e}"))
}
fn folder(path: &str) -> &Path {
    Path::new(path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(".".as_ref())
}

/// How to show an email.
struct View<'a> {
    width: u32,
    images: bool,
    beside: bool,
    outlook: Option<&'a str>,
}
impl View<'_> {
    /// The picture, and what was found next to a screenshot.
    fn png(&self, email: &str, s: &Shown, from: &str) -> Result<(Vec<u8>, String), String> {
        let shown = || shot::png(&s.html, folder(from), self.width, self.images);
        if !self.beside && self.outlook.is_none() {
            return Ok((shown()?, String::new()));
        }
        let real = self
            .outlook
            .map(|p| std::fs::read(p).map_err(|e| format!("{p}: {e}")))
            .transpose()?;
        let original = remote::guard(email, self.images);
        // Two browsers at once take no longer than one.
        let (a, b) = std::thread::scope(|t| {
            let a = t.spawn(|| shot::png(&original, folder(from), self.width, self.images));
            (
                shown(),
                a.join()
                    .unwrap_or_else(|_| Err("the browser failed".into())),
            )
        });
        let (png, report) = shot::beside(&b?, &a?, real.as_deref(), self.width)?;
        Ok((png, report.replace('\'', "\"")))
    }
    fn write(&self, email: &str, s: &Shown, from: &str, out: &str) -> Result<String, String> {
        let (data, report) = match out
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "html" | "htm" if self.beside || self.outlook.is_some() => {
                return Err(format!("{out}: views side by side go into a .png"));
            }
            "html" | "htm" => (s.html.clone().into_bytes(), String::new()),
            "png" => self.png(email, s, from)?,
            _ => return Err(format!("{out}: name it .html or .png")),
        };
        std::fs::write(out, data).map_err(|e| format!("{out}: {e}"))?;
        Ok(report)
    }
}
/// What a comparison with a screenshot found, in words.
fn agreement(report: &str) -> String {
    let Some(j) = Json::parse(report) else {
        return String::new();
    };
    let n = |j: &Json, k: &str| j.get(k).num().unwrap_or(0.0);
    let mut o = format!("  {}% looks like the screenshot\n", n(&j, "agree_percent"));
    for p in j.get("differ").list() {
        o += &format!(
            "  differs from {} to {} px down, over {}% of the width\n",
            n(p, "top"),
            n(p, "bottom"),
            n(p, "width_percent")
        );
    }
    o
}

fn page(out: &str) -> Result<(), String> {
    if [".html", ".htm"]
        .iter()
        .any(|e| out.to_ascii_lowercase().ends_with(e))
    {
        Ok(())
    } else {
        Err(format!("{out}: name it .html"))
    }
}

fn pictures(n: usize) -> String {
    format!("{n} picture{}", if n == 1 { "" } else { "s" })
}

/// Is the folder of `path` this one or inside it?
fn local(path: &str) -> bool {
    let full = |p: &Path| std::fs::canonicalize(p).ok();
    let place = full(path.as_ref()).or_else(|| full(folder(path)));
    matches!((place, full(".".as_ref())), (Some(p), Some(d)) if p.starts_with(&d))
}

fn agent(only_local: bool) {
    mcp::serve(
        "outlooked",
        "Tells what classic Outlook for Windows does to an HTML email. Call check for the list of problems with fixes, fix to correct what needs no choice, show for a picture.",
        TOOLS,
        |name, a| {
            if name == "spec" {
                return Ok(vec![Content::Text(format!("{SPEC}{}", word::facts()))]);
            }
            if !matches!(name, "check" | "show" | "fix") {
                return Err(format!("no tool {name}"));
            }
            let (path, out, outlook) = (
                a.get("path").str(),
                a.get("out").str(),
                a.get("outlook").str(),
            );
            if let Some(p) = [path, out, outlook]
                .into_iter()
                .flatten()
                .find(|p| only_local && !local(p))
            {
                return Err(format!("{p} is not in this folder"));
            }
            let yes = |k: &str| a.get(k) == &Json::Bool(true);
            let email = match (path, a.get("html").str()) {
                (Some("-"), _) => return Err("standard input is in use".into()),
                (Some(p), _) => read(p)?,
                (None, Some(h)) => h.into(),
                _ => return Err("give path or html".into()),
            };
            if name == "fix" {
                let f = fix::fix(&email);
                let mut l = vec![Content::Text(f.json(path.unwrap_or("")))];
                match out {
                    Some(o) => {
                        page(o)?;
                        std::fs::write(o, &f.html).map_err(|e| format!("{o}: {e}"))?;
                        l.push(Content::Text(format!("wrote {o}")));
                    }
                    None => l.push(Content::Text(f.html)),
                }
                return Ok(l);
            }
            let scale = match a.get("scale") {
                Json::Null => 100,
                s => s
                    .num()
                    .filter(|s| (100.0..=500.0).contains(s))
                    .ok_or("scale goes from 100 to 500")? as u32,
            };
            let s = show_at(&email, yes("images"), scale);
            if name == "check" {
                return Ok(vec![Content::Text(s.json(path.unwrap_or("")))]);
            }
            let from = path.unwrap_or("./x");
            let width = match a.get("width") {
                Json::Null => 800,
                w => w
                    .num()
                    .filter(|w| (200.0..=4000.0).contains(w))
                    .ok_or("width goes from 200 to 4000")? as u32,
            };
            let view = View {
                width,
                images: yes("images"),
                beside: yes("beside"),
                outlook,
            };
            let (first, report) = match out {
                Some(o) => {
                    let report = view.write(&email, &s, from, o)?;
                    (Content::Text(format!("wrote {o}")), report)
                }
                None => {
                    let (png, report) = view.png(&email, &s, from)?;
                    (Content::Png(png), report)
                }
            };
            let mut l = vec![first];
            if !report.is_empty() {
                l.push(Content::Text(report));
            }
            if s.remote > 0 && !view.images {
                l.push(Content::Text(format!(
                    "{} from the web not loaded; images:true loads them",
                    pictures(s.remote)
                )));
            }
            Ok(l)
        },
    );
}

fn answer(method: &str, path: &str, body: &[u8]) -> Reply {
    const HTML: &str = "text/html; charset=utf-8";
    match (method, path) {
        ("GET", "/") => Reply(200, HTML, PAGE.into()),
        ("GET", "/outlooked.wasm") => Reply(200, "application/wasm", WASM.into()),
        ("GET", "/health") => Reply::health(),
        ("GET", "/spec") => Reply(
            200,
            "text/plain; charset=utf-8",
            format!("{SPEC}{}", word::facts()).into(),
        ),
        ("POST", "/check" | "/show") => match mail::html(body) {
            Ok(h) if path == "/show" => Reply(200, HTML, show(&h).html.into()),
            Ok(h) => Reply(200, "application/json", show(&h).json("").into()),
            Err(e) => Reply(
                400,
                "application/json",
                format!("{{\"error\":{}}}", quote(&e)).into(),
            ),
        },
        _ => Reply(404, "text/plain", b"not here".to_vec()),
    }
}

fn main() -> ExitCode {
    match cli(std::env::args().skip(1).collect()) {
        Ok(n) => ExitCode::from(n),
        Err(e) => {
            eprintln!("outlooked: {e}");
            ExitCode::from(2)
        }
    }
}

fn cli(args: Vec<String>) -> Result<u8, String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("help" | "--help" | "-h") => print!("{HELP}"),
        Some("--version" | "-V") => println!("outlooked {}", env!("CARGO_PKG_VERSION")),
        Some("spec") => print!("{SPEC}{}", word::facts()),
        Some("mcp") => agent(args.iter().any(|a| a == "--local")),
        Some("serve") => {
            let addr = args.get(1).map_or("127.0.0.1:8092", |s| s);
            http::serve(addr, answer).map_err(|e| format!("{addr}: {e}"))?;
        }
        _ => return check(args),
    }
    Ok(0)
}

fn check(args: Vec<String>) -> Result<u8, String> {
    let (mut files, mut outs, mut json, mut strict, mut width) =
        (vec![], vec![], false, false, 800);
    let (mut images, mut beside, mut outlook, mut better, mut scale, mut github) =
        (false, false, None, None, 100, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--out" => outs.push(it.next().ok_or("-o needs a file")?),
            "--width" => {
                width = it
                    .next()
                    .and_then(|w| w.parse().ok())
                    .filter(|w| (200..=4000).contains(w))
                    .ok_or("--width goes from 200 to 4000")?
            }
            "--fix" => {
                let o = it.next().ok_or("--fix needs a file to write")?;
                page(&o)?;
                better = Some(o);
            }
            "--scale" => {
                scale = it
                    .next()
                    .and_then(|w| w.parse().ok())
                    .filter(|w| (100..=500).contains(w))
                    .ok_or("--scale goes from 100 to 500")?
            }
            "--github" => github = true,
            "--images" => images = true,
            "--beside" => beside = true,
            "--outlook" => outlook = Some(it.next().ok_or("--outlook needs a screenshot")?),
            "--json" => json = true,
            "--strict" => strict = true,
            _ if a.starts_with('-') && a != "-" => {
                return Err(format!("no option {a}; see outlooked --help"));
            }
            _ => files.push(a),
        }
    }
    if files.is_empty() {
        return Err("name a file".into());
    }
    if files.len() > 1 && (!outs.is_empty() || better.is_some()) {
        return Err("-o and --fix work with one file at a time".into());
    }
    if (beside || outlook.is_some()) && outs.is_empty() {
        return Err("name a picture for the views: -o OUT.png".into());
    }
    let view = View {
        width,
        images,
        beside,
        outlook: outlook.as_deref(),
    };
    let mut code = 0;
    for f in &files {
        // One bad file does not stop the others.
        let mut html = match read(f) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("outlooked: {e}");
                code = 2;
                continue;
            }
        };
        let mut name = f;
        if let Some(o) = &better {
            let done = fix::fix(&html);
            std::fs::write(o, &done.html).map_err(|e| format!("{o}: {e}"))?;
            if json {
                println!("{}", done.json(o))
            } else if !github {
                print!("{}", done.text())
            }
            (html, name) = (done.html, o);
        }
        let s = show_at(&html, images, scale);
        if github {
            print!("{}", s.github(name));
        } else if !json {
            print!("{}", s.text(name));
        } else if better.is_none() {
            println!("{}", s.json(name));
        }
        for o in &outs {
            let report = view.write(&html, &s, f, o)?;
            if json && !report.is_empty() {
                println!("{report}")
            } else {
                print!("{}", agreement(&report))
            }
        }
        if !json && !outs.is_empty() && s.remote > 0 && !images {
            println!(
                "  {} from the web not loaded; --images loads them",
                pictures(s.remote)
            );
        }
        if s.breaks() > 0 || strict && s.found.iter().any(|f| f.fact().0 > 0) {
            code = code.max(1);
        }
    }
    Ok(code)
}
