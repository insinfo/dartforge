"""make.py: v2/v-NAME.js, the program catch.dart (-O2) of the laboratory with the limit of dart2js, each with ONE thing changed; `base` is ours unchanged and `dart2js` the official one."""
import os
D = os.path.dirname(os.path.abspath(__file__)); o, d = open(D + '/m2/catch-ours.js').read(), open(D + '/m2/catch-dart2js.js').read(); import re
def rep(s, a, b, n=1): assert s.count(a) == n, (a, s.count(a)); return s.replace(a, b)
o = rep(o, 'Q=function(e,t,n=2e3){', 'Q=function(e,t,n=2e3){if(!ONLY.includes(e))return;'); d = re.sub(r'(?m)^(w\(a,b,c\)\{)', r'\1if(!ONLY.includes(a))return;', d); assert 'ONLY' in d
C = 'if(super(),this.name=``,e??=new ho.a(`Throw of null.`),this[$r]=e,typeof e==`object`&&e&&e[ei]==null)try{e[ei]=this}catch{}'; assert o.count(C) == 1
late = lambda s: rep(s, ',ai=new Map,', ',ai=(ri.prototype.name=``,new Map),')
named = lambda s: s.replace('[$r]', '.$thrown').replace('[ei]', '.$jsError')
V = {'base': o, 'dart2js': d,
  'nolink': rep(o, C, 'super(),this.name=``,e??=new ho.a(`Throw of null.`),this[$r]=e;'),
  'notry': rep(o, C, 'super(),this.name=``,e??=new ho.a(`Throw of null.`),this[$r]=e,typeof e==`object`&&e&&e[ei]==null&&(e[ei]=this);'),
  'protoname': late(rep(o, C, C.replace('this.name=``,', ''))),
  'site': rep(o, 'bc=function(e){e>=0&&P(new Ha.a(`no element`)),Ec+=1}', 'bc=function(e){if(e>=0)throw new ri(new Ha.a(`no element`));Ec+=1}'),
  'unwrap': rep(o, 'N=function(e){if(e!=null){', 'N=function(e){if(e instanceof ri)return e[$r];if(e!=null){'),
  'named': named(o), 'all': late(named(rep(rep(o, C, C.replace('this.name=``,', '')), 'N=function(e){if(e!=null){', 'N=function(e){if(e instanceof ri)return e[$r];if(e!=null){')))}
head = '' if 'globalThis.self' in o[:80] else 'globalThis.self ??= globalThis;\n'
for n, s in V.items(): open(f'{D}/v2/v-{n}.js', 'w').write(head + 'globalThis.ONLY = ["dart_exception", "dart_error", "js_error", "js_type_error"];\n' + s)
print(len(V))
