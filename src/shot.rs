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

/// A PNG of the whole page, `width` wide. `base` is the folder that its pictures are named from.
pub fn png(html: &str, base: &Path, width: u32) -> Result<Vec<u8>, String> {
    let exe = browser().ok_or("a picture needs Edge or Chrome; none was found (OUTLOOKED_BROWSER can name one)")?;
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("outlooked-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let done = (|| {
        let base = std::fs::canonicalize(base).map_err(|e| e.to_string())?;
        // Nothing of the email can run: its scripts are gone, and this one only measures.
        let page = html
            .replacen("default-src 'none';img-src * data: blob:;", "default-src 'none';img-src * data: blob: file:;script-src 'nonce-m';", 1)
            .replacen("<style>", &format!("<base href=\"{}/\"><style>", url(&base)), 1)
            .replacen("</body>", &format!("<script nonce=\"m\">onload=()=>{{let e=document.documentElement;e.style.width=\"{width}px\";e.dataset.high=Math.max(document.body.offsetHeight+16,e.offsetHeight)}}</script></body>"), 1);
        let file = dir.join("page.html");
        std::fs::write(&file, page).map_err(|e| e.to_string())?;
        let dom = run(&exe, &dir, &[format!("--window-size={width},800"), "--dump-dom".into(), url(&file)])?;
        let high = dom.split_once("data-high=\"").and_then(|d| d.1.split('"').next()).and_then(|n| n.parse::<f32>().ok()).unwrap_or(800.0);
        let to = dir.join("page.png");
        run(&exe, &dir, &[format!("--window-size={width},{}", high.clamp(50.0, 16000.0) as u32), format!("--screenshot={}", to.display()), url(&file)])?;
        std::fs::read(&to).map_err(|_| "the browser made no picture".to_string())
    })();
    // The browser may hold on to its files for a moment.
    for _ in 0..20 {
        if std::fs::remove_dir_all(&dir).is_ok() || !dir.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    done
}
