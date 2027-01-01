// An operand keeps the value that it had in its turn: named arguments written before a positional one, operators, indexes, literals.
int g = 1;
int cnt = 0;
T log<T>(String s, T v) {
  print(s);
  return v;
}

String show(Object? p, [Object? q]) => '$p $q';
String sh(Object? p, {Object? a, Object? b}) => '$p a=$a b=$b';
String s2(Object? p, Object? r, {Object? a, Object? b}) => '$p $r a=$a b=$b';

class K {
  final String v;
  int f = 1;
  K(Object? p, {Object? a, Object? b}) : v = '$p a=$a b=$b';
  K.n(Object? p, {Object? a}) : v = 'n$p a=$a';
  factory K.fac(Object? p, {Object? a}) => K(p, a: a);
  String m(Object? p, {Object? a}) => '$p a=$a';
  static String st(Object? p, {Object? a}) => '$p a=$a';
  String self() {
    int ch() {
      f = 9;
      return 0;
    }

    return m(a: f, ch());
  }

  String thisArg() => m(a: this, 0).length > 3 ? 'y' : 'n';
}

class L extends K {
  L(int x) : super(a: x, x = 5);
  L.b(super.p, {super.a}) : super();
}

extension X on int {
  String ex(Object? p, {Object? a}) => '$this $p a=$a';
}

void main() {
  var x = 1;
  int ch() {
    x = 2;
    return 20;
  }

  void re() {
    x = 1;
    g = 1;
  }

  int cg() {
    g = 2;
    return 30;
  }

  print(sh(a: x, ch()));
  re();
  print(sh(a: x, b: x, ch()));
  re();
  print(sh(a: x, x = 7));
  re();
  print(sh(a: x, x++));
  re();
  print(sh(a: g, cg()));
  re();
  print(sh(ch(), a: x));
  re();
  print(s2(a: x, ch(), b: x, x));
  re();
  print(s2(x, a: x, ch()));
  re();
  print(s2(a: ch(), x, b: x, x));
  re();
  print(s2(x, ch()));
  re();
  print(s2(g, cg()));
  re();
  print(s2(x, x++, a: x));
  re();
  print(K(a: x, ch()).v);
  re();
  print(K.n(a: x, ch()).v);
  re();
  print(K.fac(a: x, ch()).v);
  re();
  print(K.st(a: x, ch()));
  re();
  final k = K(0);
  print(k.m(a: x, ch()));
  re();
  print(k.self());
  print(k.thisArg());
  print(L(1).v);
  print(x.ex(ch()));
  re();
  Function f = sh;
  print(f(a: x, ch()));
  re();
  dynamic d = k;
  print(d.m(a: x, ch()));
  re();
  final fn = sh;
  print(fn(a: x, ch()));
  re();
  final fin = 3;
  print(sh(a: fin, ch()));
  re();
  const c = 4;
  print(sh(a: c, ch()));
  re();
  print(sh(a: 'lit', ch()));
  re();
  print(sh(a: null, ch()));
  re();
  final box = [1];
  print(sh(a: box[0], box[0] = 5));
  final kk = K(0);
  print(sh(a: kk.f, kk.f = 5));
  print(x + ch());
  re();
  print(x + x++ + x);
  re();
  print([x, ch(), x]);
  re();
  print({x: ch(), x: x});
  re();
  print((x, ch(), x));
  re();
  print((a: x, ch(), b: x));
  re();
  print('$x ${ch()} $x');
  re();
  print(x < ch());
  re();
  print(x == ch());
  re();
  print(x & ch());
  re();
  print(x ~/ ch());
  re();
  print(x << ch() ~/ 20);
  re();
  print(x == 1 && ch() == 20 && x == 2);
  re();
  var l = [10, 11, 12, 13];
  var i = 0;
  l[i] = i = 2;
  print(l);
  i = 0;
  l[i++] = i;
  print(l);
  i = 0;
  l[i] += ++i;
  print(l);
  i = 1;
  print(l[i] + l[i = 3]);
  i = 0;
  print(l[i] = i = 3);
  var a = [1, 2], b = a;
  a[0] = (a = [7, 8])[1];
  print('$a $b');
  a = [1, 2];
  b = a;
  a[1] += (a = [7, 8])[0];
  print('$a $b');
  a = [1];
  b = a;
  a[0] ??= 3;
  a
    ..add(x)
    ..add(ch())
    ..add(x);
  print(a);
  re();
  var kx = K(0), ky = kx;
  kx.f = (kx = K(1)).f + 5;
  print('${kx.f} ${ky.f}');
  kx = K(0);
  ky = kx;
  kx.f += (kx = K(1)).f + 5;
  print('${kx.f} ${ky.f}');
  x += ch();
  print(x);
  re();
  x = x + ch();
  print(x);
  re();
  x -= x = 5;
  print(x);
  re();
  g += cg();
  print(g);
  re();
  String s = 'a';
  String cs() {
    s = 'b';
    return 'c';
  }

  s += cs();
  print(s);
  String? ns;
  ns ??= (ns = 'q') + 'r';
  print(ns);
  bool bo = true;
  bool cb() {
    bo = false;
    return true;
  }

  print(bo & cb());
  bo = true;
  print(bo | cb());
  bo = true;
  print(bo ^ cb());
  bo = true;
  bo &= cb();
  print(bo);
  print(identical(x, ch()));
  re();
  print(x.compareTo(ch()));
  re();
  print('abc'.substring(x, (x = 2) + 1));
  re();
  int Function(int) fv = (v) => v;
  int cf() {
    fv = (v) => v * 100;
    return 3;
  }

  print(fv(cf()));
  print(fv.call(cf()));
  double dd = 1.5;
  double cd() {
    dd = 2.5;
    return 1;
  }

  print(dd + cd());
  print(dd * cd());
  print(-x + ch());
  re();
  print(x.toString() + ch().toString());
  re();
  print([
    x,
    ...[ch()],
    x
  ]);
  re();
  print([if (x == 1) x, ch(), if (x == 2) x]);
  re();
  print(switch ((x, ch(), x)) { (final p, _, final q) => '$p $q' });
  re();
  print(x > 0 ? x + ch() : 0);
  re();
  print({x, ch(), x});
  re();
  final (p, q, r) = (x, ch(), x);
  print('$p $q $r');
  re();
  print(List.filled(x, ch()));
  re();
  print(Duration(seconds: x, minutes: ch(), hours: x));
  re();
  print(x.clamp(x = 3, 5));
  re();
  assert(x == 1);
}
