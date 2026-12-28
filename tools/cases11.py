"""Line heights without a unit, on every kind of element, alone and handed down."""
from probe import probe
C = '<table cellpadding="0" cellspacing="0"><tr><td width="300" style="font:16px Arial;%s">Text<br>more</td></tr></table>'
cases = [(f"p {v}", f'<p style="margin:0;line-height:{v}">Text<br>more</p>') for v in ("1", "1.2", "1.4", "1.5", "1.6", "1.75", "2", "3")]
cases += [(f"div {v}", f'<div style="line-height:{v}">Text<br>more</div>') for v in ("1.2", "1.5", "2")] + [(f"cell {v}", C % f"line-height:{v}") for v in ("1.2", "1.5", "2")]
cases += [("p 150%", '<p style="margin:0;line-height:150%">Text<br>more</p>'), ("p none", '<p style="margin:0">Text<br>more</p>'), ("div then p", '<div style="line-height:1.5"><p style="margin:0">Text<br>more</p></div>'), ("cell then p", C.replace("Text<br>more", '<p style="margin:0">Text<br>more</p>') % "line-height:1.5"),
          ("class 1.5", '<p class="l" style="margin:0">Text<br>more</p>'), ("font 16px/1.5", '<p style="margin:0;font:16px/1.5 Arial">Text<br>more</p>'), ("1.5 !important", '<p style="margin:0;line-height:1.5!important">Text<br>more</p>'), ("span 1.5", '<p style="margin:0"><span style="line-height:1.5">Text<br>more</span></p>')]
probe(cases, "c11", "<style>.l{line-height:1.5}</style>")
