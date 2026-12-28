//! Pictures on the web. Loading one tells its sender that the email was opened, so previews load none unless asked to.

/// What a page may load. Local previews put more in front of `img-src`.
pub fn policy(images: bool) -> &'static str {
    if images { "default-src 'none';img-src http: https: data: blob:;style-src 'unsafe-inline'" } else { "default-src 'none';img-src data: blob:;style-src 'unsafe-inline'" }
}
/// Does this address lead off the computer? `//host` and `\\host` do too, and in a file even to a shared folder.
pub fn is_remote(src: &str) -> bool {
    let s: String = src.trim().chars().take(12).filter(|c| !c.is_ascii_control()).collect::<String>().to_ascii_lowercase().replace('\\', "/");
    s.starts_with("//") || ["http:", "https:", "ftp:"].iter().any(|p| s.starts_with(p)) || s.strip_prefix("file:").is_some_and(|r| r.starts_with("//") && !r.starts_with("///"))
}
/// The address to show for a picture; `None` if it stays away.
pub fn allowed(src: &str, images: bool) -> Option<String> {
    let s = src.trim();
    match is_remote(s) {
        false => Some(s.into()),
        true if !images || s.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("file:")) || s.starts_with('\\') => None,
        true => Some(if s.starts_with("//") { format!("https:{s}") } else { s.into() }),
    }
}
/// A grey box of the same shape. Very thin pictures are spacers and stay clear.
pub fn stand_in(w: Option<u32>, h: Option<u32>) -> String {
    let (w, h) = match (w, h) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, (w / 2).max(1)),
        (None, Some(h)) => (h.saturating_mul(2), h),
        _ => (160, 80),
    };
    let look = if w.min(h) < 8 { "fill='none'" } else { "fill='%23f1f1f1' stroke='%23b0b0b0'" };
    format!("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'%3E%3Crect width='100%25' height='100%25' {look}/%3E%3C/svg%3E")
}

/// The email as a browser shows it, made safe to look at: nothing runs, and nothing is fetched unless `images` is set.
pub fn guard(html: &str, images: bool) -> String {
    let policy = if images { "default-src 'none';img-src http: https: data: blob:;style-src http: https: 'unsafe-inline';font-src http: https: data:" } else { "default-src 'none';img-src data: blob:;style-src 'unsafe-inline';font-src data:" };
    let head = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{policy}\"><meta name=\"referrer\" content=\"no-referrer\">");
    // A doctype has to stay in front, as it decides how browsers measure.
    let low = html.to_ascii_lowercase();
    let start = html.len() - html.trim_start().len();
    let cut = if low[start..].starts_with("<!doctype") { low[start..].find('>').map_or(html.len(), |i| start + i + 1) } else { 0 };
    let mut o = String::with_capacity(html.len() + 500);
    o += &html[..cut];
    o += &head;
    if images {
        return o + &html[cut..];
    }
    let mut at = cut;
    while let Some(i) = low[at..].find('<').map(|i| at + i) {
        let name = low[i + 1..].split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap();
        if !matches!(name, "img" | "link" | "base") {
            o += &html[at..=i];
            at = i + 1;
            continue;
        }
        let mut quote = 0;
        let end = low.as_bytes()[i..].iter().position(|&c| {
            if quote != 0 {
                quote = if c == quote { 0 } else { quote };
            } else if matches!(c, b'"' | b'\'') {
                quote = c;
            }
            quote == 0 && c == b'>'
        });
        let end = end.map_or(html.len(), |e| i + e + 1);
        o += &html[at..i];
        if name == "img" {
            o += &picture(&html[i..end]);
        }
        at = end;
    }
    o + &html[at..]
}
/// An `<img>` with a grey box in place of a picture from the web.
fn picture(tag: &str) -> String {
    let doc = crate::dom::parse(tag);
    let Some(n) = doc.nodes.iter().find(|n| n.tag == "img") else { return tag.into() };
    if !n.attr("src").is_some_and(is_remote) && n.attr("srcset").is_none() {
        return tag.into();
    }
    let size = |k: &str| n.attr(k).and_then(|v| v.trim().parse().ok());
    let mut o = "<img".to_string();
    for (k, v) in &n.attrs {
        let v = match k.as_str() {
            "src" if is_remote(v) => stand_in(size("width"), size("height")),
            "srcset" => continue,
            _ => v.clone(),
        };
        if k.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b':' | b'_')) {
            o += &format!(" {k}=\"{}\"", v.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;"));
        }
    }
    o + ">"
}
