types=['int','int?','A<num>','A<num>?','c.Random','c.Random?','c.Rectangle<num>','c.Rectangle<num>?','(int, int)','(int, int)?','(int, {int a})?','(A<num>?, int)?','void Function()','void Function()?','int Function()?','int? Function()','int? Function()?','A<num>? Function()','A<num>? Function(int)?','A<num> Function()?','A<A<num>?>?','A<int Function()?>?','Function?','Function()?','T Function<T>(T)?','FutureOr<int>?','X?','A<X>?','dynamic','Map<String, A<num?>>?']
names=['x','_','get','on','async','sync','late']
fol={'arrow':'bool c%d<X>(Object? o) => switch (o) { %s %s => true, _ => false };','when':'bool c%d<X>(Object? o) => switch (o) { %s %s when true => true, _ => false };','colon':'bool c%d<X>(Object? o) { switch (o) { case %s %s: return true; default: return false; } }','ifcase':'bool c%d<X>(Object? o) { if (o case %s %s) return true; return false; }','rec':'bool c%d<X>(Object? o) => switch (o) { (%s %s, 1) => true, _ => false };','rec2':'bool c%d<X>(Object? o) => switch (o) { (1, %s %s) => true, _ => false };','named':'bool c%d<X>(Object? o) => switch (o) { (a: %s %s, b: 1) => true, _ => false };','list':'bool c%d<X>(Object? o) => switch (o) { [1, %s %s] => true, _ => false };','map':'bool c%d<X>(Object? o) => switch (o) { {1: %s %s} => true, _ => false };','obj':'bool c%d<X>(Object? o) => switch (o) { A(y: %s %s) => true, _ => false };','paren':'bool c%d<X>(Object? o) => switch (o) { (%s %s) => true, _ => false };','and':'bool c%d<X>(Object? o) => switch (o) { %s %s && 1 => true, _ => false };','cast':'bool c%d<X>(Object? o) => switch (o) { [%s %s as dynamic] => true, _ => false };','nullc':'bool c%d<X>(Object? o) => switch (o) { [%s %s?] => true, _ => false };','nulla':'bool c%d<X>(Object? o) => switch (o) { [%s %s!] => true, _ => false };','decl':'void c%d<X>(dynamic o) { final [%s %s] = o; }','decl2':'void c%d<X>(dynamic o) { var (%s %s, a: a) = o; }','forin':'void c%d<X>(dynamic o) { for (final (%s %s, 1 && b) in o) {} }','fin':'bool c%d<X>(Object? o) => switch (o) { final %s %s => true, _ => false };','finc':'bool c%d<X>(Object? o) { switch (o) { case final %s %s: return true; default: return false; } }','finl':'bool c%d<X>(Object? o) => switch (o) { [final %s %s, 2] || [1, final %s %s] => true, _ => false };','or':'bool c%d<X>(Object? o) => switch (o) { %s _ || 1 => true, _ => false };'}
del fol['forin']
fol['forin']='void c%d<X>(dynamic o) { for (final [%s %s, b] in o) {} }'
L=["import 'dart:async'; import 'dart:math' as c; class A<T> { Object? y; }"]; key=[None]
i=0
for f,t in fol.items():
    for ty in types:
        for n in (names if ty in ('A<num>?','(int, int)?','int? Function()?') and f in ('arrow','colon','list') else ['x','_']):
            if f=='or' and n!='_': continue
            i+=1; k=t.count('%s')
            L.append(t%((i,)+((ty,) if f=='or' else (ty,n)*(k//2)))); key.append((f,ty,n))
L.append('void main() { print(1); }')
open('pat/p.dart','w').write('\n'.join(L)+'\n')
import json; json.dump(key,open('pat/key.json','w')); print(i)
