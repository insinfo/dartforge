import 'dart:async';

String named({int n = 11, int m = 12}) => '$n $m';
String order({int b = 12, int a = 11}) => '$a $b';
String positional(int a, [int b = 20]) => '$a $b';
String empty([int a = 5]) => '$a';
String leaves() => 'leaves';
String comes(int a, [int b = 7]) => '$a $b';
String more(int a, [int b = 3, int c = 4]) => '$a $b $c';
String wider(num a, [int b = 3]) => '$a $b';
String result([int a = 2]) => 's$a';
String needs(int a, int b) => 'needs now $a $b';
int asks({required int a}) => a;
void nothing(int a) {}
String object([K k = const K(name: 'b')]) => '$k';
String generic<T>(T a, [int b = 2]) => '$T $a $b';
String list({List<int> of = const [1, 2]}) => '$of';

class K {
  final String name;
  final int size;
  const K({this.name = 'a', this.size = 2});
  String toString() => 'K $name $size';
}

class C {
  int z;
  C({this.z = 40});
  C.at(this.z, [int more = 2]) {
    z += more;
  }
  static String of([int a = 2]) => 'of $a';
  static double must(int a) => a + 0.5;
  String toString() => '$runtimeType $z';
}

class D extends C {
  D({super.z});
  D.at(super.z, [super.more]) : super.at();
}

class Must {
  int z;
  Must(this.z);
  String toString() => 'Must $z';
}

class G<T> {
  final List<T> all;
  G.of(T a, [int n = 2]) : all = List.filled(n, a);
  factory G(T a, [int n = 2]) => G.of(a, n);
  String toString() => '$all';
}

mixin M {
  int field = C().z;
}

class A = C with M;

extension X on int {
  String plus([int a = 2]) => '${this + a}';
}

extension type T(int i) {
  T.of([int a = 2]) : i = a;
  String plus({int a = 2}) => '${i + a}';
}

final saved = <String, Object? Function()>{};
final parked = StreamIterator(calls());

Stream<String> calls() async* {}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

class E {
  String m({int k = 30}) => '$k';
}

Future<void> tick() async {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  await parked.moveNext();
  print('v2 ${out.join(', ')}; ${parked.current}');
}
