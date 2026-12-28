"""An email in a browser, in the preview and as Word draws it, side by side: python tools/look.py tests/mail/receipt.html target/look.png
Word's own picture stands in for a screenshot of Outlook, which has the same engine. Needs Windows with Word."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

sys.path.insert(0, os.path.dirname(__file__))
from word import PAGE, Word

DRAW = """param($from, $to)
Add-Type -AssemblyName System.Drawing
$m = [Drawing.Image]::FromFile($from)
$w = [int]($m.Width * 96 / $m.HorizontalResolution); $h = [int]($m.Height * 96 / $m.VerticalResolution)
$b = New-Object Drawing.Bitmap 700, ($h + 16)
$g = [Drawing.Graphics]::FromImage($b); $g.Clear('White'); $g.DrawImage($m, 0, 8, $w, $h); $b.Save($to)"""

source, out = Path(sys.argv[1]), sys.argv[2]
with tempfile.TemporaryDirectory() as directory:
    d = Path(directory)
    html = source.read_text(encoding="utf-8")
    page = PAGE.replace("margin:0", "margin:0 6pt")  # Outlook keeps 8 pixels free at the sides
    html = re.sub(r"(<body[^>]*>)", r'\1<div class="W">', html, count=1).replace("</head>", page + "</head>").replace("</body>", "</div></body>")
    (d / "page.html").write_text(html, encoding="utf-8")
    (d / "draw.ps1").write_text(DRAW, encoding="utf-8")
    with Word(60) as w:
        doc = w.open(str(d / "page.html"))
        (d / "word.emf").write_bytes(bytes(doc.Content.EnhMetaFileBits))
        doc.Close(False)
    subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", d / "draw.ps1", d / "word.emf", d / "word.png"], check=True)
    run = subprocess.run([os.path.abspath("target/release/outlooked.exe"), source, "--width", "700", "--outlook", d / "word.png", "-o", out, "--json"], capture_output=True, text=True, encoding="utf-8")
    if run.returncode == 2: raise SystemExit(run.stderr)
    print(json.dumps(json.loads(run.stdout.splitlines()[-1]), indent=1))
