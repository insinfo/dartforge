"""gen.py: one small program for each way a browser object enters a program and each use of it (cells/), and all of them in one for dart2js (all.dart)"""
import os,re,shutil
Q="document.querySelector('%s')"
HTML="import 'dart:html';\n"
def route(body,yes,no,wide,dyn,iface='ParentNode',imports='',top=''): return dict(body=body,yes=yes,no=no,wide=wide,dyn=dyn,iface=iface,imports=imports,top=top)
LATER="final c = Completer<Object?>(); %s return c.future;"
JS="import 'dart:js_interop';\n"
R={
'query':route("return document.querySelector('#b');",'ButtonElement','DivElement','Element','v.disabled'),
'firstNode':route("return document.querySelector('#box')!.firstChild;",'ButtonElement','Text','Node','v.disabled','ChildNode'),
'nodeList':route("var i = 0; for (final n in document.querySelector('#box')!.childNodes) { if (i++ == 2) return n; } return null;",'Comment','Text','Node','v.text','ChildNode'),
'svg':route("return document.querySelectorAll('svg')[0];",'svg.SvgSvgElement','HtmlElement','Element','v.currentScale','svg.FitToViewBox',"import 'dart:svg' as svg;\n"),
'svgInner':route("return document.querySelector('#g');",'svg.GElement','svg.SvgSvgElement','svg.SvgElement','v.id','svg.Tests',"import 'dart:svg' as svg;\n"),
'click':route("return document.querySelector('#d')!.onClick.first;",'MouseEvent','KeyboardEvent','Event','v.client','UIEvent'),
'target':route("return (await document.querySelector('#d')!.onClick.first).target;",'DivElement','ButtonElement','EventTarget','v.id','GlobalEventHandlers'),
'path':route("return (await document.querySelector('#d')!.onClick.first).path[0];",'DivElement','ButtonElement','EventTarget','v.id','GlobalEventHandlers'),
'custom':route(LATER%"document.querySelector('#d')!.addEventListener('own', (e) { if (!c.isCompleted) c.complete(e); });",'CustomEvent','MouseEvent','Event','v.detail.size','UIEvent',"import 'dart:async';\n"),
'on':route("return document.querySelector('#d')!.on['own'].first;",'CustomEvent','MouseEvent','Event','v.detail.size','UIEvent'),
'detail':route("return ((await document.querySelector('#d')!.on['own'].first) as CustomEvent).detail;",'Blob','File','Object','v.size','List<Object?>'),
'message':route("return (await window.onMessage.first).data;",'Blob','File','Object','v.size','List<Object?>'),
'external':route("return nativeButton;",'ButtonElement','DivElement','Element','v.disabled','ParentNode',JS,"@JS('native.button')\nexternal JSAny? get nativeButton;\n"),
'externalObject':route("return nativeObject;",'ButtonElement','DivElement','Element','v.disabled','ParentNode',JS,"@JS('native.button')\nexternal JSObject? get nativeObject;\n"),
'externalList':route("return nativeList;",'List','NodeList','Object','v.length','List<Object?>',JS,"@JS('native.rects')\nexternal JSObject? get nativeList;\n"),
'externalTouch':route("return nativeRange;",'Range','Node','Object','v.startOffset','List<Object?>',JS,"@JS('native.range')\nexternal JSAny? get nativeRange;\n"),
'getProperty':route("return js_util.getProperty<Object?>(js_util.getProperty<Object>(window, 'native'), 'button');",'ButtonElement','DivElement','Element','v.disabled','ParentNode',"import 'dart:js_util' as js_util;\n"),
'dartJs':route("return (js.context['native'] as js.JsObject)['button'];",'ButtonElement','DivElement','Element','v.disabled','ParentNode',"import 'dart:js' as js;\n"),
'otherWindow':route("return otherButton;",'ButtonElement','DivElement','Element','v.disabled','ParentNode',JS,"@JS('native.other')\nexternal JSAny? get otherButton;\n"),
'otherEvent':route("return otherEvent;",'MouseEvent','KeyboardEvent','Event','v.button','UIEvent',JS,"@JS('native.otherEvent')\nexternal JSAny? get otherEvent;\n"),
'context':route("return (document.querySelector('#c') as CanvasElement).getContext('2d');",'CanvasRenderingContext2D','CanvasGradient','Object','v.lineWidth','List<Object?>'),
'context2D':route("return (document.querySelector('#c') as CanvasElement).context2D;",'CanvasRenderingContext2D','CanvasGradient','Object','v.lineWidth','List<Object?>'),
'created':route("return Element.tag('button');",'ButtonElement','DivElement','Element','v.disabled'),
'constructed':route("return DivElement();",'DivElement','ButtonElement','Element','v.id'),
'sheet':route("return (document.querySelector('#st') as StyleElement).sheet;",'CssStyleSheet','NodeList','StyleSheet','v.cssRules.length','List<Object?>'),
'rule':route("final dynamic s = document.querySelector('#st'); return s.sheet.cssRules[0];",'CssStyleRule','CssImportRule','CssRule','v.selectorText','List<Object?>'),
'computed':route("return document.querySelector('#d')!.getComputedStyle();",'CssStyleDeclaration','CssRule','Object','v.display','CssStyleDeclarationBase'),
'rects':route("return document.querySelector('#box')!.getClientRects();",'List','NodeList','Object','v.length','List<Object?>'),
'rect':route("return document.querySelector('#box')!.getClientRects()[0];",'Rectangle','Node','Object','v.left is num','Rectangle<num>'),
'window':route("return window;",'Window','Node','EventTarget','v.closed','WindowBase'),
'document':route("return document;",'HtmlDocument','XmlDocument','Document','v.title'),
'fragment':route("return document.createDocumentFragment();",'DocumentFragment','Element','Node','v.children.length'),
'fetch':route("return window.fetch('frame.html');",'Body','Blob','Object','v.bodyUsed','List<Object?>'),
'mutation':route(LATER%"final d = document.querySelector('#d')!; MutationObserver((records, _) { if (!c.isCompleted) c.complete(records[0]); }).observe(d, childList: true); d.append(Text('a'));",'MutationRecord','Event','Object','v.type','List<Object?>',"import 'dart:async';\n"),
'addedNode':route(LATER%"final d = document.querySelector('#d')!; MutationObserver((records, _) { if (!c.isCompleted) c.complete((records[0] as MutationRecord).addedNodes![0]); }).observe(d, childList: true); d.append(Text('a'));",'Text','Comment','Node','v.wholeText','ChildNode',"import 'dart:async';\n"),
'reader':route("final r = FileReader()..readAsArrayBuffer(Blob(['ab'])); await r.onLoadEnd.first; return r.result;",'TypedData','Node','Object','v.length','List<Object?>',"import 'dart:typed_data';\n"),
'selection':route("return window.getSelection();",'Selection','Range','Object','v.rangeCount','List<Object?>'),
'navigator':route("return window.navigator;",'Navigator','Node','Object','v.onLine','NavigatorID'),
'files':route("return (document.querySelector('#i') as InputElement).files;",'FileList','NodeList','Object','v.length','List<File>'),
'options':route("return (document.querySelector('#sel') as SelectElement).options[0];",'OptionElement','DivElement','Element','v.value'),
'cells':route("final dynamic t = document.querySelector('#t'); return t.rows[0].cells[0];",'TableCellElement','TableRowElement','Element','v.colSpan'),
'attributes':route("final dynamic b = document.querySelector('#b'); return b.attributes;",'Map','List','Object',"v['id']",'Map<String, String>'),
'byId':route("return document.getElementById('b');",'ButtonElement','DivElement','Element','v.disabled'),
'active':route("return document.body!.children.first;",'DivElement','ButtonElement','Element','v.id'),
'parent':route("return document.querySelector('#g')!.parentNode;",'svg.SvgSvgElement','HtmlElement','Node','v.currentScale','svg.FitToViewBox',"import 'dart:svg' as svg;\n"),
'track':route("return Event.eventType('CustomEvent', 'x');",'CustomEvent','MouseEvent','Event','v.type','UIEvent'),
'imageData':route("final dynamic c = (document.querySelector('#c') as CanvasElement).getContext('2d'); return c.getImageData(0, 0, 1, 1);",'ImageData','Node','Object','v.width','List<Object?>'),
'messageImage':route("final dynamic e = await window.onMessage.first; return e.data;",'Blob','File','Object','v.type','List<Object?>'),
'formData':route("return FormData()..append('a', 'b');",'FormData','Node','Object',"v.has('a')",'List<Object?>'),
'promise':route("return window.caches;",'CacheStorage','Node','Object',"v.has is Function",'List<Object?>'),
'callbackArgument':route(LATER%"document.querySelector('#d')!.addEventListener('click', (Event e) { if (!c.isCompleted) c.complete(e.currentTarget); });",'DivElement','ButtonElement','EventTarget','v.id','GlobalEventHandlers',"import 'dart:async';\n"),
'animationFrame':route("final h = await window.animationFrame; return h is num ? document.scrollingElement : null;",'HtmlHtmlElement','DivElement','Element','v.tagName'),
'implementation':route("return document.implementation;",'DomImplementation','Node','Object','v.hasFeature()','List<Object?>'),
'performance':route("return window.performance;",'Performance','Node','Object','v.timeOrigin is num','EventTarget'),
'storage':route("return window.localStorage;",'Map','Node','Object','v.length','Map<String, String>'),
}
U={
'is':"print('${x is YES} ${x is NO} ${x is WIDE}');",
'as':"try { final v = x as YES; print(identical(v, x)); } on TypeError { print('TypeError'); }\n  try { final v = x as NO; print(identical(v, x)); } on TypeError { print('TypeError'); }",
'switch':"print(switch (x) { NO() => 'no', YES() => 'yes', WIDE() => 'wide', _ => 'none' });",
'dynamic':"final dynamic v = x;\n  print('${DYN}');",
'missing':"final dynamic v = x;\n  try { print(v.zzzNone(1)); } on NoSuchMethodError { print('NoSuchMethodError'); }",
'type':"print('${x.runtimeType}');",
'typeEqual':"print('${x.runtimeType == document.querySelector('#sel').runtimeType} ${x.runtimeType == (await get()).runtimeType}');",
'typeLiteral':"print('${x.runtimeType == YES} ${x.runtimeType == NO}');",
'text':"print('$x'); print(x.toString()); print([x]);",
'error':"try { print(x as int); } catch (e) { print(e); }",
'identity':"final y = x; print('${x == y} ${x.hashCode == y.hashCode} ${{x, y}.length} ${{x: 1}[y]} ${identical(x, y)} ${x == document.querySelector('#sel')}');",
'list':"final l = <Object?>[x, null]; print('${l.whereType<YES>().length} ${l.whereType<NO>().length} ${l.contains(x)} ${l.indexOf(x)}');",
'interface':"print('${x is IFACE}');",
'generic':"bool t<T>(Object? o) => o is T; print('${t<YES>(x)} ${t<NO>(x)} ${t<WIDE>(x)} ${t<IFACE>(x)}');",
'iterate':"if (x is Iterable) { print('${x.length} ${x.isEmpty}'); } else { print('no'); }",
'here':"print(x != null);",
}
def cell(r,u):
    t=U[u]
    for k in ('YES','NO','WIDE','DYN','IFACE'): t=t.replace({'DYN':'${DYN}'}.get(k,k) if False else k,R[r][k.lower()])
    return t
own=lambda r,u: re.sub(r'\bget\(\)','get_'+r+'()',cell(r,u))
here=os.path.dirname(os.path.abspath(__file__)); shutil.rmtree(here+'/cells',ignore_errors=True); os.mkdir(here+'/cells')
IGN='// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check, unused_import\n'
names=[]
for r in R:
    for u in U:
        n=f'{r}_{u}'; names.append(n)
        open(f'{here}/cells/{n}.dart','w').write(f"""{IGN}{HTML}{R[r]['imports']}
{R[r]['top']}
Future<Object?> get() async {{
  {R[r]['body']}
}}

Future<void> main() async {{
  final Object? x = await get();
  {cell(r,u)}
  print('END');
}}
""")
open(here+'/names.txt','w').write('\n'.join(names)+'\n')
imports=sorted({l for r in R for l in R[r]['imports'].splitlines() if l}); tops=[R[r]['top'] for r in R if R[r]['top']]
b=IGN+HTML+'\n'.join(imports)+"\n\n"+'\n'.join(tops)
for r in R:
    b+=f"\nFuture<Object?> get_{r}() async {{\n  {R[r]['body']}\n}}\n"
    for u in U: b+=f"\nFuture<void> do_{r}_{u}() async {{\n  final Object? x = await get_{r}();\n  {own(r,u)}\n}}\n"
b+="\nFuture<void> main() async {\n"+''.join(f"  print('## {n}');\n  try {{ await do_{n}(); }} catch (e) {{ print('throws $e'); }}\n" for n in names)+"  print('END');\n}\n"
open(here+'/all.dart','w').write(b); print(len(names))
