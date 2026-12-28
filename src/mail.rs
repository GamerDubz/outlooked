//! Finds the HTML in a saved message (.eml), or takes the file as HTML.

/// The value of a header, with its continued lines.
fn header(head: &str, name: &str) -> Option<String> {
    let mut lines = head.lines();
    while let Some(l) = lines.next() {
        if let Some((k, v)) = l.split_once(':')
            && k.eq_ignore_ascii_case(name)
        {
            return Some(lines.take_while(|l| l.starts_with([' ', '\t'])).fold(v.trim().to_string(), |a, l| a + " " + l.trim()));
        }
    }
    None
}
/// One parameter of a header, such as `boundary`.
fn param(v: &str, name: &str) -> Option<String> {
    v.split(';').skip(1).find_map(|p| p.split_once('=').filter(|p| p.0.trim().eq_ignore_ascii_case(name)).map(|p| p.1.trim().trim_matches('"').to_string()))
}

fn quoted(b: &[u8]) -> Vec<u8> {
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i] == b'=' {
            if b[i + 1..].starts_with(b"\r\n") {
                i += 3;
                continue;
            }
            if b[i + 1..].starts_with(b"\n") {
                i += 2;
                continue;
            }
            if let Some(n) = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                o.push(n);
                i += 3;
                continue;
            }
        }
        o.push(b[i]);
        i += 1;
    }
    o
}
fn unbase64(b: &[u8]) -> Vec<u8> {
    let (mut o, mut v, mut n) = (Vec::with_capacity(b.len() * 3 / 4), 0u32, 0);
    for c in b {
        let d = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        v = v << 6 | d as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((v >> n) as u8);
        }
    }
    o
}
/// UTF-8 (or UTF-16 with its mark), else the characters of Windows Western.
fn letters(b: &[u8]) -> String {
    match b {
        [0xFF, 0xFE, r @ ..] => return String::from_utf16_lossy(&r.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>()),
        [0xFE, 0xFF, r @ ..] => return String::from_utf16_lossy(&r.as_chunks().0.iter().map(|c| u16::from_be_bytes(*c)).collect::<Vec<_>>()),
        _ => {}
    }
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
    ];
    match std::str::from_utf8(b) {
        Ok(s) => s.trim_start_matches('\u{FEFF}').into(),
        Err(_) => b.iter().map(|&c| if (0x80..0xA0).contains(&c) { HIGH[c as usize - 0x80] } else { c as char }).collect(),
    }
}

fn part(b: &[u8], deep: usize) -> Option<String> {
    let cut = |w: &[u8]| b.windows(w.len()).position(|x| x == w).map(|i| (i, i + w.len()));
    let (end, body) = match (cut(b"\r\n\r\n"), cut(b"\n\n")) {
        (Some(a), Some(b)) => if a.0 < b.0 { a } else { b },
        (a, b) => a.or(b)?,
    };
    let (head, body) = (String::from_utf8_lossy(&b[..end]), &b[body..]);
    let kind = header(&head, "content-type").unwrap_or_default();
    let low = kind.to_ascii_lowercase();
    if low.starts_with("multipart/") && deep < 10 {
        let mark = format!("--{}", param(&kind, "boundary").filter(|b| !b.is_empty())?).into_bytes();
        let at: Vec<usize> = (0..body.len().saturating_sub(mark.len() - 1)).filter(|&i| (i == 0 || body[i - 1] == b'\n') && body[i..].starts_with(&mark)).collect();
        return at.iter().enumerate().find_map(|(i, &a)| {
            let end = at.get(i + 1).copied().unwrap_or(body.len());
            let from = a + body[a..end].iter().position(|c| *c == b'\n')? + 1;
            part(&body[from..end], deep + 1)
        });
    }
    if !low.starts_with("text/html") {
        return None;
    }
    Some(letters(&match header(&head, "content-transfer-encoding").unwrap_or_default().to_ascii_lowercase().as_str() {
        "quoted-printable" => quoted(body),
        "base64" => unbase64(body),
        _ => body.to_vec(),
    }))
}

/// The HTML of a message or a page.
pub fn html(b: &[u8]) -> Result<String, String> {
    let first = b.iter().find(|c| !c.is_ascii_whitespace() && !matches!(c, 0xEF | 0xBB | 0xBF));
    let head = String::from_utf8_lossy(&b[..b.len().min(20000)]);
    // A message starts with headers, a page with a tag.
    if first.is_some_and(|c| *c != b'<') && ["content-type", "mime-version", "received", "from"].iter().any(|h| header(head.split("\n\n").next().unwrap().split("\r\n\r\n").next().unwrap(), h).is_some()) {
        return part(b, 0).ok_or("this message has no HTML part".into());
    }
    if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err("this is an Outlook .msg file: save it as .eml or .html first".into());
    }
    Ok(letters(b))
}
