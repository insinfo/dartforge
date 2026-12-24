// A named mixin application whose superclass is another named mixin
// application (`class R = Q with M;`) forwards every generative constructor
// that `Q` forwards from `P`: `R.k(1)` builds an `R`, not a `Q`.
class P {
  final int n;
  P(this.n);
  P.k(int v) : n = v * 10;
  P.named({int n = 7}) : n = n + 100;
  P.optional([this.n = 8]);
}

mixin M {
  String get tag => 'M';
}

mixin N {
  String get other => 'N';
}

class Q = P with M;
class R = Q with M;
class S = R with N;

class L {
  final int n;
  L.length(this.n);
  L.x(int v) : n = v + 1;
}

class LQ = L with M;
class LR = LQ with N;

class G<T> {
  final T t;
  final int n;
  G(this.t) : n = 0;
  G.k(this.t, this.n);
}

class GQ<T> = G<T> with M;
class GR<T> = GQ<T> with N;
class GS = GR<String> with M;

abstract class GMake<T> {
  factory GMake.r(T t, int n) = GRM<T>.k;
}

class GRM<T> = GQ<T> with N implements GMake<T>;

class C {
  final int n;
  const C(this.n);
  const C.k(int v) : n = v * 10;
}

mixin K {}

abstract class CMake {
  const factory CMake.r(int v) = CR.k;
}

class CQ = C with K;
class CR = CQ with K implements CMake;
class CS = CR with K;

class Sub extends R {
  Sub(int v) : super.k(v);
  Sub.redirect() : this(5);
  factory Sub.fact() = Sub.redirect;
}

abstract class Make {
  factory Make.r(int v) = RMake.k;
}

class PMake {
  final int n;
  PMake.k(this.n);
}

class QMake = PMake with M;
class RMake = QMake with M implements Make;

Type typeOf<T>() => T;

// The exact runtime type by comparison, so the output does not depend on
// minified names.
final names = <Type, String>{
  P: 'P',
  Q: 'Q',
  R: 'R',
  S: 'S',
  LR: 'LR',
  typeOf<GR<int>>(): 'GR<int>',
  typeOf<GR<String>>(): 'GR<String>',
  typeOf<GR<double>>(): 'GR<double>',
  typeOf<GQ<int>>(): 'GQ<int>',
  GS: 'GS',
  typeOf<GRM<int>>(): 'GRM<int>',
  CQ: 'CQ',
  CR: 'CR',
  CS: 'CS',
  Sub: 'Sub',
  QMake: 'QMake',
  RMake: 'RMake',
};

String show(Object o) => names[o.runtimeType] ?? 'other';

void main() {
  final r = R.k(1);
  print('${r.n} ${r is R} ${r.runtimeType == R} ${r.tag} ${show(r)}');
  final r2 = R(2);
  print('${r2.n} ${r2 is R} ${show(r2)}');
  final q = Q.k(3);
  print('${q.n} ${q is R} ${show(q)}');
  final rn = R.named(n: 1);
  final ro = R.optional();
  final ro2 = R.optional(4);
  print('${rn.n} ${show(rn)} ${ro.n} ${show(ro)} ${ro2.n} ${show(ro2)}');
  final s = S.k(4);
  print('${s.n} ${s is S} ${s is R} ${show(s)} ${s.tag} ${s.other}');
  final sn = S.named();
  print('${sn.n} ${show(sn)}');
  final ll = LR.length(3);
  final lx = LR.x(3);
  print('${ll.n} ${show(ll)} ${ll.other} ${lx.n} ${show(lx)} ${lx.tag}');

  final gr = GR<int>.k(1, 2);
  print('${gr.t} ${gr.n} ${gr is GR<int>} ${show(gr)}');
  final gs = GS.k('a', 3);
  print('${gs.t} ${gs.n} ${gs is GS} ${gs is GR<String>} ${show(gs)}');
  final gr0 = GR<double>(1.5);
  print('${gr0.t} ${show(gr0)}');

  final R Function(int) tear = R.k;
  final t = tear(6);
  print('${t.n} ${show(t)} ${identical(R.k, R.k)} ${R.k == R.k}');
  final S Function(int) tearS = S.k;
  print(show(tearS(7)));
  final f = R.new;
  print(show(f(8)));
  final GR<int> Function(int, int) tearG = GR<int>.k;
  print(show(tearG(1, 2)));
  final gtear = GR.k;
  print(show(gtear('x', 1)));

  final sub = Sub(2);
  final sub2 = Sub.redirect();
  final sub3 = Sub.fact();
  print('${sub.n} ${show(sub)} ${sub2.n} ${show(sub2)} ${sub3.n} ${sub is R}');
  final m = Make.r(9);
  print('${show(m)} ${(m as RMake).n} ${m.tag}');
  final gm = GMake<int>.r(4, 5);
  print('${show(gm)} ${(gm as GRM<int>).t} ${gm.n} ${gm.other}');

  const c = CR.k(1);
  final c2 = CR.k(2);
  print('${c.n} ${show(c)} ${c2.n} ${show(c2)} ${identical(c, const CR.k(1))}');
  print('${identical(c, const CQ.k(1))} ${show(const CQ.k(1))}');
  print('${identical(c, CR(10))} ${identical(c, const CR(10))}');
  const cs = CS.k(3);
  print('${cs.n} ${show(cs)} ${identical(cs, const CS(30))}');
  const list = [CR.k(3), CR(4), CS.k(5)];
  print(list.map(show).toList());
  const made = CMake.r(6);
  print('${show(made)} ${identical(made, const CR.k(6))}');
}
