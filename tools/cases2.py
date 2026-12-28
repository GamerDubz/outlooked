from probe import probe
from probe import image
I=image("i.png")
im=lambda a: f'<img src="{I}" {a}>'
T=lambda inner,a='',s='': f'<table cellpadding="0" cellspacing="0" border="0" {a} style="{s}">{inner}</table>'
probe([
 ("img none", im("")),("img no dpi", f'<img src="{image("n.png")}">'),("img 192dpi", f'<img src="{image("h.png")}">'),
 ("img width attr", im('width="100"')),("img height attr", im('height="50"')),("img css width", im('style="width:100px"')),("img css width+height", im('style="width:100px;height:100px"')),
 ("img css width auto h", im('style="width:100px;height:auto"')),("img attr 400 css 100", im('width="400" style="width:100px"')),("img max-width", im('style="max-width:100px"')),("img 100% attr", im('width="100%"')),("img 100% css", im('style="width:100%"')),
 ("img attr200 css100%", im('width="200" style="width:100%;height:auto"')),("img 1200 attr in td300", T(f'<tr><td width="300">{im("width=600")}</td></tr>','width="300"')),("img 100% in td300", T(f'<tr><td width="300">{im("width=100%")}</td></tr>','width="300"')),
 ("img border", im('width="100" border="5"')),("img css border", im('width="100" style="border:5px solid #ff0000"')),("img padding", 'a'+im('width="100" style="padding:20px"')+'b'),("img margin", 'a'+im('width="100" style="margin:20px"')+'b'),("img block", 'a'+im('width="100" style="display:block"')+'b'),
 ("img align left", im('width="100" align="left"')+'text beside'),("img float", im('width="100" style="float:left"')+'text beside'),("img missing", '<img src="none.png" width="100" height="40" alt="Alt text" style="color:#ff0000;font-size:20px">'),
 ("td bg image", T(f'<tr><td style="background-image:url({I});height:50px" width="200">x</td></tr>')),("td background attr", T(f'<tr><td background="{I}" width="200" height="50">x</td></tr>')),("div bg image", f'<div style="background:url({I}) #00ff00">x</div>'),("div bg image after", f'<div style="background:#00ff00 url({I})">x</div>'),
 ("svg", '<svg width="50" height="50"><rect width="50" height="50" fill="#ff0000"/></svg>'),("button el", '<button style="background:#ff0000;padding:10px">Press</button>'),("input", '<input type="text" value="typed">'),("select", '<select><option>One</option><option>Two</option></select>'),
 ("video", '<video src="a.mp4" poster="x.png">Fallback</video>'),("mso if", 'a<!--[if mso]>MSO<![endif]-->b'),("mso gte 9", '<!--[if gte mso 9]>NINE<![endif]-->'),("mso 16", '<!--[if mso 16]>SIXTEEN<![endif]-->'),("mso lte 15", '<!--[if lte mso 15]>OLD<![endif]-->'),("mso | IE", '<!--[if mso | IE]>OR<![endif]-->'),("(gte mso 9)|(IE)", '<!--[if (gte mso 9)|(IE)]>PAR<![endif]-->'),
 ("not mso", '<!--[if !mso]><!-->NOT<!--<![endif]-->'),("not mso plain", '<!--[if !mso]>NOT2<![endif]-->'),("IE", '<!--[if IE]>IE<![endif]-->'),("mso 12", '<!--[if mso 12]>TWELVE<![endif]-->'),("not mso downlevel", '<![if !mso]>DL<![endif]>'),("mso and", '<!--[if (mso)&(gte mso 15)]>AND<![endif]-->'),
 ("vml rect", '<!--[if mso]><v:roundrect xmlns:v="urn:schemas-microsoft-com:vml" href="http://a.b" style="height:40px;v-text-anchor:middle;width:200px;" arcsize="10%" stroke="f" fillcolor="#d62828"><w:anchorlock/><center style="color:#ffffff;font-family:sans-serif;font-size:16px;font-weight:bold;">Button</center></v:roundrect><![endif]-->'),
 ("hidden attr", '<div hidden>hid</div>'),("noscript", '<noscript>nos</noscript>'),("details", '<details><summary>Sum</summary>Body</details>'),("section", '<section style="background-color:#ff0000">sec</section>'),
], "c2")
