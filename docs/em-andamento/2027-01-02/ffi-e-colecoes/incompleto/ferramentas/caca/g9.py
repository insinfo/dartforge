# H71: patterns: every kind of pattern against values, as irrefutable, refutable, guarded, nested; with user ==, getters that log
V={'1':'1','2':'2','-0.0':'-0.0','nan':'double.nan','1.0':'1.0','s':"'s'",'null':'null','true':'true','l0':'<int>[]','l1':'[1]','l3':'[1, 2, 3]','ln':'[null, 1]','ls':"['a', 'b']",'m0':'<String, int>{}','m1':"{'a': 1}",'m2':"{'a': null, 'b': 2}",'r2':'(1, 2)','rn':'(a: 1, b: null)','rm':"(1, a: 's')",'p':'P(1, 2)','pn':'P(null, 3)','q':'Q(1, 2)','e':'E.a','sy':'#x','ty':'int','c1':'const C(1)','c2':'C(1)','f':'top','b':'D(1)','it':'[1, 2].map((e) => e)','nest':"{'k': [P(1, [2, 3])]}"}
PT=['1','1.0','0','-0.0','double.nan',"'s'",'null','true','const C(1)','C(x: 1)','E.a','#x','int','== 1','!= 1','num _ && > 1','num _ && <= 1','num _ && >= 1 && < 3','== null','!= null','== const C(1)','var x','final x','_','int x','int? x','num x','double x','Object x','String _','dynamic x','x? && final y'.replace('x? && final y','var x?'),'int? x?','(var x)','[]','[var x]','[var x, ...]','[..., var x]','[var x, ...var y]','[...var x, var y, _]','[_, _, _]','<int>[...]','<Object?>[var x, ...]','[int? x, int y]','[var x!, _]','[1, 2 || 9, final z]','{}'.replace('{}',"{'a': _}"),"{'a': var x}","{'a': var x?}","{'a': null}","{'a': var x, 'b': var y}","<String, int>{'a': var x}","{'zz': _}","{1: _}",'()','(var x, var y)','(_, _)','(a: var x, b: var y)','(:var a, :var b)','(int x, int y)','(var x, a: var y)','(var x, :String a)','P()','P(x: var a)','P(:var x, :var y)','P(x: int a, y: int _ && > 2)','P(x: null)','P(:var x?)','Q(:var x)','P(x: 1) && Q(y: 2)','P(x: 9) || Q(y: 2)','Object(hashCode: int h)','Object(runtimeType: int)','List(length: 1)','List<int>(length: var n, first: 1)','String(length: 1)','num(isNegative: false)','Iterable(length: 2)','D(x: 1)','D d && D(x: 1)','int x && > 1','(int || String) && final x','1 || 2 || 3','null || 1','Function f','void Function() f','int Function(int) f','E e',"{'k': [P(x: 1, y: [var a, ...var r])]}",'var x as int','(var x as num) && 1','(1 as Object)','Comparable<num> x','C(x: var y) && const C(1)']
PRE="""import 'dart:async';
final b = StringBuffer(); int top(int x) => x; enum E { a, c }
class P { final Object? _x, _y; P(this._x, this._y); Object? get x { b.write('.x '); return _x; } Object? get y { b.write('.y '); return _y; } }
class Q extends P { Q(super.x, super.y); } class C { final int x; const C(this.x); }
class D { final int x; D(this.x); @override bool operator ==(Object o) { b.write('== '); return o is D && o.x == x || o == 1; } @override int get hashCode => 1; }
String s(Object? x) => x is Function ? 'fn' : x is P ? 'P' : x is C ? 'C' : x is D ? 'D' : x is Type ? 'T' : x is List ? '[${x.map(s).join(',')}]' : x is Map ? '{${x.entries.map((e) => '${s(e.key)}:${s(e.value)}').join(',')}}' : x is Record ? 'R' : x is Symbol ? 'S' : x is double ? (x.isNaN ? 'n' : '${x + 0.5}') : '$x';
"""
import re
L=[PRE]
L.append("final vals = <String, Object? Function()>{"+', '.join(f"'{k}': () => {v}" for k,v in V.items())+"};")
def names(p): 
    n=[]
    for m in re.finditer(r"(?:var|final|int\??|num|double|Object|String|dynamic|Function|\bE|\bD|Comparable<num>|\)) ([a-z])\b|:(?:var|String) ([a-z])\b|\.\.\.var ([a-z])\b",p):
        x=m[1] or m[2] or m[3]
        if x and x not in n: n.append(x)
    return n
calls=[]
for i,p in enumerate(PT):
    ns=names(p); res="'y "+' '.join('${s(%s)}'%n for n in ns)+"'"; lab=p.replace("'",'"')
    L.append(f"String a{i}(Object? o) => switch (o) {{ {p} => {res}, _ => 'n' }};")
    L.append(f"String b{i}(Object? o) {{ if (o case {p} when g()) return {res}; return 'n'; }}")
    L.append(f"String c{i}(dynamic o) {{ switch ((o, 1)) {{ case ({p}, 1): return {res}; case (_, 2): return 'x'; default: return 'n'; }} }}")
    L.append(f"String d{i}(Object? o) {{ switch ([o, o]) {{ case [0, _]: return 'z'; case [_, {p}] when !g(): return 'w'; case [_, {p}]: return {res}; }} return 'n'; }}")
    calls.append(f"r('{lab}', [a{i}, b{i}, c{i}, d{i}]);")
L.append("bool g() { b.write('g '); return true; }")
L.append("""void r(String n, List<String Function(Object?)> f) { for (final MapEntry(key: k, value: v) in vals.entries) { final o = StringBuffer(); for (final h in f) { b.clear(); String x; try { x = h(v()); } on TypeError { x = '!T'; } catch (e) { x = '!E'; } o.write(' [$b$x]'); } print('$n | $k:$o'); } }""")
L.append("void main() {\n"+'\n'.join(calls)+'\n}')
open('t/H71.dart','w').write('\n'.join(L)+'\n'); print(len(PT)*len(V))
