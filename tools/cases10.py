"""What --fix puts in, and what a display with another scale does to sizes, with and without PixelsPerInch."""
import sys
from probe import probe, image
import glob, os
I = image(os.path.basename(sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), "img", "*.png")))[0]))
O = '<!--[if mso]><table role="presentation" width="300" align="center" cellpadding="0" cellspacing="0" border="0"><tr><td><![endif]-->'
C = '<!--[if mso]></td></tr></table><![endif]-->'
cases = [
 ("ghost", O + '<div style="max-width:300px;margin:0 auto">Text</div>' + C), ("ghost right after a table", '<table align="center" width="200" cellpadding="0" cellspacing="0"><tr><td>one</td></tr></table>' + O + '<div style="max-width:300px">two</div>' + C),
 ("ghost font", O + '<div style="max-width:300px;font-family:Verdana;color:#ff0000;font-size:20px">Text</div>' + C), ("table margin auto + align", '<table align="center" width="300" cellpadding="0" cellspacing="0" style="margin:0 auto"><tr><td>Text</td></tr></table>'),
 ("height attr", '<table cellpadding="0" cellspacing="0"><tr><td height="100" valign="bottom">Text</td></tr></table>'), ("height css", '<table cellpadding="0" cellspacing="0"><tr><td style="height:100px" valign="bottom">Text</td></tr></table>'),
 ("cellpadding", '<table cellpadding="50" cellspacing="0"><tr><td>Text</td></tr></table>'), ("css padding", '<table cellpadding="0" cellspacing="0"><tr><td style="padding:50px">Text</td></tr></table>'), ("cellspacing", '<table cellpadding="0" cellspacing="50"><tr><td>Text</td></tr></table>'),
 ("width attr", '<table cellpadding="0" cellspacing="0" width="400"><tr><td width="200">Text</td><td width="200">b</td></tr></table>'), ("width css", '<table cellpadding="0" cellspacing="0" style="width:400px"><tr><td style="width:200px">Text</td><td>b</td></tr></table>'),
 ("img attrs", f'<p style="margin:0"><img src="file:///{I}" width="100" height="50">Text</p>'), ("img css", f'<p style="margin:0"><img src="file:///{I}" width="100" height="50" style="width:100px;height:50px">Text</p>'), ("img none", f'<p style="margin:0"><img src="file:///{I}">Text</p>'),
 ("border attr", '<table border="8" cellpadding="0" cellspacing="0"><tr><td>Text</td></tr></table>'), ("font px", '<p style="margin:0;font-size:30px">Text</p>'), ("line px", '<p style="margin:0;line-height:60px">Text</p>'),
]
PPI = '<!--[if gte mso 9]><xml><o:OfficeDocumentSettings><o:AllowPNG/><o:PixelsPerInch>96</o:PixelsPerInch></o:OfficeDocumentSettings></xml><![endif]-->'
if "ppi" in sys.argv: probe(cases, "c10ppi", PPI)
else: probe(cases, "c10")
