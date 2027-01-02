"""gen2.py: more ways into the program (gen.py has the uses), to cells2/ and names2.txt"""
import os,re
here=os.path.dirname(os.path.abspath(__file__)); src=open(here+'/gen.py').read(); ns={'__file__':here+'/gen.py'}
exec(src[:src.index("own=lambda")]+src[src.index("IGN="):src.index("names=[]")],ns); route,U,cell,IGN,HTML,LATER=ns['route'],ns['U'],ns['cell'],ns['IGN'],ns['HTML'],ns['LATER']
A="import 'dart:async';\n"; O='List<Object?>'
R={
'exception':route("try { document.querySelector('##'); } catch (e) { return e; } return null;",'DomException','Node','Object','v.name',O),
'exceptionLater':route("try { await window.caches!.match('x:'); } catch (e) { return e; } try { await window.fetch('x://y'); } catch (e) { return e; } return null;",'DomException','Error','Object','v is Object',O),
'exceptionPromise':route("try { await (window.navigator.permissions!.query({'name': 'nothing'})); } catch (e) { return e; } return null;",'DomException','Node','Object','v is Object',O),
'permission':route("return window.navigator.permissions!.query({'name': 'geolocation'});",'PermissionStatus','Node','EventTarget','v.state is String',O),
'animation':route("return document.querySelector('#d')!.animate([{'opacity': 0}, {'opacity': 1}], 100);",'Animation','Node','EventTarget','v.playState is String',O),
'effect':route("final dynamic a = document.querySelector('#d')!.animate([{'opacity': 0}, {'opacity': 1}], 100); return a.effect;",'AnimationEffectReadOnly','Node','Object','v is Object',O),
'viewBox':route("return (document.querySelector('svg') as svg.SvgSvgElement).viewBox!.baseVal;",'svg.Rect','Rectangle','Object','v.width',O,"import 'dart:svg' as svg;\n"),
'svgLength':route("return (document.querySelector('svg') as svg.SvgSvgElement).width!.baseVal;",'svg.Length','svg.Number','Object','v.valueAsString is String',O,"import 'dart:svg' as svg;\n"),
'svgPoints':route("final p = svg.PolygonElement()..setAttribute('points', '1,2 3,4'); return p.points;",'svg.PointList','List','Object','v.numberOfItems',O,"import 'dart:svg' as svg;\n"),
'svgPoint':route("final p = svg.PolygonElement()..setAttribute('points', '1,2 3,4'); return p.points!.getItem(0);",'svg.Point','Point','Object','v.x','Point<num>',"import 'dart:svg' as svg;\n"),
'gain':route("return audio.AudioContext().createGain();",'audio.GainNode','audio.AnalyserNode','audio.AudioNode','v.gain.value','audio.AudioScheduledSourceNode',"import 'dart:web_audio' as audio;\n"),
'audioParam':route("final dynamic g = audio.AudioContext().createGain(); return g.gain;",'audio.AudioParam','audio.AudioNode','Object','v.value',O,"import 'dart:web_audio' as audio;\n"),
'audioTarget':route("return audio.AudioContext().destination;",'audio.AudioDestinationNode','audio.GainNode','audio.AudioNode','v.maxChannelCount is int','EventTarget',"import 'dart:web_audio' as audio;\n"),
'database':route("return window.indexedDB!.open('adv');",'idb.Database','Node','EventTarget','v.name',O,"import 'dart:indexed_db' as idb;\n"),
'store':route("final db = await window.indexedDB!.open('adv2', version: 1, onUpgradeNeeded: (e) { ((e.target as idb.Request).result as idb.Database).createObjectStore('s'); }); final dynamic t = db.transaction('s', 'readonly'); return t.objectStore('s');",'idb.ObjectStore','idb.Index','Object','v.name',O,"import 'dart:indexed_db' as idb;\n"),
'keyEvent':route("final f = document.querySelector('#d')!.on['keydown'].first; document.querySelector('#d')!.dispatchEvent(KeyboardEvent('keydown')); return f;",'KeyboardEvent','MouseEvent','Event','v.keyCode','UIEvent'),
'wheel':route("final f = document.querySelector('#d')!.on['wheel'].first; document.querySelector('#d')!.dispatchEvent(WheelEvent('wheel', deltaY: 3)); return f;",'WheelEvent','KeyboardEvent','Event','v.deltaY','MouseEvent'),
'request':route("return HttpRequest.request('frame.html');",'HttpRequest','Node','EventTarget','v.status','HttpRequestEventTarget'),
'progress':route("final r = HttpRequest()..open('GET', 'frame.html'); final f = r.on['loadend'].first; r.send(); return f;",'ProgressEvent','MouseEvent','Event','v.loaded is int','UIEvent'),
'requestTarget':route("final r = HttpRequest()..open('GET', 'frame.html'); final f = r.on['loadend'].first; r.send(); return (await f).target;",'HttpRequest','Node','EventTarget','v.status','HttpRequestEventTarget'),
'location':route("return window.location;",'Location','Node','LocationBase','v.pathname is String',O),
'history':route("return window.history;",'History','Node','HistoryBase','v.length is int',O),
'historyState':route("window.history.replaceState({'a': 1}, '', null); return window.history.state;",'Map','Node','Object',"v['a']",'Map<Object?, Object?>'),
'screen':route("return window.screen;",'Screen','Node','Object','v.width is int',O),
'crypto':route("return window.crypto;",'Crypto','Node','Object','v.subtle != null',O),
'entries':route("return window.performance.getEntries()[0];",'PerformanceNavigationTiming','PerformanceMark','PerformanceEntry','v.entryType','PerformanceResourceTiming'),
'textTrack':route("return (document.createElement('video') as VideoElement).addTextTrack('subtitles');",'TextTrack','Node','EventTarget','v.kind',O),
'cue':route("final t = (document.createElement('video') as VideoElement).addTextTrack('subtitles')..mode = 'hidden'; t.addCue(VttCue(0, 1, 'a')); return t.cues![0];",'VttCue','Node','TextTrackCue','v.text','EventTarget'),
'cues':route("final t = (document.createElement('video') as VideoElement).addTextTrack('subtitles')..mode = 'hidden'; t.addCue(VttCue(0, 1, 'a')); return t.cues;",'TextTrackCueList','NodeList','Object','v.length',O),
'range':route("return document.createRange();",'Range','Node','Object','v.collapsed',O),
'style':route("return document.querySelector('#d')!.style;",'CssStyleDeclaration','CssRule','Object','v.cssText is String','CssStyleDeclarationBase'),
'classes':route("return document.querySelector('#d')!.classes;",'CssClassSet','List','Set<String>','v.length','Iterable<String>'),
'dataset':route("return document.querySelector('#d')!.dataset;",'Map','List','Object','v.length','Map<String, String>'),
'validity':route("return (document.querySelector('#i') as InputElement).validity;",'ValidityState','Node','Object','v.valid is bool',O),
'template':route("return (document.createElement('template') as TemplateElement).content;",'DocumentFragment','Element','Node','v.childNodes.length','NonElementParentNode'),
'channel':route("return MessageChannel().port1;",'MessagePort','Node','EventTarget','v is Object',O),
'dynamicWindow':route("final dynamic w = window; return w.document.body.firstElementChild;",'DivElement','ButtonElement','Element','v.id'),
'jsifyEvent':route("final f = document.querySelector('#d')!.on['x'].first; document.querySelector('#d')!.dispatchEvent(CustomEvent('x', detail: [1])); return ((await f) as dynamic).detail;",'List','Node','Object','v.length',O),
'jsifyObject':route("final f = document.querySelector('#d')!.on['x'].first; final b = document.querySelector('#b'); document.querySelector('#d')!.dispatchEvent(CustomEvent('x', detail: b)); return ((await f) as dynamic).detail;",'ButtonElement','DivElement','Element','v.disabled'),
}
os.makedirs(here+'/cells2',exist_ok=True); names=[]
for r in R:
    for u in U:
        n=f'{r}_{u}'; names.append(n); f=f'{here}/cells2/{n}.dart'; imports=R[r]['imports']
        text=f"{IGN}{HTML}{imports}\n{R[r]['top']}\nFuture<Object?> get() async {{\n  {R[r]['body']}\n}}\n\nFuture<void> main() async {{\n  final Object? x = await get();\n  CELL\n  print('END');\n}}\n"
        old=dict(ns['R']); ns['R'][r]=R[r]; text=text.replace('CELL',cell(r,u)); ns['R'].clear(); ns['R'].update(old)
        if not os.path.exists(f) or open(f).read()!=text: open(f,'w').write(text)
open(here+'/names2.txt','w').write('\n'.join(names)+'\n'); print(len(names))
