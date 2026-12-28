from probe import probe
box = lambda s, t="Text": f'<div style="{s}">{t}</div>'
T=lambda inner,a='',s='': f'<table cellpadding="0" cellspacing="0" border="0" {a} style="{s}">{inner}</table>'
head='''<style>
.c1{color:#ff0000} #i1{color:#ff0000} .a .b{color:#ff0000} .a2>.b2{color:#ff0000} [data-x]{color:#ff0000} a[href]{color:#00aa00} .f:first-child{color:#ff0000} .m1.m2{color:#ff0000} div.t1{color:#ff0000}
.n+.n2{color:#ff0000} .q,.r{color:#ff0000} td.td1{color:#ff0000} *.st{color:#ff0000} .imp{color:#ff0000 !important} p.sp{color:#ff0000}.sp{color:#0000ff}
@media screen{.md{color:#ff0000}} @media only screen and (max-width:600px){.md2{color:#ff0000}} @media all{.md3{color:#ff0000}} .after{color:#ff0000}
.tbl td{color:#ff0000} table.t2{color:#ff0000} .par{color:#ff0000;font-size:24px} u+.gm{color:#ff0000} .h:hover{color:#ff0000} .ov{color:#ff0000} .ov{color:#0000ff}
@supports (display:grid){.sup{color:#ff0000}} .last{color:#ff0000}
</style>'''
probe([
 ("class", '<div class="c1">Text</div>'),("id", '<div id="i1">Text</div>'),("descendant", '<div class="a"><span class="b">Text</span></div>'),("child", '<div class="a2"><span class="b2">Text</span></div>'),("attr", '<div data-x="1">Text</div>'),("a[href]", '<a href="http://a.b">Text</a>'),
 ("first-child", '<div><span class="f">Text</span></div>'),("two classes sel", '<div class="m1 m2">Text</div>'),("two class attr", '<div class="zz c1">Text</div>'),("tag.class", '<div class="t1">Text</div>'),("sibling", '<span class="n">A</span><span class="n2">Text</span>'),("list", '<div class="r">Text</div>'),
 ("*.st", '<div class="st">Text</div>'),("important over inline", '<div class="imp" style="color:#0000ff">Text</div>'),("specificity", '<p class="sp">Text</p>'),("media screen", '<div class="md">Text</div>'),("media max", '<div class="md2">Text</div>'),("media all", '<div class="md3">Text</div>'),("rule after media", '<div class="after">Text</div>'),
 ("tbl td", T('<tr><td>Text</td></tr>','class="tbl"')),("table color inherit", T('<tr><td>Text</td></tr>','class="t2"')),("div>td inherit", '<div class="par">'+T('<tr><td>Text</td></tr>')+'</div>'),("table style font inherit", T('<tr><td>Text</td></tr>','','font:24px Georgia;color:#ff0000')),
 ("tr style inherit", T('<tr style="font:24px Georgia;color:#ff0000"><td>Text</td></tr>')),("td style p", T('<tr><td style="font:24px Georgia;color:#ff0000"><p>Text</p></td></tr>')),("td style table", T('<tr><td style="font:24px Georgia;color:#ff0000">'+T('<tr><td>Text</td></tr>')+'</td></tr>')),
 ("u+", '<u></u><div class="gm">Text</div>'),("hover", '<div class="h">Text</div>'),("override", '<div class="ov">Text</div>'),("supports", '<div class="sup">Text</div>'),("after supports", '<div class="last">Text</div>'),
 ("h1", "<h1>Head</h1>"),("h2", "<h2>Head</h2>"),("h3", "<h3>Head</h3>"),("h4","<h4>Head</h4>"),("p p", "<p>One</p><p>Two</p>"),("ul", "<ul><li>One</li><li>Two</li></ul>"),("ol", "<ol><li>One</li><li>Two</li></ol>"),("ul no pad", '<ul style="margin:0;padding:0"><li>One</li></ul>'),("ul list none", '<ul style="list-style:none"><li>One</li></ul>'),("li margin", '<ul><li style="margin:0 0 20px 0">One</li><li>Two</li></ul>'),
 ("hr", "<hr>"),("hr css", '<hr style="border:0;border-top:3px solid #ff0000">'),("br", "a<br>b"),("blockquote", "<blockquote>Quote</blockquote>"),("pre", "<pre>a  b\nc</pre>"),("center", "<center>Mid</center>"),("text-align", box("text-align:center")),("small", "<small>s</small><big>b</big><sup>p</sup>"),
], "c3", head)
