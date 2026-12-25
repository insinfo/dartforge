// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// The value `receiver.method` of an extension or of an extension type keeps the receiver of that moment, takes every argument, and is generic when the method is.
T log<T>(String s, T v) {
  print(s);
  return v;
}

class P<T> {
  final T v;
  P(this.v);
  String m(int a) => '$v $a';
  int operator +(int o) => o;
  int call(int x) => x;
}

extension X on String {
  String two(int a, [int b = 5]) => '$this $a $b';
  String nam({required int a, int? b}) => '$this $a $b';
  T gen<T>(T v, {T? w}) {
    print('$T $w');
    return v;
  }

  static int st(int a) => a;
  int Function(int) get gt => (x) => x + length;
}

extension L<E> on List<E> {
  E at(int i) => this[i];
  void Function(E) get adder => add;
}

extension type Id(int v) {
  String show(int a, [int b = 5]) => '$v $a $b';
  S gen<S>(S s, {S? w}) {
    print('$S $w');
    return s;
  }
}
mixin M {
  String mm(int a) => '$runtimeType $a';
}

class Mx with M {}

void main() {
  var s = 'a';
  final f = s.two;
  s = 'b';
  print(f(1));
  print(f(1, 2));
  final f2 = log('recv', 'q').two;
  f2(1);
  print(f2(2, 3));
  final n = 'n'.nam;
  print(n(a: 1));
  print(n(b: 2, a: 1));
  final g = 'g'.gen;
  print(g<num>(1, w: 2));
  print(g('x'));
  String Function(String) gs = 'h'.gen;
  print(gs('y'));
  final fs = [
    for (final x in ['a', 'b', 'c']) x.two
  ];
  print(fs.map((f) => f(0)).toList());
  final fs2 = <Function>[];
  for (var i = 0; i < 3; i++) {
    fs2.add('v$i'.two);
    fs2.add(Id(i).show);
    fs2.add(Id(i * 10).gen);
  }
  print(fs2.map((f) => f(0)).toList());
  final fs3 = [];
  for (var i = 0; i < 2; i++) {
    fs3.add(Id(log('id$i', i)).show);
  }
  print(fs3.map((f) => f(7, 8)).toList());
  var id = Id(1);
  final idf = id.show;
  id = Id(2);
  print(idf(1));
  print(id.show(1));
  String? ns = 'k';
  final nf = ns?.two;
  ns = null;
  print(nf!(1));
  final nn = ns?.two;
  print(nn);
  final cs = [1, 2];
  final at = cs.at;
  print(at(1));
  cs.adder(3);
  print(cs);
  final c = 's'..two;
  print(c);
  var p = P(1);
  final pm = p.m;
  p = P(2);
  print(pm(1));
  final pc = p.call;
  p = P(3);
  print(pc(4));
  final pms = [for (var i = 0; i < 3; i++) P(i).m];
  print(pms.map((f) => f(0)).toList());
  final mx = [for (var i = 0; i < 2; i++) Mx().mm];
  print(mx.map((f) => f(0)).toList());
  final ex = [for (var i = 0; i < 3; i++) X('e$i').two];
  print(ex.map((f) => f(0)).toList());
  int Function(int) k = P(9);
  print(k(1));
  final sg = X.st;
  print(sg(3));
  print('ab'.gt(1));
  final gt = 'abc'.gt;
  print(gt(1));
  void Function() rec(int d) {
    final z = 'd$d'.two;
    if (d > 0) rec(d - 1)();
    return () => print(z(d));
  }

  rec(2)();
  later();
  print(f.runtimeType);
  print(n.runtimeType);
  print(g.runtimeType);
  print(f == f);
  print('a'.two == 'a'.two);
  print(idf.runtimeType);
}

Future<void> later() async {
  var s = 'a';
  Future<int> ch() async {
    s = 'z';
    return 1;
  }

  final l = [s.two, await ch()];
  print((l[0] as Function)(1));
  print(s.two(await ch()));
}
