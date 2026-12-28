from probe import probe
A='<a href="http://a" %s>Link</a>'
probe([
 ("a inherit", '<p style="color:#ff0000">x '+A%'style="color:inherit"'+'</p>'),("a inherit plain", '<p style="color:#ff0000">'+A%'style="color:inherit;text-decoration:none"'+'</p>'),("a inherit important", '<p style="color:#ff0000">'+A%'style="color:inherit!important"'+'</p>'),
 ("anchor inherit", '<p style="color:#ff0000"><a style="color:inherit">L</a></p>'),("span inherit", '<div style="color:#ff0000"><p style="color:#00aa00"><span style="color:inherit">L</span></p></div>'),
 (".k:link", '<p>'+A%'class="k"'+'</p>'),("a.m:link", '<p>'+A%'class="m"'+'</p>'),("a.v:visited", '<p>'+A%'class="v"'+'</p>'),(".q a:link", '<div class="q">'+A%''+'</div>'),
 ("border 6", '<div style="border:6px solid #ff0000">Text</div>'),("border 12", '<div style="border:12px solid #ff0000">Text</div>'),("border-left 20", '<div style="border-left:20px solid #ff0000">Text</div>'),
 ("fs 0", '<div style="font-size:0">Text</div><div>after</div>'),("transparent in colour", '<div style="background:#ff0000"><div style="background:transparent">Text</div></div>'),("hr", '<div>a</div><hr><div>b</div>'),
], "c8", '<style>.k:link{color:#00aa00} a.m:link{color:#00aa00} a.v:visited{color:#00aa00} .q a:link{color:#00aa00}</style>')
