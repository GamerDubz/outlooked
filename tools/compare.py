"""Compares what outlooked shows with what Word laid out: python tools/compare.py target/probe/*.html
Each .html needs the .json next to it that probe.py or mails.py made. Needs Edge."""
import base64, glob, json, os, re, subprocess, sys, tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright
CHROME = Path(os.environ["ProgramFiles"]) / "Google/Chrome/Application/chrome.exe"
JS = """<script nonce="m">onload=()=>{document.documentElement.style.width='700px';const o=[],w=document.createTreeWalker(document.body,4);let n;
const upper={uppercase:t=>t.toUpperCase(),lowercase:t=>t.toLowerCase(),capitalize:t=>t.replace(/(^|\\s)\\S/g,x=>x.toUpperCase())};
while(n=w.nextNode()){if(!n.data.trim())continue;const c=getComputedStyle(n.parentElement);let from=0;
// Each line of a <pre> is a paragraph in Word.
for(const part of c.whiteSpace.startsWith('pre')?n.data.split('\\n'):[n.data]){const i=from+part.search(/\\S/),after=from+part.length+1;from=after;if(!part.trim())continue;
const r=document.createRange();r.setStart(n,i);r.setEnd(n,i+1);const b=r.getClientRects()[0];if(!b)continue;let bg='auto';for(let e=n.parentElement;e;e=e.parentElement){const k=getComputedStyle(e).backgroundColor;if(k!='rgba(0, 0, 0, 0)'){bg=k;break}}
let td=n.parentElement.closest('td,th');o.push({t:(upper[c.textTransform]??(t=>t))(part.trim()),x:b.left,y:b.top+scrollY,h:b.height,size:parseFloat(c.fontSize),bold:+c.fontWeight>=600,colour:c.color,bg,font:c.fontFamily,cell:td?td.getBoundingClientRect().width:0,box:!!n.parentElement.closest('.v')})}}
for(const e of document.images){const b=e.getBoundingClientRect();o.push({t:'/',x:b.left,y:b.top,h:b.height,img:[b.width,b.height]})}
parent.postMessage([INDEX,o],'*')}</script></body>"""
hexa = lambda c: "auto" if c == "auto" else "#%02x%02x%02x" % tuple(int(float(v)) for v in re.findall(r"[\d.]+", c)[:3])

def asked(source, dpi):
    """The email with its pictures inside, and with the sizes that Word saw. Word takes the height, cellspacing and cellpadding attributes and the
    sizes of drawings for pixels of the screen, so with a display at 125 % they come out smaller."""
    small = lambda v: f"{float(v) * 96 / dpi:g}"
    html = re.sub(r'(<t[dr]\b[^>]*?\bheight=")(\d+)(")', lambda m: m[1] + small(m[2]) + m[3], source)
    html = re.sub(r'(\bcell(?:spacing|padding)=")(\d+)(")', lambda m: m[1] + small(m[2]) + m[3], html)
    return re.sub(r"<v:[^>]*>", lambda t: re.sub(r"([\d.]+)px", lambda m: small(m[1]) + "px", t[0]), html)

def inline(html):
    def data(m):
        path = Path(m[1].removeprefix("file:///"))
        return f'src="data:image/png;base64,{base64.b64encode(path.read_bytes()).decode()}"' if path.is_file() else m[0]
    return re.sub(r'src="([^"]+)"', data, html)

def mine(files, width=700):
    """Wait for all local browser frames to report their measurements."""
    previews = []
    with tempfile.TemporaryDirectory() as directory:
        for index, source in enumerate(files):
            rendered, given = Path(directory) / f"{index}.html", Path(directory) / f"{index}-in.html"
            dpi = json.loads(Path(source[:-4] + "json").read_text()).get("dpi", 96)
            given.write_text(asked(Path(source).read_text(encoding="utf-8"), dpi), encoding="utf-8")
            run = subprocess.run(
                [os.path.abspath("target/release/outlooked.exe"), str(given), "-o", str(rendered)],
                capture_output=True, text=True, encoding="utf-8", timeout=30,
            )
            if run.returncode not in (0, 1):
                raise SystemExit(run.stderr or f"Could not render {source}.")
            html = inline(rendered.read_text(encoding="utf-8")).replace(
                "img-src data: blob:", "img-src data: blob:;script-src 'nonce-m'", 1,
            )
            previews.append(html.replace("</body>", JS.replace("INDEX", str(index)), 1))
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chrome" if CHROME.is_file() else "msedge", args=["--hide-scrollbars"])
        page = browser.new_page()
        page.route("**/*", lambda route: route.abort())
        page.set_content("<!doctype html><body>")
        page.evaluate(
            """({previews, width}) => {
                window.measurements = {};
                window.onmessage = ({ data }) => {
                    if (Array.isArray(data)) window.measurements[data[0]] = data[1];
                };
                for (const html of previews) {
                    const frame = document.createElement('iframe');
                    frame.width = width;
                    frame.height = 900;
                    frame.srcdoc = html;
                    document.body.append(frame);
                }
            }""",
            {"previews": previews, "width": width},
        )
        page.wait_for_function("count => Object.keys(window.measurements).length === count", arg=len(files), timeout=30000)
        results = page.evaluate("window.measurements")
        browser.close()
    return results

def cases(l, text):
    o, now = {}, None
    for p in l:
        m = re.fullmatch(r"#(\d+)#", p[text].strip())
        if m: now = int(m[1]); o[now] = [p]
        elif now is not None: o[now].append(p)
    return o

if __name__ == "__main__":
    bad = good = 0
    files = [f for pattern in sys.argv[1:] for f in sorted(glob.glob(pattern)) if os.path.exists(f[:-4] + "json")]
    if not files:
        raise SystemExit("Provide .html fixtures with matching Word measurement .json files.")
    shown = mine(files)
    for n, f in enumerate(files):
        truth = json.load(open(f[:-4] + "json")); w, m = cases(truth["word"], "text"), cases(shown[str(n)], "t")
        own = [x.strip("\"' ").lower() for x in re.findall(r"@font-face\s*{[^}]*?font-family:([^;}]+)", open(f, encoding="utf-8").read())]
        print(f"#### {f}")
        for i, name in enumerate(truth["names"]):
            ours, why = m.get(i, [])[1:], []
            y0, z0, left = w[i][0]["y"], m[i][0]["y"] if i in m else 0, m[0][0]["x"] if 0 in m else 0
            seen = [p for p in w[i][1:] if p["text"].strip(" \xa0\x01") and not p["hidden"]]
            for p in seen:
                t = re.sub(r"\s+", " ", p["text"].replace("\x01", "").replace("\x0b", " ")).strip()
                if t == "/" or not t: continue
                if p["img"] and t[0] == "/": t = t[1:].strip(); p["sx"] = p.get("sx", p["x"]) + p["img"][0][0]  # a picture, and text beside it
                k = next((k for k in ours if t.startswith(re.sub(r"\s+", " ", k["t"])[:12].strip())), None)
                if not k: why.append(f"missing {t[:20]!r}"); continue
                ours.remove(k)
                # Word tells where the border around text starts.
                p["x"] = p.get("sx", p["x"]) + (0 if p.get("y") is None else p["box"]); k["x"] -= left
                dx, dy = k["x"] - p["x"], 0 if p["y"] is None else (k["y"] - z0) - (p["y"] - y0)
                if abs(dx) > 5: why.append(f"{t[:12]!r} x {k['x']:.0f}, Word {p['x']:.0f}")
                if abs(dy) > 7 and not p["img"]: why.append(f"{t[:12]!r} y {k['y'] - z0:.0f}, Word {p['y'] - y0:.0f}")
                if abs(k["size"] - p["size"]) > .8: why.append(f"{t[:12]!r} size {k['size']:.1f}, Word {p['size']}")
                if k["bold"] != p["bold"]: why.append(f"{t[:12]!r} bold {k['bold']}, Word {p['bold']}")
                c = "#000000" if p["colour"] == "auto" else p["colour"]
                if hexa(k["colour"]) != c and hexa(k["colour"]) != "#0000ff": why.append(f"{t[:12]!r} colour {hexa(k['colour'])}, Word {c}")
                b = next((v for v in (p["run"], p["back"], p.get("cell", ["auto"] * 4)[3]) if v != "auto"), "auto")
                if b == "auto" and "cell" in p: b = hexa(k["bg"])  # Word does not tell of the last text in a cell
                if b.replace("auto", "#ffffff") != hexa(k["bg"]).replace("auto", "#ffffff"): why.append(f"{t[:12]!r} back {hexa(k['bg'])}, Word {b}")
                if p["font"].lower() in own: p["font"] = "Times New Roman"  # what Word shows for a font that is not on this computer
                if p["font"].lower() not in k["font"].lower() and not (p["font"] == "Times New Roman" and "Times" in k["font"]): why.append(f"{t[:12]!r} font {k['font'][:30]}, Word {p['font']}")
            for k in ours:
                if k["t"] != "/" and not any(re.sub(r"\s+", " ", k["t"])[:8] in re.sub(r"\s+", " ", p["text"].replace("\x0b", " ")) for p in seen): why.append(f"extra {k['t'][:20]!r}")
            if why: bad += 1; print(f"  {name}: " + "; ".join(why[:5]))
            else: good += 1
    print(f"{good} right, {bad} differ")
