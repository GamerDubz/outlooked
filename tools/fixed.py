"""Does --fix leave the view of browsers alone, and does it help in Outlook? python tools/fixed.py mail.html...
Takes pictures of each email and its corrected version in Chrome or Edge, on a wide and a narrow screen: they must be the same."""
import json, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from playwright.sync_api import sync_playwright

EXE = os.path.abspath("target/release/outlooked" + (".exe" if os.name == "nt" else ""))
CHROME = Path(os.environ.get("ProgramFiles", "")) / "Google/Chrome/Application/chrome.exe"

def fix(name, folder, at):
    out = Path(folder) / f"{at}.html"
    run = lambda *a: subprocess.run([EXE, *map(str, a), "--json"], capture_output=True, text=True, encoding="utf-8", timeout=30)
    before, after = json.loads(run(name).stdout), json.loads(run(name, "--fix", out).stdout)
    again = json.loads(run(out, "--fix", Path(folder) / f"{at}-2.html").stdout)
    return out, before["breaks"], after, again["fixed"]

if __name__ == "__main__":
    bad = 0
    with tempfile.TemporaryDirectory() as folder, sync_playwright() as p:
        with ThreadPoolExecutor(4) as pool: all = list(pool.map(lambda a: fix(a[1], folder, a[0]), enumerate(sys.argv[1:])))
        browser = p.chromium.launch(channel="chrome" if CHROME.is_file() else "msedge")
        for name, (out, breaks, after, again) in zip(sys.argv[1:], all):
            moved = []
            for width in (800, 390):
                page = browser.new_page(viewport=dict(width=width, height=800))
                page.route("**/*", lambda r: r.continue_() if r.request.url.startswith("file:") and not r.request.url.endswith((".png", ".jpg")) else r.abort())
                shots = []
                for f in (Path(name).resolve(), out):
                    page.goto(f.as_uri()); shots.append(page.screenshot(full_page=True))
                if shots[0] != shots[1]: moved.append(width)
                page.close()
            left = [f["code"] for f in after["left"]["findings"] if f["level"] == "breaks"]
            print(f"{Path(name).name}: breaks {breaks} -> {after['left']['breaks']} {left or ''}" + (f"  BROWSER VIEW CHANGED at {moved}" if moved else "") + (f"  NOT DONE AT ONCE: {again}" if again else ""))
            bad += bool(moved or again)
        browser.close()
    sys.exit(1 if bad else 0)
