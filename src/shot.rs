//! Pictures, drawn by the Edge or Chrome that is on this computer.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn browser() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if let Some(b) = env("OUTLOOKED_BROWSER") {
        return Some(b);
    }
    let mut l = vec![];
    for root in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].into_iter().filter_map(env) {
        l.extend(["Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe"].map(|p| root.join(p)));
    }
    l.extend(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"].map(PathBuf::from));
    for d in std::env::split_paths(&env("PATH").unwrap_or_default()) {
        l.extend(["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge"].map(|p| d.join(p)));
    }
    l.into_iter().find(|p| p.is_file())
}

fn run(exe: &Path, dir: &Path, more: &[String]) -> Result<String, String> {
    let out = std::fs::File::create(dir.join("out")).map_err(|e| e.to_string())?;
    let mut c = Command::new(exe)
        .args(["--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--allow-file-access-from-files"])
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .args(more)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{}: {e}", exe.display()))?;
    let start = Instant::now();
    while c.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > Duration::from_secs(40) {
            let _ = c.kill();
            let _ = c.wait();
            return Err("the browser took too long".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::read_to_string(dir.join("out")).map_err(|e| e.to_string())
}

/// `C:\a b` as `file:///C:/a%20b`.
pub fn url(p: &Path) -> String {
    let s = p.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23").replace('?', "%3F").replace('"', "%22");
    format!("file:///{}", s.trim_start_matches('/'))
}

/// How the pages for pictures may be loaded.
fn args(images: bool, size: (u32, u32)) -> Vec<String> {
    let mut l = vec![format!("--window-size={},{}", size.0, size.1)];
    if !images {
        // Not a single name is looked up.
        l.push("--host-resolver-rules=MAP * ~NOTFOUND".into());
    }
    l
}

/// A folder for one browser, gone afterwards.
struct Folder(PathBuf);
impl Folder {
    fn new() -> Result<Folder, String> {
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("outlooked-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(Folder(dir))
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        // The browser may hold on to its files for a moment.
        for _ in 0..20 {
            if std::fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Takes the picture of a page whose script puts its size, and what else it found, into `data-` attributes of `<html>`.
fn take(page: &str, images: bool, width: u32) -> Result<(Vec<u8>, String), String> {
    let exe = browser().ok_or("a picture needs Edge or Chrome; none was found (OUTLOOKED_BROWSER can name one)")?;
    let dir = Folder::new()?;
    let file = dir.0.join("page.html");
    std::fs::write(&file, page).map_err(|e| e.to_string())?;
    let mut l = args(images, (width, 800));
    l.extend(["--dump-dom".into(), url(&file)]);
    let dom = run(&exe, &dir.0, &l)?;
    let data = |k: &str| dom.split_once(&format!("data-{k}=\"")).and_then(|d| d.1.split('"').next()).unwrap_or("").to_string();
    let high = data("high").parse::<f32>().unwrap_or(800.0);
    let to = dir.0.join("page.png");
    let mut l = args(images, (width, high.clamp(50.0, 16000.0) as u32));
    l.extend([format!("--screenshot={}", to.display()), url(&file)]);
    run(&exe, &dir.0, &l)?;
    Ok((std::fs::read(&to).map_err(|_| "the browser made no picture".to_string())?, data("report")))
}

/// A word that no email can guess.
fn secret() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect()
}

/// A PNG of the whole page, `width` wide. `base` is the folder that its pictures are named from. `html` comes from `show_with`
/// or `remote::guard`: nothing in it runs, and it stands in a frame of its own, away from the script that measures.
pub fn png(html: &str, base: &Path, width: u32, images: bool) -> Result<Vec<u8>, String> {
    let base = std::fs::canonicalize(base).map_err(|e| e.to_string())?;
    let word = secret();
    let html = html.replacen("img-src ", "img-src file: ", 1).replace('&', "&amp;").replace('"', "&quot;");
    let page = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none';img-src file: http: https: data: blob:;style-src http: https: 'unsafe-inline';font-src http: https: data:;script-src 'nonce-{word}'\">\
         <base href=\"{}/\"><style>body{{margin:0}}iframe{{display:block;border:0;width:{width}px;height:800px}}</style></head><body><iframe sandbox=\"allow-same-origin\" srcdoc=\"{html}\"></iframe>\
         <script nonce=\"{word}\">onload=()=>{{const f=document.querySelector('iframe'),d=f.contentDocument,h=Math.min(16000,Math.max(50,d.body.offsetHeight+16,d.compatMode=='BackCompat'?0:d.documentElement.offsetHeight));f.style.height=h+'px';document.documentElement.dataset.high=h}}</script></body></html>",
        url(&base)
    );
    Ok(take(&page, images, width)?.0)
}

/// The email in a browser, what `outlooked` makes of it, and a screenshot of the real Outlook if there is one, side by side.
/// Also returns how far the last two agree, as JSON.
pub fn beside(original: &[u8], shown: &[u8], real: Option<&[u8]>, width: u32) -> Result<(Vec<u8>, String), String> {
    let kind = |b: &[u8]| match b {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, ..] => Some("image/jpeg"),
        _ => None,
    };
    let mut figures = String::new();
    for (name, b) in [("In a browser", Some(original)), ("In Outlook, worked out", Some(shown)), ("In Outlook, your screenshot", real)] {
        if let Some(b) = b {
            let k = kind(b).ok_or("the screenshot is not a PNG or JPEG picture")?;
            figures += &format!("<figure><figcaption>{name}</figcaption><div><img src=\"data:{k};base64,{}\"></div></figure>", crate::mcp::base64(b));
        }
    }
    let (count, word) = (if real.is_some() { 3 } else { 2 }, secret());
    let page = include_str!("beside.html").replace("WIDTH", &width.to_string()).replace("SECRET", &word).replace("FIGURES", &figures);
    take(&page, false, count * (width + 24) + 24)
}
