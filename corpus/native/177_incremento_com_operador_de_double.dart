// `++`/`--` with an operator whose parameter is a `double`: the implicit `1`
// is a literal in that context, so `1.0`; with any other parameter, `1`.
import 'dart:async';

class Meter {
  final double v;
  const Meter(this.v);
  Meter operator +(double o) => Meter(v + o);
  Meter operator -(double o) => Meter(v - o);
  @override
  String toString() => 'Meter($v)';
}

class Shown<T> {
  final String s;
  const Shown(this.s);
  Shown<T> operator +(T o) => Shown('$s+$o:${o.runtimeType}');
  Shown<T> operator -(T o) => Shown('$s-$o:${o.runtimeType}');
  @override
  String toString() => s;
}

class Nullable {
  Object? last;
  Nullable operator +(double? o) => Nullable()..last = o;
  Nullable operator -(FutureOr<double> o) => Nullable()..last = o;
}

class ByObject {
  Object? last;
  ByObject operator +(Object? o) => ByObject()..last = o;
  ByObject operator -(num o) => ByObject()..last = o;
}

class Text {
  final String s;
  const Text(this.s);
}

extension on Text {
  Text operator +(double o) => Text('$s+$o');
  Text operator -(double o) => Text('$s-$o');
}

extension type Cell(String s) {
  Cell operator +(double o) => Cell('$s+$o');
  Cell operator -(int o) => Cell('$s-$o');
}

class Holder {
  Meter m = const Meter(5);
  static Meter st = const Meter(6);
  Meter _g = const Meter(7);
  Meter get g => _g;
  set g(Meter x) => _g = x;
  Meter? n;
  void own() {
    m++;
    --m;
    g++;
    print('$m $g');
  }
}

extension Ext on Holder {
  Meter get e => _g;
  set e(Meter x) => _g = x;
}

class Table {
  final List<Meter> l = [const Meter(1), const Meter(2)];
  Meter operator [](int i) => l[i];
  void operator []=(int i, Meter x) => l[i] = x;
}

Meter top = const Meter(8);
int calls = 0;
Holder next(Holder h) {
  calls++;
  return h;
}

void main() {
  var d = const Meter(1);
  final old = d++;
  print('$old $d ${++d} ${d--} ${--d}');
  d += 1;
  d -= 2;
  print(d);
  final h = Holder();
  print('${h.m++} ${++h.m} ${h.m--} ${--h.m}');
  h.m += 1;
  print('${Holder.st++} ${Holder.st--} ${++Holder.st} ${h.g++} ${--h.g} ${h.g}');
  print('${h.e++} ${--h.e} ${h.e}');
  h.e += 1;
  h.own();
  print('${top++} ${--top} $top');
  print('${h.n?.v}');
  Holder? maybe = h;
  maybe.n = const Meter(9);
  Holder? other = calls == 0 ? null : h;
  print('${other?.m++} ${maybe.m++}');
  final l = [const Meter(1), const Meter(2)];
  var i = 0;
  print('${l[i++]++} ${--l[i]} $l $i');
  l[0] += 1;
  final map = {'a': const Meter(3)};
  map['a'] = map['a']! + 1;
  final t = Table();
  print('${t[0]++} ${--t[1]} ${t.l} ${next(h).m--} $calls');
  var gd = const Shown<double>('d'), gn = const Shown<num>('n');
  var gi = const Shown<int>('i');
  var go = const Shown<Object>('o');
  gd++;
  gd--;
  gn++;
  gi++;
  gi--;
  go++;
  Shown<num> covariant = const Shown<int>('c');
  covariant++;
  print('$gd $gn $gi $go $covariant');
  var nu = Nullable();
  nu++;
  print('${nu.last} ${(nu--).last} ${nu.last}');
  var ob = ByObject();
  ob++;
  print('${ob.last} ${(--ob).last}');
  var x = const Text('t');
  x++;
  --x;
  x += 1;
  print(x.s);
  var c = Cell('c');
  c++;
  c--;
  ++c;
  print(c.s);
  dynamic y = const Shown<Object>('y');
  y++;
  print(y);
  dynamic z = const Meter(1);
  try {
    z++;
    print(z);
  } on TypeError {
    print('TypeError');
  }
  var p = 1.5;
  num q = 2;
  double? r = 3;
  p++;
  q--;
  r++;
  print('$p $q $r');
  for (var m = const Meter(0); m.v < 2; m++) {
    print(m);
  }
}
