"""Opens HTML in Word, the engine of classic Outlook on Windows, in a hidden copy of its own, and reads its layout.
Nothing is printed or drawn, so it works without a printer. All sizes are in CSS pixels."""
import ctypes, os, re, threading, win32com.client, win32process
ctypes.windll.user32.SetProcessDPIAware()
DPI = ctypes.windll.gdi32.GetDeviceCaps(ctypes.windll.user32.GetDC(0), 88)

W = 700
PAGE = "<style>@page W{size:%gpt 1580pt;margin:0} div.W{page:W}</style>" % (W * .75)
px = lambda v: round(v / .75, 1)
def colour(v):
    return "auto" if v is None or v < 0 or v == 9999999 else "#%02x%02x%02x" % (v & 255, v >> 8 & 255, v >> 16 & 255)

class Word:
    def __init__(self, limit=150):
        self.w = win32com.client.gencache.EnsureDispatch(win32com.client.DispatchEx("Word.Application"))
        self.w.DisplayAlerts = 0
        self.w.AutomationSecurity = 3  # no macros
        d = self.w.Documents.Add()
        pid = win32process.GetWindowThreadProcessId(self.w.ActiveWindow.Hwnd)[1]
        d.Close(False)
        self.done = threading.Event()
        # If it hangs, stop this copy and no other.
        threading.Thread(target=lambda: self.done.wait(limit) or (print("Word hung", flush=True), os.kill(pid, 9)), daemon=True).start()
    def __enter__(self): return self
    def __exit__(self, *_):
        self.w.Quit(False); self.done.set()
    def open(self, f):
        return self.w.Documents.Open(os.path.abspath(f), ConfirmConversions=False, ReadOnly=True, AddToRecentFiles=False)

def drawn(p, box, see, left, zoom):
    """A paragraph in a drawing. It has no place on the page of its own, so only the screen tells where it is."""
    r = p.Range; f = r.Characters(1); at = see(f)
    return dict(text=r.Text.strip("\r\x07"), x=round((at[0] - left) / zoom, 1), y=None, top=at[1], font=f.Font.Name, size=px(f.Font.Size), colour=colour(f.Font.Color), bold=bool(f.Font.Bold),
                run="auto", back=colour(box.Fill.ForeColor.RGB) if box.Fill.Visible else "auto", hidden=False, img=[], box=True)

def first(d, r):
    """The first character of a paragraph that shows: links start with their hidden address, and what follows a table with a hidden mark."""
    at = r.Start
    if r.Fields.Count and r.Fields(1).Code.Start - 1 <= at: at = r.Fields(1).Result.Start
    while at < r.End - 1 and (d.Range(at, at + 1).Font.Hidden or not d.Range(at, at + 1).Text): at += 1  # no text: a picture that floats hangs here
    return d.Range(at, at + 1)

def paragraphs(d):
    """Every paragraph: its place, look, and the pictures and cell it holds."""
    out, w = [], d.ActiveWindow
    see = lambda f: w.GetPoint(0, 0, 0, 0, f)
    w.ScrollIntoView(d.Range(0, 1)); w.HorizontalPercentScrolled = 0; left, zoom = see(d.Range(0, 1))[0], w.View.Zoom.Percentage / 100 * DPI / 96
    boxes = {}
    for s in d.Shapes:
        if s.Type != 13 and s.TextFrame.HasText: boxes.setdefault(s.Anchor.Paragraphs(1).Range.Start, []).append(s)
    todo = [(p, None) for p in d.Paragraphs]
    for i in range(len(todo) - 1, -1, -1):
        # The text of a drawing stands after the paragraph that holds the drawing.
        for s in boxes.get(todo[i][0].Range.Start, []): todo[i + 1:i + 1] = [(p, s) for p in s.TextFrame.TextRange.Paragraphs]
    for p, box in todo:
        if box: out.append(drawn(p, box, see, left, zoom)); continue
        r = p.Range; f = first(d, r); e = d.Range(max(r.Start, r.End - 1), max(r.Start, r.End - 1))
        t = dict(text=r.Text.strip("\r\x07"), x=px(f.Information(5)), y=px(f.Information(6)) + 2100 * (f.Information(3) - 1), end=px(e.Information(5)), ey=px(e.Information(6)),
                 font=f.Font.Name, size=px(f.Font.Size), strike=bool(f.Font.StrikeThrough), colour=colour(f.Font.Color), bold=bool(f.Font.Bold), under=f.Font.Underline, back=colour(p.Shading.BackgroundPatternColor), run=colour(f.Font.Shading.BackgroundPatternColor),
                 align=p.Alignment, before=px(p.SpaceBefore), after=px(p.SpaceAfter), left=px(p.LeftIndent), right=px(p.RightIndent), rule=p.LineSpacingRule, line=px(p.LineSpacing), hidden=bool(f.Font.Hidden))
        # Information() knows nothing of alignment and of margins of divs; the screen does.
        try: w.ScrollIntoView(f); w.HorizontalPercentScrolled = 0; t["sx"] = round((see(f)[0] - left) / zoom, 1)
        except Exception: pass
        t["border"] = [(i, b.LineWidth / 8 / .75, colour(b.Color)) for i in (1, 2, 3, 4) for b in [p.Borders(-i)] if b.LineStyle]
        t["box"] = 0 if t["border"] else f.Font.Borders(1).LineStyle and f.Font.Borders(1).LineWidth / 8 / .75  # text has one border all round, or none
        t["img"] = [(px(s.Width), px(s.Height)) for s in r.InlineShapes]
        if f.Information(12):
            try: c = f.Cells(1)
            except Exception: continue  # the mark at the end of a row
            t["cell"] = (c.RowIndex, c.ColumnIndex, px(c.Width), colour(c.Shading.BackgroundPatternColor), [px(v) for v in (c.TopPadding, c.RightPadding, c.BottomPadding, c.LeftPadding)], c.HeightRule and px(c.Height), c.VerticalAlignment)
            t["table"] = (f.Tables(1).NestingLevel, f.Tables(1).Rows.Alignment, f.Tables(1).Rows.WrapAroundText)
        t["at"] = f.Start
        out.append(t)
    # Tables that float outside a cell lie on each other in the print view. Outlook uses the web view, where they stand in a row.
    floats = [i for i, t in enumerate(out) if t.get("table") and t["table"][0] == 1 and t["table"][2] and t["table"][1] != 2]
    if floats:
        w.View.Type = 6
        def web(i):
            f = d.Range(out[i]["at"], out[i]["at"] + 1); w.ScrollIntoView(f); w.HorizontalPercentScrolled = 0
            return see(f)[0] / zoom
        for i in floats:
            if i - 1 not in floats: start = web(i)
            for k in {i, i + 1} & set(range(len(out))):
                if not re.fullmatch(r"#\d+#", out[k]["text"]) and "at" in out[k] and (out[k].get("table") or [0, 0])[1] != 2: out[k]["sx"] = round(web(k) - start, 1)
        w.View.Type = 3
    for t in out: t.pop("at", None)
    return out
