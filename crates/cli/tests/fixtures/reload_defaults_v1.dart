// Calls that leave arguments out, in closures and in a suspended body of the first version,
// after the edit of the default values.
import 'dart:async';

String named({int n = 1, int m = 2}) => '$n $m';
String order({int a = 1, int b = 2}) => '$a $b';
String positional(int a, [int b = 2]) => '$a $b';
String empty([int? a]) => '$a';
String leaves([int a = 1]) => 'leaves $a';
String comes(int a) => '$a';
String more(int a, [int b = 2]) => '$a $b';
String wider(int a, [int b = 2]) => '$a $b';
int result([int a = 1]) => a;
String needs(int a, [int b = 1]) => 'needs $a $b';
int asks({int a = 1}) => a;
void nothing([int a = 1]) {}
String object([K k = const K()]) => '$k';
String generic<T>(T a, [int b = 1]) => '$T $a $b';
String list({List<int> of = const [1]}) => '$of';

class K {
  final String name;
  final int size;
  const K({this.name = 'a', this.size = 1});
  String toString() => 'K $name $size';
}

class C {
  int z;
  C({this.z = 4});
  C.at(this.z, [int more = 1]) {
    z += more;
  }
  static String of([int a = 1]) => 'of $a';
  static double must([int a = 1]) => a + 0.5;
  String toString() => '$runtimeType $z';
}

class D extends C {
  D({super.z});
  D.at(super.z, [super.more]) : super.at();
}

class Must {
  int z;
  Must([this.z = 1]);
  String toString() => 'Must $z';
}

class G<T> {
  final List<T> all;
  G.of(T a, [int n = 1]) : all = List.filled(n, a);
  factory G(T a, [int n = 1]) => G.of(a, n);
  String toString() => '$all';
}

mixin M {
  int field = C().z;
}

class A = C with M;

extension X on int {
  String plus([int a = 1]) => '${this + a}';
}

extension type T(int i) {
  T.of([int a = 1]) : i = a;
  String plus({int a = 1}) => '${i + a}';
}

final saved = <String, Object? Function()>{};
final parked = StreamIterator(calls());

Stream<String> calls() async* {
  while (true) {
    yield '${named()} ${positional(1)} ${C()} ${K()}';
  }
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

void main() {
  print('main');
  saved['named'] = () => named();
  saved['one'] = () => named(m: 5);
  saved['order'] = () => order(b: 9);
  saved['positional'] = () => positional(1);
  saved['empty'] = () => empty();
  saved['leaves'] = () => leaves();
  saved['leaves 2'] = () => leaves(2);
  saved['comes'] = () => comes(1);
  saved['more'] = () => more(1);
  saved['wider'] = () => wider(1);
  saved['result'] = () {
    final Object r = result();
    return r;
  };
  saved['needs'] = () => needs(1);
  saved['asks'] = () => 'asks ${asks()}';
  saved['static'] = () => 'static ${C.must().floor()}';
  saved['void'] = () {
    nothing();
    return 'void';
  };
  saved['must'] = () => Must();
  saved['object'] = () => object();
  saved['generic'] = () => generic<num>(1);
  saved['list'] = () => list();
  saved['K'] = () => K(name: 'c');
  saved['C'] = () => C();
  saved['C.at'] = () => C.at(1);
  saved['C.of'] = () => C.of();
  saved['D'] = () => D();
  saved['D.at'] = () => D.at(1);
  saved['G'] = () => G<num>(1);
  saved['G.of'] = () => G<num>.of(1);
  saved['A'] = () => '${A()} ${A().field}';
  saved['X'] = () => 4.plus();
  saved['T'] = () => T(4).plus();
  saved['T.of'] = () => T.of();
  saved['member'] = () => saved.length > 0 ? E().m() : '';
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

class E {
  String m({int k = 3}) => '$k';
}

Future<void> tick() async {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  await parked.moveNext();
  print('v1 ${out.join(', ')}; ${parked.current}');
}
