"""Lays out whole emails in Word, for compare.py: python tools/mails.py tests/mail/*.html"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from word import Word, paragraphs, DPI, PAGE
os.makedirs("target/mail", exist_ok=True)
mark = lambda i: f'<p style="margin:0;font:8px Arial">#{i}#</p>'
with Word(100) as w:
    for f in sys.argv[1:]:
        s = open(f, encoding="utf-8").read(); to = "target/mail/" + os.path.basename(f)
        # The page of Word gets the width of the window; marks show where things start.
        s = re.sub(r"(<body[^>]*>)", lambda m: m[1] + '<div class="W">' + mark(0), s, count=1).replace("</head>", PAGE + "</head>").replace("</body>", mark(99999) + "</div></body>")
        open(to, "w", encoding="utf-8").write(s)
        d = w.open(to); l = paragraphs(d); d.Close(False)
        json.dump({"names": ["whole email"], "word": l, "dpi": DPI}, open(to[:-4] + "json", "w"))
