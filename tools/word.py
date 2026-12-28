"""Opens HTML in Word, the engine of classic Outlook on Windows, in a hidden copy of its own, and reads its layout.
Nothing is printed or drawn, so it works without a printer. All sizes are in CSS pixels."""
import ctypes, os, threading, win32com.client, win32process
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

def paragraphs(d):
    """Every paragraph: its place, look, and the pictures and cell it holds."""
    out, w = [], d.ActiveWindow
    see = lambda f: w.GetPoint(0, 0, 0, 0, f)
    left, zoom = see(d.Range(0, 1))[0], w.View.Zoom.Percentage / 100 * DPI / 96
    for p in d.Paragraphs:
        r = p.Range; f = d.Range(r.Start, r.Start + 1); e = d.Range(max(r.Start, r.End - 1), max(r.Start, r.End - 1))
        t = dict(text=r.Text.strip("\r\x07"), x=px(f.Information(5)), y=px(f.Information(6)) + 2100 * (f.Information(3) - 1), end=px(e.Information(5)), ey=px(e.Information(6)),
                 font=f.Font.Name, size=px(f.Font.Size), strike=bool(f.Font.StrikeThrough), colour=colour(f.Font.Color), bold=bool(f.Font.Bold), under=f.Font.Underline, back=colour(p.Shading.BackgroundPatternColor), run=colour(f.Font.Shading.BackgroundPatternColor),
                 align=p.Alignment, before=px(p.SpaceBefore), after=px(p.SpaceAfter), left=px(p.LeftIndent), right=px(p.RightIndent), rule=p.LineSpacingRule, line=px(p.LineSpacing), hidden=bool(f.Font.Hidden))
        # Information() knows nothing of alignment and of margins of divs; the screen does.
        try: w.ScrollIntoView(f); w.HorizontalPercentScrolled = 0; t["sx"] = round((see(f)[0] - left) / zoom, 1)
        except Exception: pass
        t["border"] = [(i, b.LineWidth / 8 / .75, colour(b.Color)) for i in (1, 2, 3, 4) for b in [p.Borders(-i)] if b.LineStyle]
        t["box"] = bool(f.Font.Borders(1).LineStyle)  # text has one border all round, or none
        t["img"] = [(px(s.Width), px(s.Height)) for s in r.InlineShapes]
        if r.Information(12):
            try: c = r.Cells(1)
            except Exception: continue  # the mark at the end of a row
            t["cell"] = (c.RowIndex, c.ColumnIndex, px(c.Width), colour(c.Shading.BackgroundPatternColor), [px(v) for v in (c.TopPadding, c.RightPadding, c.BottomPadding, c.LeftPadding)], c.HeightRule and px(c.Height), c.VerticalAlignment)
            t["table"] = (r.Tables(1).NestingLevel, r.Tables(1).Rows.Alignment, r.Tables(1).Rows.WrapAroundText)
        out.append(t)
    return out
