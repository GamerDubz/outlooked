"""Compares what outlooked shows with what Word laid out: python tools/compare.py target/probe/*.html
Each .html needs the .json next to it that probe.py or mails.py made. Needs Edge."""
import glob, json, os, re, subprocess, sys, tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright
CHROME = Path(os.environ["ProgramFiles"]) / "Google/Chrome/Application/chrome.exe"
JS = """<script nonce="m">onload=()=>{document.documentElement.style.width='700px';const o=[],w=document.createTreeWalker(document.body,4);let n;
while(n=w.nextNode()){if(!n.data.trim())continue;const r=document.createRange(),i=n.data.search(/\\S/);r.setStart(n,i);r.setEnd(n,i+1);const b=r.getClientRects()[0];if(!b)continue;
const c=getComputedStyle(n.parentElement);let bg='auto';for(let e=n.parentElement;e;e=e.parentElement){const k=getComputedStyle(e).backgroundColor;if(k!='rgba(0, 0, 0, 0)'){bg=k;break}}
let td=n.parentElement.closest('td,th');o.push({t:n.data.trim(),x:b.left,y:b.top+scrollY,h:b.height,size:parseFloat(c.fontSize),bold:+c.fontWeight>=600,colour:c.color,bg,font:c.fontFamily,cell:td?td.getBoundingClientRect().width:0})}
for(const e of document.images){const b=e.getBoundingClientRect();o.push({t:'/',x:b.left,y:b.top,h:b.height,img:[b.width,b.height]})}
parent.postMessage([INDEX,o],'*')}</script></body>"""
hexa = lambda c: "auto" if c == "auto" else "#%02x%02x%02x" % tuple(int(float(v)) for v in re.findall(r"[\d.]+", c)[:3])

def mine(files, width=700):
    """Wait for all local browser frames to report their measurements."""
    previews = []
    with tempfile.TemporaryDirectory() as directory:
        for index, source in enumerate(files):
            rendered = Path(directory) / f"{index}.html"
            run = subprocess.run(
                [os.path.abspath("target/release/outlooked.exe"), source, "-o", str(rendered)],
                capture_output=True, text=True, encoding="utf-8", timeout=30,
            )
            if run.returncode not in (0, 1):
                raise SystemExit(run.stderr or f"Could not render {source}.")
            html = rendered.read_text(encoding="utf-8").replace(
                "img-src * data: blob:", "img-src data: blob:;script-src 'nonce-m'", 1,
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
        print(f"#### {f}")
        for i, name in enumerate(truth["names"]):
            ours, why = m.get(i, [])[1:], []
            y0, z0 = w[i][0]["y"], m[i][0]["y"] if i in m else 0
            seen = [p for p in w[i][1:] if p["text"].strip(" \xa0\x01") and not p["hidden"]]
            for p in seen:
                t = re.sub(r"\s+", " ", p["text"].replace("\x01", "").replace("\x0b", " ")).strip()
                if t == "/" or not t: continue
                k = next((k for k in ours if t.startswith(k["t"].split("\n")[0].split("  ")[0][:12].strip())), None)
                if not k: why.append(f"missing {t[:20]!r}"); continue
                ours.remove(k)
                p["x"] = p.get("sx", p["x"]); dx, dy = k["x"] - p["x"], (k["y"] - z0) - (p["y"] - y0)
                if abs(dx) > 5: why.append(f"{t[:12]!r} x {k['x']:.0f}, Word {p['x']:.0f}")
                if abs(dy) > 7 and not p["img"]: why.append(f"{t[:12]!r} y {k['y'] - z0:.0f}, Word {p['y'] - y0:.0f}")
                if abs(k["size"] - p["size"]) > .8: why.append(f"{t[:12]!r} size {k['size']:.1f}, Word {p['size']}")
                if k["bold"] != p["bold"]: why.append(f"{t[:12]!r} bold {k['bold']}, Word {p['bold']}")
                c = "#000000" if p["colour"] == "auto" else p["colour"]
                if hexa(k["colour"]) != c and hexa(k["colour"]) != "#0000ff": why.append(f"{t[:12]!r} colour {hexa(k['colour'])}, Word {c}")
                b = next((v for v in (p["run"], p["back"], p.get("cell", ["auto"] * 4)[3]) if v != "auto"), "auto")
                if b == "auto" and "cell" in p: b = hexa(k["bg"])  # Word does not tell of the last text in a cell
                if b.replace("auto", "#ffffff") != hexa(k["bg"]).replace("auto", "#ffffff"): why.append(f"{t[:12]!r} back {hexa(k['bg'])}, Word {b}")
                if p["font"].lower() not in k["font"].lower() and not (p["font"] == "Times New Roman" and "Times" in k["font"]): why.append(f"{t[:12]!r} font {k['font'][:30]}, Word {p['font']}")
            for k in ours:
                if k["t"] != "/" and not any(k["t"][:8] in p["text"] for p in seen): why.append(f"extra {k['t'][:20]!r}")
            if any("http" in x or "href" in x for x in [open(f, encoding="utf-8").read().split(f"#{i}#</p>", 1)[-1].split("<p style=\"margin:0;font:8px", 1)[0]]):
                why = [x for x in why if " colour " not in x and " back " not in x]  # the first character of a link is its hidden address
            if why: bad += 1; print(f"  {name}: " + "; ".join(why[:5]))
            else: good += 1
    print(f"{good} right, {bad} differ")
