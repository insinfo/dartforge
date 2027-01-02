# H51: order of evaluation: every form with two or more operands, each operand one of: plain call, call that throws, null, await (async copy)
import itertools
C="""import 'dart:async';
final b = StringBuffer(); int bad = -1; int cnt = 0;
T v<T>(String n, T x) { b.write(n); if (cnt++ == bad) throw 'X$n'; return x; }
class P { P(this.n); final String n; int _f = 1; P? nul; final m = <int, int>{0: 5, 1: 6}; final l = <int>[3, 4, 5]; int? z;
  int get f { b.write('<$n.f>'); return _f; } set f(int x) { b.write('<$n.f=$x>'); _f = x; }
  int? get g { b.write('<$n.g>'); return z; } set g(int? x) { b.write('<$n.g=$x>'); z = x; }
  int operator [](int i) { b.write('<$n[$i]>'); return l[i]; } void operator []=(int i, int x) { b.write('<$n[$i]=$x>'); l[i] = x; }
  P operator +(Object? o) { b.write('<+$o>'); return this; } bool operator <(Object? o) { b.write('<<$o>'); return true; } P operator -() { b.write('<neg>'); return this; }
  int call(int x, [int y = 9]) { b.write('<$n($x,$y)>'); return x + y; } int k(int x, {int y = 7, int w = 8}) { b.write('<$n.k($x,$y,$w)>'); return x + y * w; }
  int Function(int) get fn { b.write('<$n.fn>'); return (x) { b.write('<fn $x>'); return x; }; }
  @override String toString() { b.write('<str $n>'); return n; } @override bool operator ==(Object o) { b.write('<==$n>'); return identical(this, o); } @override int get hashCode { b.write('<hash $n>'); return 1; } }
class Q extends P { final int a1, a2; static int s = 0; Q(int x, {int y = 0}) : a1 = v('i1', x), a2 = v('i2', y), assert(v('as', true)), super(v('sn', 'Q')) { b.write('<body>'); } Q.r(int x, int y) : this(v('ry', y), y: v('rx', x)); int i1 = v('fi', 4);
  static int get sg { b.write('<sg>'); return s; } static set sg(int x) { b.write('<sg=$x>'); s = x; } int superSet(int x) => super.f = v('sv', x); int superAdd(int x) => super.f += v('sa', x); int superIdx(int x) => super[v('si', x)] += v('sj', 1); }
extension E on P { int em(int x, int y) { b.write('<em $x $y>'); return x; } int get eg { b.write('<eg>'); return 2; } set eg(int x) { b.write('<eg=$x>'); } int operator ~/(int x) { b.write('<~/$x>'); return x; } }
extension type T1(P p) { int tm(int x, int y) { b.write('<tm $x $y>'); return y; } }
final p = P('p'), q = P('q'); dynamic d = P('d'); P? n0; int? i0; int tl = 1; List<int> li = [1, 2, 3]; Map<String, int> ma = {}; late int la; (int, int) rec = (1, 2);
int top(int x, int y, {int z = 0, int w = 1}) { b.write('<top $x $y $z $w>'); return x; } int get tg { b.write('<tg>'); return tl; } set tg(int x) { b.write('<tg=$x>'); tl = x; } int gen<X>(int x, int y) { b.write('<gen $X>'); return y; }
"""
V=lambda n,x:f"v('{n}', {x})"
F=[ # expressions with {0}.. operands
"top(@a:1, @b:2)","top(@a:1, w: @b:2, @c:3, z: @d:4)","top(z: @a:1, @b:2, w: @c:3, @d:4)","@a:p.f = @b:3","@a:p.f += @b:3","@a:p[@b:1] = @c:2","@a:p[@b:1] += @c:2","@a:p[@b:1]++","++@a:p[@b:1]","--@a:p.f","@a:p.f--","@a:p.g ??= @b:3","@a:p.nul?.f = @b:3","@a:n0?.f = @b:3","@a:n0?.f += @b:3","@a:n0?[@b:1]","@a:n0?[@b:1] = @c:2","@a:n0?[@b:1] += @c:2","@a:n0?.k(@b:1)","@a:n0?.k(@b:1).isEven.toString()","@a:p.k(@b:1, w: @c:2, y: @d:3)","@a:p.k(y: @b:1, @c:2)","@a:p(@b:1, @c:2)","@a:p.fn(@b:1)","@a:d.fn(@b:1)","@a:d.k(@b:1, y: @c:2)","@a:d(@b:1, @c:2)","@a:d.f = @b:3","@a:d.f += @b:3","@a:d[@b:1] = @c:2","@a:d[@b:1] += @c:2","@a:d.nope(@b:1)","@a:d.nope = @b:1","@a:d.nope","@a:d.k(@b:'s')","@a:d.k(@b:1, no: @c:2)","@a:d.f = @b:'s'","@a:d[@b:1] = @c:'s'","@a:d + @b:1","-@a:p","@a:p + @b:1 + @c:2","@a:p < @b:1","@a:p == @b:q","@a:p != @b:q","@a:p == @b:n0","@a:n0 == @b:p","@a:d == @b:null","identical(@a:p, @b:q)","[@a:1, @b:2, if (@c:true) @d:4 else @e:5, for (var i = @f:0; i < 2; i++) @g:6, ...@h:li, ...?@i:null]","{@a:1: @b:2, @c:3: @d:4}","{@a:p: @b:1, @c:p: @d:2}","{@a:p, @b:p, @c:q}","(@a:1, x: @b:2, @c:3)","(x: @a:1, @b:2, a: @c:3).$1","'${@a:p}-${@b:q}-${@c:1}'","'${@a:p}' '${@b:q}'","@a:true && @b:false || @c:true","@a:false || @b:true && @c:false","@a:true ? @b:1 : @c:2","@a:i0 ?? @b:2","@a:1 is int","@a:p as P","@a:d as int","@a:n0!","@a:n0!.k(@b:1)","(@a:p..f = @b:1..k(@c:2)..l.add(@d:3)).f","@a:n0?..f = @b:1..k(@c:2)","(@a:p..[@b:1] = @c:2..f += @d:3).f","Q(@a:1, y: @b:2).a1","Q.r(@a:1, @b:2).a2","Q(@a:1).superSet(@b:2)","Q(@a:1).superAdd(@b:2)","Q(@a:1).superIdx(@b:1)","Q.sg = @a:1","Q.sg += @a:1","Q.sg++","tg = @a:1","tg += @a:1","tg++","@a:p.em(@b:1, @c:2)","E(@a:p).em(@b:1, @c:2)","@a:p.eg = @b:1","@a:p.eg += @b:1","E(@a:p).eg += @b:1","@a:n0?.em(@b:1, @c:2)","@a:p ~/ @b:2","T1(@a:p).tm(@b:1, @c:2)","gen<String>(@a:1, @b:2)","(@a:gen<int>)(@b:1, @c:2)","@a:li[@b:9]","@a:li[@b:9] = @c:1","@a:li[@b:1] = @c:2","@a:li[@b:1] += @c:2","@a:li[@b:1]++","@a:ma[@b:'k'] ??= @c:2","@a:ma[@b:'k'] = @c:2","la = @a:3","la += @a:3","throw @a:1","@a:1 + @b:2 * @c:3 - @d:4","(@a:1 + @b:2) ~/ @c:0","@a:1 << @b:2 | @c:3 & @d:5 ^ @e:6","-@a:1 - -@b:2","@a:1.5 < @b:2 == @c:true","(@a:1).compareTo(@b:2)","(@a:'s').substring(@b:0, @c:9)","(@a:'s') * @b:2 + @c:'t'","(@a:'s')[@b:3]","(@a:1).clamp(@b:3, @c:2)","(@a:li).sublist(@b:2, @c:1)","(@a:li).fold<int>(@b:0, (x, y) => x + @c:1)","switch (@a:1) { 1 when @b:false => @c:1, int x when @d:x > 0 => @e:2, _ => @f:3 }","switch ((@a:1, @b:2)) { (1, int y) => @c:y, _ => 0 }","() { var (x, y) = (@a:1, @b:2); (x, y) = (@c:y, @d:x); return '$x$y'; }()","() { var x = 1; x = @a:x + (x = @b:5) + x; return x; }()","() { var x = 1; return top(x, x = @a:2) + x; }()","() { var x = 1; x += (x = @a:5); return x; }()","() { var x = 1; return '$x${x = @a:2}$x'; }()","() { var x = 0; li[x] = x = @a:1; return x; }()","() { var x = 0; return [x++, x++, @a:x, --x, x]; }()","() { var x = p; x.f = (x = q).f = @a:3; return x.n; }()","() { var x = p; x[x.f] = (x = q)[@a:1]; return 1; }()","() { int? x; x ??= @a:1; x ??= @b:2; return x; }()","() { P? x = p; return x?.k((x = null) == null ? @a:1 : @b:2); }()","() { for (final x in @a:li) { if (x == @b:2) return @c:x; } }()","() { do { @a:1; } while (@b:false); while (@c:false) {} return 1; }()","() { var r = @a:rec; return (r.$1 + @b:1, r.$2); }()","() { final f = @a:p.k; return f(@b:1, w: @c:2); }()","() { final f = @a:p.call; return f(@b:1); }()","() { late final int z = @a:1; @b:2; return z + z; }()","() { int z([int? a]) => a ?? @a:3; return z() + z(@b:1); }()","Function.apply(@a:top, [@b:1, @c:2], {#z: @d:3})","@a:p.hashCode + @b:q.hashCode","@a:d.toString()","@a:n0.toString()","@a:d.hashCode","(@a:d.f as int) + (@b:d.f as int)","Object.hash(@a:1, @b:2) is int","Q.s = @a:1","Q.s += @a:1","Q.s = Q.s + @a:1","tl = tl + (tl = @a:4)","tl += tl = @a:4"]
import re
TY={'n0':'<P?>','ma':'<Map<String, int>>','i0':'<int?>',"'k'":'<String>'}
def conv(e,w):
    r='';i=0;names=[]
    while i<len(e):
        m=re.match(r"@([a-z]):('[^']*'|\d+(?:\.\d+)?|\w+)",e[i:])
        if m: names.append(m[1]); x=w(m[1],m[2]); r+=x; i+=m.end()
        else: r+=e[i]; i+=1
    return r,names
out=[C];calls=[]
k=0
for mode in ('s','a','w'):
    for e in F:
        # the operand with its members: `@a:p.f` is v('a', p).f
        # `w`: await only on the last operand
        s,names=conv(e,lambda n,x:f"v{TY.get(x,'')}('{n}', {x})")
        if mode=='w' and len(names)<2: continue
        if mode!='s':
            sel=set(names) if mode=='a' else {names[-1]}
            s,_=conv(e,lambda n,x:(f"(await v{TY.get(x,'').replace('<','<Future<').replace('>','>>',1) if TY.get(x) and 'Map' not in TY.get(x) else ''}('{n}', Future{TY.get(x,'')}.value({x})))" if n in sel else f"v{TY.get(x,'')}('{n}', {x})"))
            s=re.sub(r'(?<![\w.])\(\) \{',"await () async {",s); s=s.replace('(x, y) => x + (await v(','(x, y) => x + (v(').replace("v('c', Future.value(1)))","v('c', 1))") if '.fold<' in s else s
            if 'int z([int? a])' in s or 'late final int z = ' in s: continue
            if s.startswith('await () async {'): s='('+s+')'
        k+=1; lab=(mode+' '+e).replace('\\','\\\\').replace("'",'"').replace('$','\\$')
        out.append(f"{'Future<Object?>' if mode!='s' else 'Object?'} t{k}() {'async ' if mode!='s' else ''}=> {s};"); calls.append(f"  await r('{lab}', {len(set(names))}, t{k});")
out.append("""void reset() { b.clear(); cnt = 0; tl = 1; li = [1, 2, 3]; ma = {}; Q.s = 0; n0 = null; i0 = null; p._f = q._f = 1; (d as P)._f = 1; for (final P x in [p, q, d]) { x.l.setAll(0, [3, 4, 5]); if (x.l.length > 3) x.l.length = 3; x.z = null; } }
Future<void> r(String n, int k, FutureOr<Object?> Function() f) async { for (bad = -1; bad < k; bad++) { reset(); String o; try { final x = await f(); o = x is P ? 'P' : '$x'; } on TypeError { o = '!Type'; } on NoSuchMethodError { o = '!NSM'; } on RangeError { o = '!Range'; } on String catch (e) { o = '!$e'; } catch (e) { o = '!${e is Error}'; } print('$n [$bad] $b => $o'); } }
void main() async {""")
open('t/H51.dart','w').write('\n'.join(out)+'\n'+'\n'.join(calls)+'\n}\n'); print(k)
