"""Shows what Word does with single features: python tools/cases1.py [FROM TO]"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from word import Word, paragraphs, DPI, PAGE

def image(name):
    """A test picture, with its whole path, as Word needs it."""
    return os.path.join(os.path.dirname(os.path.abspath(__file__)), "img", name).replace(os.sep, "/")

def probe(cases, name, head=""):
    if len(sys.argv) > 2:
        cases, name = cases[int(sys.argv[1]):int(sys.argv[2])], name + "_" + sys.argv[1]
    os.makedirs("target/probe", exist_ok=True)
    f = f"target/probe/{name}.html"
    body = "".join(f'<p style="margin:0;font:8px Arial">#{i}#</p>{h}' for i, (_, h) in enumerate(cases))
    open(f, "w", encoding="utf-8").write(f'<!doctype html><html><head><meta charset="utf-8">{PAGE}{head}</head><body style="margin:0;font:16px Arial"><div class="W">{body}<p style="margin:0;font:8px Arial">#99999#</p></div></body></html>')
    with Word() as w:
        d = w.open(f); l = paragraphs(d); d.Close(False)
    json.dump({'names': [c[0] for c in cases], 'word': l, 'dpi': DPI}, open(f[:-4] + 'json', 'w'))
    if 'quiet' in sys.argv: return
    plain = dict(font="Arial", size=16.0, colour="auto", bold=False, under=0, back="auto", run="auto", align=0, before=0, after=0, left=0, right=0, rule=0, line=16.0, hidden=False, border=[], img=[], box=False, strike=False)
    y = 0
    for p in l:
        m = re.fullmatch(r"#(\d+)#", p["text"])
        if m:
            if int(m[1]) < 99999: print(f"== {cases[int(m[1])][0]}")
            y = p["y"]; continue
        if p["y"] is None: print(f"   {p['text'][:28]!r} x {p['x']} in a drawing"); continue
        more = " ".join(f"{k}={v}" for k, v in p.items() if k in plain and v != plain[k] or k in ("cell",) or k == "table" and v != (1, 0, 0))
        print(f"   {p['text'][:28]!r} x {p['x']}..{p['end']} y {p['y'] - y:.1f}..{p['ey'] - y:.1f} {more}")
