"""Ways round what cases12 showed: fractions as line height, and a gap between columns."""
from probe import probe
def lh(css): return f'<p style="margin:0;{css}">Text<br>more</p>'
def cols(a, gap, b): return f'<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr><td {a} valign="top" style="background:#eeeeee">one</td>{gap}<td {b} valign="top" style="background:#dddddd">three</td></tr></table>'
half = 'width="50%"'
probe([
 ("1.5 then alt", lh("line-height:1.5;mso-line-height-alt:150%")), ("alt then 1.5", lh("mso-line-height-alt:150%;line-height:1.5")), ("1.5 then alt px", lh("line-height:1.5;mso-line-height-alt:24px")), ("alt alone", lh("mso-line-height-alt:150%")),
 ("1.5 then 150%", lh("line-height:1.5;line-height:150%")), ("1.5 alt cell", '<table cellpadding="0" cellspacing="0"><tr><td style="line-height:1.5;mso-line-height-alt:150%">Text<br>more</td></tr></table>'), ("class with alt", '<p class="q" style="margin:0">Text<br>more</p>'), ("div alt, p in it", '<div style="line-height:1.5;mso-line-height-alt:150%"><p style="margin:0">Text<br>more</p></div>'),
 ("gap css width", cols(half, '<td style="width:16px;font-size:0">&nbsp;</td>', half)), ("gap image-free pad", cols(half, '<td width="16" style="padding:0 0 0 16px;font-size:0">&nbsp;</td>', half)), ("gap, no widths", cols("", '<td width="16" style="font-size:0">&nbsp;</td>', "")), ("gap 48%", cols('width="48%"', '<td width="4%" style="font-size:0">&nbsp;</td>', 'width="48%"')),
], "c13", "<style>.q{line-height:1.5;mso-line-height-alt:150%}</style>")
