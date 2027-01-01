// An extension type that implements a number and declares its operators and
// methods again: the declared ones run, with their own types. The special types
// of `int + int` are only of the members of `int`, `double` and `num`.

/// Every operator does something else than the one of `int`.
extension type const Meter(int v) implements int {
  Meter operator +(Meter o) => Meter(v + o.v + 100);
  Meter operator -(int o) => Meter(v - o - 100);
  Meter operator *(num o) => Meter((v * o).toInt() + 1);
  String operator /(num o) => '$v/$o';
  Meter operator ~/(num o) => Meter(v ~/ o + 1000);
  List<int> operator %(num o) => [v, o.toInt()];
  Meter operator &(int o) => Meter(v & o | 256);
  Meter operator |(int o) => Meter(v | o | 512);
  Meter operator ^(int o) => Meter(v ^ o ^ 1024);
  Meter operator <<(int o) => Meter(v << o | 1);
  Meter operator >>(int o) => Meter(v >> o | 2048);
  Meter operator >>>(int o) => Meter(v >>> o | 4096);
  bool operator <(num o) => v > o;
  bool operator <=(num o) => v >= o;
  bool operator >(num o) => v < o;
  bool operator >=(num o) => v <= o;
  Meter operator -() => Meter(v + 7);
  Meter operator ~() => Meter(v + 8);
  Meter remainder(num o) => Meter(v + 9);
  Meter clamp(num a, num b) => Meter(v + 10);
  Meter abs() => Meter(v + 11);
  Meter get sign => Meter(12);
  bool get isEven => v.isOdd;
  int compareTo(num o) => 13;
  String toRadixString(int radix) => 'r$radix';
}

/// Only `*`: the others are those of `int`, with their special types.
extension type Some(int v) implements int {
  Some operator *(Some o) => Some(v * o.v);
}

/// The operators of the extension type that it implements.
extension type Deep(Meter v) implements Meter {
  Deep operator -(int o) => Deep(Meter(v.v + o));
}

/// The result has nothing to do with numbers.
extension type Odd(int v) implements int {
  String operator +(Object? o) => '$v+$o';
  bool operator -(double o) => o == 1.0;
}

class Box {
  Meter field = Meter(1);
  static Meter shared = Meter(2);
  Meter _hidden = Meter(3);
  Meter get property => _hidden;
  set property(Meter m) => _hidden = m;
  Meter operator [](int i) => Meter(i);
  void operator []=(int i, Meter m) => print('[$i] = ${m.v}');
}

T twice<T extends Meter>(T m) {
  final Meter sum = m + m;
  print('bound ${sum.v}');
  return m;
}

void operators() {
  final m = Meter(5);
  Meter a = m + Meter(1);
  Meter b = m - 1;
  Meter c = m * 2.5;
  String d = m / 2;
  Meter e = m ~/ 2;
  List<int> f = m % 3;
  print([a, b, c, d, e, f]);
  print([m & 4, m | 2, m ^ 1, m << 2, m >> 1, m >>> 1]);
  print([m < 1, m <= 5, m > 9, m >= 9, -m, ~m]);
  Meter g = m.remainder(2);
  Meter h = m.clamp(0, 1);
  Meter i = m.abs();
  print([g, h, i, m.sign, m.isEven, m.compareTo(1), m.toRadixString(2)]);
  print([m.v + 1, (m as int) + 1, m == 5, m.hashCode == 5.hashCode]);
}

void assignments() {
  var s = Meter(1);
  s += Meter(2);
  print(s);
  s -= 1;
  s *= 2;
  s ~/= 3;
  print(s);
  s &= 3;
  s |= 4;
  s ^= 5;
  s <<= 1;
  s >>= 1;
  s >>>= 1;
  print(s);
  s--;
  --s;
  print([s, s--, --s, s]);
  final l = [Meter(1)];
  l[0] += Meter(4);
  l[0]--;
  final map = <String, Meter>{'a': Meter(1)};
  map['a'] = map['a']! + Meter(1);
  print([l, map]);
  final box = Box();
  box.field += Meter(1);
  box.field--;
  Box.shared -= 1;
  Box.shared--;
  box.property += Meter(5);
  box.property--;
  box[3] += Meter(1);
  box[4]--;
  print([box.field, Box.shared, box.property]);
  Box? none = DateTime.now().year > 0 ? box : null;
  none?.field -= 2;
  print(none?.field);
}

void others() {
  Meter loops = Meter(0);
  for (var i = Meter(3); i < 0; i -= 1) {
    loops += i;
  }
  print(loops);
  final some = Some(6);
  int plus = some + 1;
  int rest = some % 4;
  double half = some + 0.5;
  num other = some + (1 as num);
  Some times = some * Some(7);
  int clamped = some.clamp(1, 3);
  print([plus, rest, half, other, times, clamped, some - 1, some.remainder(4)]);
  final deep = Deep(Meter(1));
  Meter up = deep + Meter(1);
  Deep down = deep - 4;
  print([up, down, deep * 3, deep < 0]);
  final odd = Odd(1);
  String text = odd + null;
  bool minus = odd - 1;
  print([text, odd + 1, minus, odd - 2]);
  twice(Meter(4));
  Object o = Meter(8);
  if (o is Meter) {
    Meter p = o + Meter(1);
    print(p);
  }
  int i = Meter(1);
  print([i + 1, i - 1, -i]);
  Meter? q = DateTime.now().year > 0 ? Meter(1) : null;
  print([q?.remainder(1), q?.abs(), q! + Meter(1)]);
}

/// The context of the argument: `o` is a `double` only for the members of `num`.
extension type Scale(double v) implements double {
  Scale operator +(num o) => Scale(v + o + 0.25);
  Scale operator -(int o) => Scale(v - o - 0.75);
  num operator *(Object o) => o is int ? 1 : 2;
  Scale operator -() => Scale(v * 10.5);
  Scale clamp(num a, num b) => Scale(v + 1);
  Scale floorToDouble() => Scale(-1.5);
  int round() => 42;
  bool get isNaN => true;
}

extension type Any<N extends num>(N v) implements num {
  Any<num> operator +(Any<N> o) => Any<num>(v - o.v);
  Any<N> operator %(num o) => this;
  Any<N> remainder(num o) => this;
  Any<N> clamp(num a, num b) => this;
}

void doubles() {
  var s = Scale(1.5);
  Scale a = s + 1;
  Scale b = s - 2;
  double c = -s;
  s += 2;
  print([
    a,
    b,
    c,
    s,
    s * 1,
    s.clamp(0, 1),
    s.floorToDouble(),
    s.round(),
    s.isNaN
  ]);
  s -= 1;
  s--;
  s++;
  print(s);
  double plain = Scale(2.5) / 2;
  print([plain, Scale(2.5) % 2, Scale(2.5) ~/ 2]);
  final any = Any<int>(7);
  Any<num> d = any + Any(2);
  Any<int> e = any % 2;
  Any<int> f = any.remainder(4);
  Any<int> g = any.clamp(1, 2);
  print([d, e, f, g, any - 1, any * 2, any * 1.5]);
  num n = any;
  print([n + 2, n % 2]);
}

void main() {
  operators();
  assignments();
  others();
  doubles();
}
