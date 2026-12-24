// ddc-wrong: dartdevc 3.6.2 takes the field `$ti` of a program class for the runtime's type of the object and fails with an unhandled exception; the VM and dart2js are right.
// Names with `$` that the storage of a field, a private name of another shape
// or a property of the runtime could also have: each member stays its own
// (JS13 and JS19).
class P {
  late int _a;
  P(this._a);
  int get pa => _a;
}

class Q extends P {
  late int _a;
  int _$P$_a = 42;
  int _$Q$_a = 43;
  Q(int v)
      : _a = v + 1,
        super(v);
  int get qsa => super._a;
  int get coll => _$P$_a;
  int get own => _$Q$_a;
}

class V {
  int _v = 1;
  int? _w;
  int $V$_v$1 = 2, $V$_v$0 = 3, $V$_v$2 = 4, $V$_v$a = 5, $V$_v$1$ = 6;
}

class W extends V {
  @override
  int _v = 7;
  @override
  int? _w = 8;
  int $W$_v$1 = 9;
  int get base => super._v;
  String get all => '${$V$_v$0} ${$V$_v$1} ${$V$_v$2} ${$V$_v$a} ${$V$_v$1$}';
}

// `C$` + `x` and `C` + `$x`, with and without a leading `_`.
class C$ {
  late int? x$ = 1;
  late int? _p = 2;
}

class C {
  late int? $x$ = 3;
  late int? $_p = 4;
  late int? _$_p = 5;
}

class Both extends C$ implements C {
  @override
  int? $x$ = 6;
  @override
  int? $_p = 7;
  @override
  int? _$_p = 8;
}

class _K {
  late int? late$ = 1;
  bool _$_K$late$$isSet = false;
  int _isSet = 2;
}

class L {
  late int? n;
  bool _$L$n$isSet = true;
  int? _$L$n = 5;
}

class M extends L {
  @override
  late int? n;
}

final class T {
  late int $ti;
}

class U {
  int $ti = 1;
  int $ti$ = 2;
}

class G<X> {
  int $ti;
  final X value;
  G(this.$ti, this.value);
  Type get type => X;
  int $eval() => $ti + 1;
}

class H extends G<String> {
  H() : super(5, 'h');
  @override
  int get $ti => super.$ti * 2;
}

mixin Mx<X> {
  X? $ti;
}

class Mixed extends V with Mx<int> {}

enum E {
  a;

  final int $ti = 3;
}

abstract class I {
  int get $ti;
}

class Nsm implements I {
  @override
  dynamic noSuchMethod(Invocation i) => i.memberName == #$ti ? 11 : -1;
}

void main() {
  final q = Q(1);
  print('${q.pa} ${q.qsa} ${q.coll} ${q.own}');
  q._$P$_a = 50;
  q._a = 60;
  print('${q.pa} ${q.qsa} ${q.coll} ${q.own}');

  final w = W();
  print('${w._v} ${w._w} ${w.base} ${w.all} ${w.$W$_v$1}');
  w._v = 20;
  w.$V$_v$1 = 30;
  w.$V$_v$1$ = 31;
  w._w = null;
  print('${w._v} ${w._w} ${w.base} ${w.all} ${w.$W$_v$1}');

  final b = Both();
  print('${b.x$} ${b._p} ${b.$x$} ${b.$_p} ${b._$_p}');
  b.x$ = null;
  b._$_p = 9;
  print('${b.x$} ${b._p} ${b.$x$} ${b.$_p} ${b._$_p}');
  final c = C();
  print('${c.$x$} ${c.$_p} ${c._$_p}');

  final k = _K();
  print('${k._$_K$late$$isSet} ${k.late$} ${k._isSet} ${k._$_K$late$$isSet}');
  final m = M();
  print('${m._$L$n$isSet} ${m._$L$n}');
  try {
    print(m.n);
  } on Error {
    print('not set');
  }
  m.n = null;
  print('${m.n} ${m._$L$n}');

  final t = T();
  t.$ti = 5;
  print('${t.$ti} ${t.runtimeType} $t');
  final u = U()..$ti = 3;
  print('${u.$ti} ${u.$ti$} ${u.runtimeType}');
  final g = G<int>(7, 8);
  print('${g.$ti} ${g.$eval()} ${g.type} ${g.runtimeType} ${g is G<String>}');
  g.$ti++;
  print('${g.$ti} ${g is G<int>} ${g is G<num>}');
  dynamic d = g;
  d.$ti = 9;
  print('${d.$ti} ${d.runtimeType}');
  final h = H();
  print('${h.$ti} ${h.type} ${h is G<String>} ${h is G<int>}');
  final x = Mixed()..$ti = 4;
  print('${x.$ti} ${x is Mx<int>} ${x is Mx<String>}');
  print('${E.a.$ti} ${E.a}');
  print(Nsm().$ti);
  print([g].map((e) => e.$ti).toList());
}
