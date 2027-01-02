# H41..H44: every way out of a try, through one or two `finally`, in every loop, in the four kinds of function
import itertools,random
random.seed(41)
LOOPS={'for':'inner: for (var k = 0; k < 3; k++) {','while':'var k = -1; inner: while (++k < 3) {','do':'var k = -1; inner: do { k++;','in':'inner: for (final k in const [0, 1, 2]) {','sw':'inner: for (var k = 0; k < 3; k++) { switch (k) { case 0: l.a("s0"); continue two; two: case 2: l.a("s2"); default: l.a("sd"); }','fn':'inner: for (var k = 0, h = () => k; k < 3; k++) { l.a("h${h()}"); final q = () => k * 10; l.q.add(q);'}
ENDS={'do':'} while (k < 2);'}
EX={'none':'','break':'break;','cont':'continue;','breako':'break outer;','conto':'continue outer;','ret':'RET','throw':"throw 'E$i$k';",'rethrow':'rethrow;','lbl':'break block;'}
def ex(e,c,gen): 
    if e=='none': return ''
    s=EX[e].replace('RET',"return;" if gen else "return l.a('r$i$k');")
    return f'if ({c}) {{ {s} }}'
def fn(n,kind,loop,shape,e1,loc,e2,aw):
    gen=kind.endswith('*'); W={'sync':'','async':'await null;','async2':'await l.w(k);','sync*':"yield 'y$i$k';",'async*':"yield 'y$i$k';"}[kind if not(kind=='async' and aw==2) else 'async2'] if aw else ''
    if kind=='async*' and aw==2: W='await null; '+W
    b=ex(e1,'k == 1',gen) if loc=='try' else ("throw 'X$k';" if loc=='catch' else '')
    c=ex(e1,'i == 0',gen) if loc=='catch' else ''
    f=ex(e1,'k == 0',gen) if loc=='fin' else ''
    g=ex(e2,'k == 1',gen)
    inner=f"try {{ l.a('t'); {W} {b} l.a('u'); }} catch (e) {{ l.a('c$e'); {W if aw!=1 else ''} {c} }} finally {{ l.a('f'); {W} {f} l.a('g'); }}"
    if shape=='one': body=inner.replace("l.a('g');",g+" l.a('g');")
    elif shape=='nofc': body=f"try {{ l.a('t'); {W} {b.replace(chr(39)+'X$k'+chr(39),chr(39)+'X$k'+chr(39))} l.a('u'); }} finally {{ l.a('f'); {W} {f} {g} l.a('g'); }}" 
    elif shape=='intry': body=f"try {{ l.a('T'); {inner} l.a('U'); }} finally {{ l.a('F'); {W} {g} l.a('G'); }}"
    elif shape=='infin': body=f"try {{ l.a('T'); {ex('ret' if e2!='ret' else 'throw','k == 2',gen)} }} finally {{ l.a('F'); {inner} {g} l.a('G'); }}"
    elif shape=='incatch': body=f"try {{ l.a('T'); throw 'P$k'; }} catch (p) {{ l.a('C$p'); {inner} {g} l.a('D$p'); }} finally {{ l.a('F'); {W} }}"
    head={'sync':'Object? f%d(L l) {','async':'Future<Object?> f%d(L l) async {','sync*':'Iterable<Object?> f%d(L l) sync* {','async*':'Stream<Object?> f%d(L l) async* {'}[kind]%n
    return f"{head} outer: for (var i = 0; i < 2; i++) {{ l.a('o$i'); {LOOPS[loop]} block: {{ {body} l.a('z'); }} l.a('x'); {ENDS.get(loop,'}')} l.a('y'); }} l.a('end'); {'' if gen else 'return null;'} }}"
COMMON="""import 'dart:async';
class L { final b = StringBuffer(); final q = <int Function()>[]; String a(String s) { b.write(s); b.write(' '); return s; }
  Future<int> w(int k) => k == 2 ? Future.error('W') : Future.value(k); String end() { for (final f in q) { b.write('q${f()} '); } return b.toString(); } }
"""
RUN={'sync':"void main() { void r(String n, Object? Function(L) f) { final l = L(); Object? v; try { v = f(l); } catch (e) { v = 'thrown $e'; } print('$n ${l.end()}=> $v'); }",
'async':"void main() async { Future<void> r(String n, Future<Object?> Function(L) f) async { final l = L(); Object? v; try { v = await f(l); } catch (e) { v = 'thrown $e'; } print('$n ${l.end()}=> $v'); }",
'sync*':"void main() { void r(String n, Iterable<Object?> Function(L) f) { for (final m in [99, 3]) { final l = L(); Object? v; try { v = f(l).map((e) { l.a('$e'); return e; }).take(m).length; } catch (e) { v = 'thrown $e'; } print('$n $m ${l.end()}=> $v'); } }",
'async*':"void main() async { Future<void> r(String n, Stream<Object?> Function(L) f) async { for (final m in [99, 3]) { final l = L(); Object? v; var c = 0; try { await for (final e in f(l)) { l.a('$e'); if (++c == m) break; } v = c; } catch (e) { v = 'thrown $e'; } print('$n $m ${l.end()}=> $v'); } }"}
N={'sync':1500,'async':1300,'sync*':900,'async*':900}
for num,kind in zip(('H41','H42','H43','H44'),N):
    cells=[]
    for loop,shape,e1,loc,e2 in itertools.product(LOOPS,('one','nofc','intry','infin','incatch'),EX,('try','catch','fin'),EX):
        if e2=='rethrow' and shape!='incatch': continue
        if e1=='rethrow' and not (loc=='catch' and shape!='nofc') : continue
        for aw in ((0,) if kind=='sync' else (1,2)): cells.append((loop,shape,e1,loc,e2,aw))
    cells=random.sample(cells,min(N[kind],len(cells)))
    out=[COMMON]; calls=[]
    for n,c in enumerate(cells):
        loop,shape,e1,loc,e2,aw=c
        out.append(fn(n,kind,loop,shape,e1,loc,e2,aw)); calls.append(f"  {'await ' if kind[0]=='a' else ''}r('{n} {' '.join(map(str,c))}', f{n});")
    open(f't/{num}.dart','w').write('\n'.join(out)+'\n'+RUN[kind]+'\n'+'\n'.join(calls)+'\n}\n'); print(num,len(cells))
