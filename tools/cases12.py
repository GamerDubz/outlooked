"""The tables that --fix puts around blocks, columns and buttons, for Word only."""
from probe import probe
IF, END = "<!--[if mso]>", "<![endif]-->"
def cell(css, more=""): return f'<table role="presentation" cellpadding="0" cellspacing="0" border="0"{more}><tr><td style="{css}">'
def ghost(css, inner, more=""): return IF + cell(css, more) + END + inner + IF + "</td></tr></table>" + END
A = '<a href="http://a" style="display:inline-block;padding:14px 28px;background:#1f6feb;color:#ffffff;text-decoration:none">Choose</a>'
F = "font-family:Verdana;font-size:20px;color:#ff0000"
probe([
 ("lh 200% then 1.5", '<p style="margin:0;line-height:200%;line-height:1.5">Text<br>more</p>'),
 ("margin in cell", ghost("background:#00aa00", '<div style="margin:24px 0">Text</div><p style="margin:0">b</p>') + "after"),
 ("margin alt 0 in cell", ghost("background:#00aa00", '<div style="margin:24px 0;mso-margin-top-alt:0;mso-margin-bottom-alt:0">Text</div><p style="margin:0">b</p>') + "after"),
 ("margin alt 0 before", ghost("background:#00aa00", '<div style="mso-margin-top-alt:0;mso-margin-bottom-alt:0;margin:24px 0">Text</div><p style="margin:0">b</p>') + "after"),
 ("table margin", "<div>a</div>" + ghost("padding:10px", "<div>Text</div>", ' style="margin-top:24px;margin-bottom:24px"') + "<div>after</div>"),
 ("padding cell", ghost("padding:32px;background:#eeeeee;" + F, '<div style="padding:32px;background:#eeeeee">Text</div>', ' width="560" align="center"')),
 ("button in p", '<p style="margin:24px 0 0">' + ghost("padding:14px 28px;background:#1f6feb", A) + "</p><div>after</div>"),
 ("button in div", "<div>" + ghost("padding:14px 28px;background:#1f6feb", A) + "</div><div>after</div>"),
 ("button centred", '<div style="text-align:center">' + ghost("padding:14px 28px;background:#1f6feb", A, ' align="center"') + "</div><div>after</div>"),
 ("columns", IF + '<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr><td width="50%" valign="top" style="padding:16px;background:#eeeeee">' + END + '<div style="padding:16px;background:#eeeeee">one<br>two</div>' + IF + '</td><td width="16" style="font-size:0">&nbsp;</td><td width="50%" valign="top" style="padding:16px;background:#dddddd">' + END + '<div>three</div>' + IF + "</td></tr></table>" + END),
 ("table by id", '<div style="font-family:Verdana;color:#ff0000"><table id="mso1" cellpadding="0" cellspacing="0"><tr><td>Text</td><td style="color:#0000aa">own</td></tr></table></div>'),
 ("ghost in ghost", ghost("padding:20px", '<div>' + ghost("padding:10px;color:#ff0000", "<div>Text</div>", ' width="200"') + "</div>", ' width="400"')),
], "c12", "<!--[if mso]><style>#mso1{font-family:Verdana;color:#ff0000;font-size:20px}</style><![endif]-->")
