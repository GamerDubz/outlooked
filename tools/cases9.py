"""What --fix relies on: a value that Word reads, before one that only browsers read, stays."""
from probe import probe, image
T = '<table cellpadding="0" cellspacing="0" border="0"><tr><td width="300" style="%s">Text<br>more</td></tr></table>'
I = image("a.png") if __import__("os").path.exists(image("a.png")) else ""
probe([
 ("lh unitless", '<p style="margin:0;line-height:2">Text<br>more</p>'), ("lh % then unitless", '<p style="margin:0;line-height:200%;line-height:2">Text<br>more</p>'), ("lh %", '<p style="margin:0;line-height:200%">Text<br>more</p>'),
 ("lh class % then unitless", '<p class="lh" style="margin:0">Text<br>more</p>'), ("lh cell % then unitless", T % "font:16px Arial;line-height:200%;line-height:2"),
 ("colour then rgba", '<p style="margin:0;color:#ff0000;color:rgba(0,170,0,1)">Text</p>'), ("colour then hsl", '<p style="margin:0;color:#ff0000;color:hsl(120,100%,30%)">Text</p>'), ("colour then #8", '<p style="margin:0;color:#ff0000;color:#00aa00ff">Text</p>'), ("colour then var", '<p style="margin:0;color:#ff0000;color:var(--x)">Text</p>'),
 ("back then rgba", '<p style="margin:0;background-color:#ff0000;background-color:rgba(0,170,0,1)">Text</p>'), ("back then gradient", '<p style="margin:0;background-color:#ff0000;background:linear-gradient(#00aa00,#00aa00)">Text</p>'), ("back then gradient image", '<p style="margin:0;background-color:#ff0000;background-image:linear-gradient(#00aa00,#00aa00)">Text</p>'),
 ("size then rem", '<p style="margin:0;font-size:24px;font-size:1.5rem">Text</p>'), ("size then calc", '<p style="margin:0;font-size:24px;font-size:calc(20px + 4px)">Text</p>'), ("margin then rem", '<p style="margin:0">a</p><p style="margin:32px 0 0 0;margin:2rem 0 0 0">Text</p>'),
 ("cell pad then rem", T % "font:16px Arial;padding:20px;padding:1.25rem"), ("cell width then calc", T % "font:16px Arial;width:200px;width:calc(100px + 100px)"),
 ("a colour then inherit", '<p style="margin:0;color:#ff0000"><a href="http://a" style="color:#ff0000;color:inherit">Link</a></p>'), ("a inherit then colour", '<p style="margin:0;color:#ff0000"><a href="http://a" style="color:inherit;color:#ff0000">Link</a></p>'),
], "c9", '<style>.lh{line-height:200%;line-height:2}</style>')
