"""Padding that is written for Outlook only, as MJML and React Email write their buttons."""
from probe import probe
def cell(td, a): return f'<table cellpadding="0" cellspacing="0" border="0"><tr><td style="{td}"><a href="http://a" style="{a}">Button</a></td></tr></table><div>after</div>'
I = lambda w, r="": f'<!--[if mso]><i style="mso-font-width:{w}%;{r}">&#8202;&#8202;</i><![endif]-->'
probe([
 ("td pad alt", cell("mso-padding-alt:10px 25px;background:#1f6feb", "color:#ffffff;padding:10px 25px;mso-padding-alt:0px")), ("td pad and alt", cell("padding:40px;mso-padding-alt:10px 25px", "color:#ff0000")), ("td alt and pad", cell("mso-padding-alt:10px 25px;padding:40px", "color:#ff0000")),
 ("td alt 4", cell("mso-padding-alt:5px 10px 15px 20px", "color:#ff0000")), ("div pad alt", '<div style="mso-padding-alt:10px 25px">Text</div><div>after</div>'), ("table pad alt", '<table cellpadding="0" cellspacing="0" style="mso-padding-alt:10px 25px"><tr><td>Text</td></tr></table>'),
 ("react", f'<p style="margin:0"><a href="http://a" style="padding:12px 20px;background:#5469d4;color:#ffffff"><span>{I(500, "mso-text-raise:18")}</span><span style="mso-text-raise:9px">Button</span><span>{I(500)}</span></a></p><div>after</div>'),
 ("react without", '<p style="margin:0"><a href="http://a" style="padding:12px 20px;background:#5469d4;color:#ffffff">Button</a></p><div>after</div>'),
], "c14")
