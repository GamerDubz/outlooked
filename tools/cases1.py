from probe import probe
box = lambda s, t="Text": f'<div style="{s}">{t}</div>'
td = lambda s, a="", t="Text": f'<table cellpadding="0" cellspacing="0" border="0"><tr><td {a} style="{s}">{t}</td></tr></table>'
probe([
 ("plain div", box("")), ("plain p", "<p>Text</p>"), ("div bg", box("background:#ff0000")), ("div bg-color", box("background-color:#ff0000")),
 ("div padding", box("background-color:#ff0000;padding:20px")), ("div border", box("border:2px solid #00ff00;padding:20px")), ("div width", box("background-color:#ff0000;width:200px")),
 ("div height", box("background-color:#ff0000;height:100px")), ("div margin", box("background-color:#ff0000;margin:30px")), ("div max-width", box("max-width:200px;background-color:#ff0000","word "*30)),
 ("div margin auto", box("width:200px;margin:0 auto;background-color:#ff0000")), ("p padding", '<p style="background-color:#ff0000;padding:20px;margin:0">Text</p>'),
 ("td padding", td("background-color:#ff0000;padding:20px")), ("td width", td("background-color:#ff0000;width:200px")), ("td width attr", td("background-color:#ff0000",'width="200"')),
 ("td height", td("background-color:#ff0000;height:80px")), ("table width css", '<table style="width:300px;background-color:#ff0000" cellpadding="0" cellspacing="0"><tr><td>Text</td></tr></table>'),
 ("table max-width", '<table width="100%" style="max-width:300px;background-color:#ff0000" cellpadding="0" cellspacing="0"><tr><td>Text</td></tr></table>'),
 ("table bgcolor", '<table width="100%" bgcolor="#ff0000"><tr><td>Text</td></tr></table>'),
 ("table align center", '<table width="300" align="center" bgcolor="#ff0000"><tr><td>Text</td></tr></table>'),
 ("table margin auto", '<table width="300" style="margin:0 auto" bgcolor="#ff0000"><tr><td>Text</td></tr></table>'),
 ("td radius", td("background-color:#ff0000;border-radius:20px;padding:20px")), ("a button", '<a href="http://x.y" style="background-color:#ff0000;color:#ffffff;padding:20px 40px;display:inline-block;text-decoration:none">Button</a>'),
 ("a border", '<a href="http://x.y" style="border:10px solid #ff0000;color:#ffffff">Button</a>'),
 ("rgba bg", box("background-color:rgba(255,0,0,.5)")), ("rgb bg", box("background-color:rgb(255,0,0)")), ("hsl bg", box("background-color:hsl(0,100%,50%)")), ("#f00 bg", box("background-color:#f00")), ("named bg", box("background-color:tomato")),
 ("#rrggbbaa", box("background-color:#ff0000ff")), ("gradient", box("background:linear-gradient(red,blue)")), ("color rgba", box("color:rgba(255,0,0,1)")), ("important color", box("color:#ff0000 !important")),
 ("color rgb", box("color:rgb(255,0,0)")), ("opacity", box("opacity:.3;color:#ff0000")), ("display none", box("display:none")), ("span display none", 'a<span style="display:none">hidden</span>b'), ("mso-hide", box("mso-hide:all")), ("visibility", box("visibility:hidden")),
 ("max-height 0", box("max-height:0;overflow:hidden")), ("font-size 0", box("font-size:0;line-height:0")), ("float", '<div><div style="float:left;width:100px">Left</div><div style="float:right;width:100px">Right</div></div>'),
 ("flex", '<div style="display:flex"><div>One</div><div>Two</div></div>'), ("inline-block", '<div style="display:inline-block;width:100px">One</div><div style="display:inline-block;width:100px">Two</div>'),
 ("position", '<div style="position:relative;left:50px">Moved</div>'), ("rem", box("font-size:2rem")), ("em", box("font-size:2em")), ("calc", box("font-size:calc(10px + 10px)")), ("var", box("color:var(--x,#ff0000)")), ("vw", box("font-size:5vw")),
], "c1")
