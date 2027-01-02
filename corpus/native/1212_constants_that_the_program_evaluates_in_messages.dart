// Constants whose value takes an operation, a conversion or a type: each one is a single
// object, in the isolate that made it and in the one that receives it.
import 'dart:isolate';

const half = 0.5;
const word = 'word';
typedef Number = num;

class K {
  final Object? a;
  final Object? b;
  const K(this.a, [this.b]);
  const K.of(int Function(int) f) : a = f, b = null;
  String toString() => 'K($a, $b)';
}

class G<T> {
  const G();
  G.named();
}

T same<T>(T x) => x;

const alias = same;
int one<T>(T x) => 1;
int two<T>(T x) => 2;

class Calls {
  final int Function(int) call;
  final double d;
  const Calls(this.call, this.d);
}

class C {
  static const g = one;
  static Calls make() => const Calls(g, 1.0 + 2.0);
}

class D {
  static const g = two;
  static Calls make() => const Calls(g, 1.0 + 2.0);
}

class A {
  static T own<T>(T x) => x;
  static List<Object> all() => const [K(own<int>), K.of(own)];
}

class B {
  static T own<T>(T x) => x;
  static List<Object> all() => const [K(own<int>), K.of(own)];
}

List<Object> constants() => [
  const K(half + 1.0),
  const K(3 / 2, 7.5 % 2.0),
  const K(half > 0.25 ? 'more' : 'less', !(half == 1.5)),
  const K(word.length, '$half of $word'),
  const K(half is int, (half as Object) is! Number),
  const K(identical(half, 0.5), identical(word, 1)),
  const K(G<int>, Number),
  const K(same<int>, G<int>.named),
  const <Object>[if (half > 0.25) word else 1, ...?(half < 0.25 ? null : [half * 2])],
  const {word: half * 4, if (half == 0.5) 'k': -(half + 2)},
  const {word, ~3, 1.5 ~/ 0.5},
  const (half * 8, name: half < 1),
  const K(1 << 3 | 1, half == 0.5 && word != 'x'),
];

const int Function(int) instance = same;

void main() async {
  const local = half * 6;
  List<Object> more() => [const K(local + 1), const K(instance), const [instance, local]];
  final here = [...constants(), ...more()];
  for (final c in here) {
    print(c);
  }
  List<bool> compare(List<Object> a, List<Object> b) => [for (var i = 0; i < a.length; i++) identical(a[i], b[i])];
  print(compare(here, [...constants(), ...more()]));
  print(identical(here[0], const K(1.5)));
  print(compare(A.all(), B.all()));
  print(compare(await Isolate.run(() => [...constants(), ...more()]), here));
  final port = ReceivePort();
  port.sendPort.send(here);
  print(compare(await port.first as List<Object>, here));

  // A constant that names a generic function: what the context makes of it is another one.
  print('${C.make().call(0)} ${D.make().call(0)}');
  const (int Function(int), double) doubled = (alias, 1.0 + 2.0);
  const (String Function(String), double) other = (alias, 1.0 + 2.0);
  print('${doubled.$1 is int Function(int)} ${other.$1 is String Function(String)}');
  const (int Function(int), int) c = (alias, 1);
  const (String Function(String), int) d = (alias, 1);
  print('${c.$1 is int Function(int)} ${d.$1 is String Function(String)}');
  const inner = same;
  const (int Function(int), int) e = (inner, 1);
  const (String Function(String), int) f = (inner, 1);
  print('${e.$1 is int Function(int)} ${f.$1 is String Function(String)}');
}
