//! The command line, the MCP server and the web server.

use outlooked::http::Reply;
use outlooked::json::{Json, quote};
use outlooked::mcp::Content;
use outlooked::{Shown, http, mail, mcp, shot, show, word};
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "outlooked: shows what classic Outlook does to an HTML email

  outlooked FILE...              list what breaks or changes in Outlook, with lines and fixes
      -o OUT.html                also write the email as Outlook shows it, for any browser
      -o OUT.png                 the same as a picture (uses the Edge or Chrome on this computer)
      --width N                  width of the picture (800)
      --json                     the list as JSON, one line for each file
      --strict                   small differences count as a failure too
  outlooked mcp [--local]        MCP server for AI agents; --local keeps it to files in this folder
  outlooked serve [HOST:PORT]    the web page on this computer (127.0.0.1:8092)
  outlooked spec                 the rules, and every finding there is

FILE is .html or .eml, or - for standard input. Exit code: 0 fine, 1 something breaks, 2 could not be read.
";

const SPEC: &str = "What it stands for
  Classic Outlook for Windows (2016 to 2024 and Microsoft 365), which draws mail with Word. The new Outlook, Outlook on the web
  and Outlook for Mac draw like a browser and are not meant here.
  The rules were measured with Word 16 on Windows using 345 test pages and emails.

What Word keeps
  Text     font-family font-size font-weight (600 and up is bold) font-style color text-decoration text-transform letter-spacing
  Blocks   text-align line-height (with a unit) background-color border margin; padding only next to a border
  Tables   width max-width height, cell padding, bgcolor, border, align, valign, cellspacing, cellpadding, colspan, rowspan
  Images   the width, height and align attributes, as plain numbers
  Colours  #rgb #rrggbb rgb() and names
  Rules    tag .class tag.class #id and those with spaces between; of several classes only the first; no @media
  Comments <!--[if mso]> is read as Outlook 16 does; VML boxes are drawn roughly

What this cannot tell
  Exact line breaks, 120 dpi scaling, dark mode, signatures, and what a mail service changes on the way.

Findings
";

const TOOLS: &str = r#"[{"name":"check","description":"List what classic Outlook for Windows (Word engine) breaks or changes in an HTML email, with line numbers and fixes. Give path (.html or .eml) or html.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"html":{"type":"string"}}},"annotations":{"readOnlyHint":true}},{"name":"show","description":"See an HTML email as classic Outlook for Windows shows it: returns a picture (needs Edge or Chrome on this computer). With out, writes that .html or .png instead.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"html":{"type":"string"},"width":{"type":"integer","description":"window width, 800"},"out":{"type":"string","description":"file to write: .html or .png"}}}},{"name":"spec","description":"The rules of Outlook's engine, and every finding with its fix","inputSchema":{"type":"object","properties":{}},"annotations":{"readOnlyHint":true}}]"#;

const PAGE: &str = include_str!("../web/index.html");
const WASM: &[u8] = include_bytes!("../web/outlooked.wasm");

fn read(path: &str) -> Result<String, String> {
    let mut b = vec![];
    if path == "-" { std::io::stdin().read_to_end(&mut b).map(|_| ()) } else { std::fs::read(path).map(|d| b = d) }.map_err(|e| format!("{path}: {e}"))?;
    mail::html(&b).map_err(|e| format!("{path}: {e}"))
}
fn folder(path: &str) -> &Path {
    Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(".".as_ref())
}
fn write(s: &Shown, from: &str, out: &str, width: u32) -> Result<(), String> {
    let data = match out.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => s.html.clone().into_bytes(),
        "png" => shot::png(&s.html, folder(from), width)?,
        _ => return Err(format!("{out}: name it .html or .png")),
    };
    std::fs::write(out, data).map_err(|e| format!("{out}: {e}"))
}

/// Is the folder of `path` this one or inside it?
fn local(path: &str) -> bool {
    let full = |p: &Path| std::fs::canonicalize(p).ok();
    let place = full(path.as_ref()).or_else(|| full(folder(path)));
    matches!((place, full(".".as_ref())), (Some(p), Some(d)) if p.starts_with(&d))
}

fn agent(only_local: bool) {
    mcp::serve("outlooked", "Tells what classic Outlook for Windows does to an HTML email. Call check for the list of problems with fixes, show for a picture.", TOOLS, |name, a| {
        if name == "spec" {
            return Ok(vec![Content::Text(format!("{SPEC}{}", word::facts()))]);
        }
        if name != "check" && name != "show" {
            return Err(format!("no tool {name}"));
        }
        let (path, out) = (a.get("path").str(), a.get("out").str());
        if let Some(p) = [path, out].into_iter().flatten().find(|p| only_local && !local(p)) {
            return Err(format!("{p} is not in this folder"));
        }
        let s = show(&match (path, a.get("html").str()) {
            (Some("-"), _) => return Err("standard input is in use".into()),
            (Some(p), _) => read(p)?,
            (None, Some(h)) => h.into(),
            _ => return Err("give path or html".into()),
        });
        if name == "check" {
            return Ok(vec![Content::Text(s.json(path.unwrap_or("")))]);
        }
        let from = path.unwrap_or("./x");
        let width = match a.get("width") {
            Json::Null => 800,
            w => w.num().filter(|w| (200.0..=4000.0).contains(w)).ok_or("width goes from 200 to 4000")? as u32,
        };
        Ok(vec![match out {
            Some(o) => {
                write(&s, from, o, width)?;
                Content::Text(format!("wrote {o}"))
            }
            None => Content::Png(shot::png(&s.html, folder(from), width)?),
        }])
    });
}

fn answer(method: &str, path: &str, body: &[u8]) -> Reply {
    const HTML: &str = "text/html; charset=utf-8";
    match (method, path) {
        ("GET", "/") => Reply(200, HTML, PAGE.into()),
        ("GET", "/outlooked.wasm") => Reply(200, "application/wasm", WASM.into()),
        ("GET", "/health") => Reply::health(),
        ("GET", "/spec") => Reply(200, "text/plain; charset=utf-8", format!("{SPEC}{}", word::facts()).into()),
        ("POST", "/check" | "/show") => match mail::html(body) {
            Ok(h) if path == "/show" => Reply(200, HTML, show(&h).html.into()),
            Ok(h) => Reply(200, "application/json", show(&h).json("").into()),
            Err(e) => Reply(400, "application/json", format!("{{\"error\":{}}}", quote(&e)).into()),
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
    let (mut files, mut outs, mut json, mut strict, mut width) = (vec![], vec![], false, false, 800);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--out" => outs.push(it.next().ok_or("-o needs a file")?),
            "--width" => width = it.next().and_then(|w| w.parse().ok()).filter(|w| (200..=4000).contains(w)).ok_or("--width goes from 200 to 4000")?,
            "--json" => json = true,
            "--strict" => strict = true,
            _ if a.starts_with('-') && a != "-" => return Err(format!("no option {a}; see outlooked --help")),
            _ => files.push(a),
        }
    }
    if files.is_empty() {
        return Err("name a file".into());
    }
    if files.len() > 1 && !outs.is_empty() {
        return Err("-o works with one file at a time".into());
    }
    let mut code = 0;
    for f in &files {
        // One bad file does not stop the others.
        let html = match read(f) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("outlooked: {e}");
                code = 2;
                continue;
            }
        };
        let s = show(&html);
        if json { println!("{}", s.json(f)) } else { print!("{}", s.text(f)) }
        for o in &outs {
            write(&s, f, o, width)?;
        }
        if s.breaks() > 0 || strict && s.found.iter().any(|f| f.fact().0 > 0) {
            code = code.max(1);
        }
    }
    Ok(code)
}
