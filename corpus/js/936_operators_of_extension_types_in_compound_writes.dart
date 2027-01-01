// The operators of extension types in every compound write.
extension type Mark(int v) {
  Mark operator +(int o) => Mark(v + 10 * o);
  Mark operator -(int o) => Mark(v - 100 * o);
  Mark operator *(num o) => Mark(v * 7 + o.toInt());
  int operator %(int o) => 1000 + v % o;
}

extension type Sub(Mark m) implements Mark {
  Sub operator +(int o) => Sub(Mark(m.v + 3 * o));
}

extension type Num(int v) {
  Num operator ~/(int o) => Num(v + o);
}

extension type Box<T>(List<T> l) {
  Box<T> operator +(int o) => Box<T>([...l, for (var i = 0; i < o; i++) l.first]);
  Box<T> operator -(int o) {
    print('$T');
    return Box(l.sublist(o));
  }

  Box<T> operator &(T x) => Box([...l, x]);
}

extension type Dbl(double d) {
  Dbl operator +(double x) => Dbl(d + x * 2);
}

extension Ext on Mark {
  Mark operator ~/(int o) => Mark(v ~/ o + 5);
}

class H {
  Mark m = Mark(1);
  static Mark s = Mark(2);
  Mark? n = Mark(3);
  final log = <String>[];
  Mark get g {
    log.add('get');
    return m;
  }

  set g(Mark x) {
    log.add('set ${x.v}');
    m = x;
  }

  H get self {
    log.add('self');
    return this;
  }
}

Mark top = Mark(4);

void main() {
  var a = Mark(0);
  print((a++).v);
  print(a.v);
  print((++a).v);
  print((a--).v);
  print((--a).v);
  a += 1;
  a -= 1;
  a *= 2;
  a ~/= 3;
  print(a.v);
  var s = Sub(Mark(1));
  s++;
  s += 2;
  print(s.m.v);
  Mark up = s;
  up++;
  print(up.v);
  var n = Num(5);
  n ~/= 2;
  print(n);

  final h = H();
  h.m++;
  h.m += 2;
  print((h.m--).v);
  h.g++;
  ++h.self.g;
  h.self.g -= 3;
  print('${h.m.v} ${h.log}');
  H.s++;
  H.s -= 2;
  print(H.s.v);
  top++;
  top += 5;
  print(top.v);
  H? q = h;
  q?.m++;
  q?.g += 4;
  print('${h.m.v} ${h.log.length}');
  q = null;
  q?.m++;
  print(q?.m);

  final l = [Mark(0), Mark(1)];
  var i = 0;
  l[i++]++;
  l[i] += i = 7;
  print([for (final x in l) x.v]);
  final m = <String, Mark>{'a': Mark(5)};
  m['a'] = m['a']! - 1;
  print(m['a']!.v);

  var b = Box<num>([1, 2]);
  b++;
  b += 2;
  b--;
  b &= 9.5;
  print('${b.l} ${b.l is List<num>} ${b.l is List<int>}');
  final bs = [Box(['x'])];
  bs[0]++;
  bs[0]--;
  bs[0] &= 'y';
  print('${bs[0].l} ${bs[0].l is List<String>}');
  void gen<T>(Box<T> p) {
    p++;
    p--;
    print('${p.l} ${p.l is List<int>}');
  }

  gen(Box(<int>[1, 2]));
  gen<num>(Box(<num>[1, 2]));

  var d = Dbl(1.5);
  d++;
  ++d;
  d += 1;
  print(d.d);

  for (var k = Mark(0); k.v < 30; k++) {
    print(k.v);
  }
  var c = Mark(0);
  void inc() => c++;
  inc();
  inc();
  print(c.v);
  late Mark z = Mark(1);
  z++;
  print(z.v);
  int w = Mark(3) % 2;
  print(w);
}
