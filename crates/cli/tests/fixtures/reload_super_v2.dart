import 'dart:async';

class B<T> {
  int? more;
  int field = 1;
  int accessors = 5;
  T? kept;
  String log = '';
  Object kind() => 0;
  String m() => 'B.m';
  String defaults([int a = 2]) => 'B2.defaults $a';
  String named({int a = 2, int b = 3}) => 'B2.named $a $b';
  String dropped() => 'B2.dropped';
  String required(int a, int b) => 'B2.required $a';
  String get becomes => 'B2.becomes';
  late int getter = 2;
  set setter(int v) => log = 'B2.setter $v';
  String operator +(int o) => 'B2+$o';
  String generic<U>(U u) => 'B2.generic $U';
  String toString() => 'B2';
}

class C<T> extends B<T> {
  String m() => 'C.m';
  int get accessors => 6;
  set accessors(int v) {}
}

mixin M on B<int> {
  String m() => 'M ${super.m()}';
}

class S extends C<int> {
  String kind() => 'S';
}

class A extends S with M {}

class D extends C<int> with M {}

abstract class I {
  String made();
}

class G implements I {
  Object? noSuchMethod(Invocation i) => 'G2';
}

abstract class F extends G {}

class H extends F {}

class E extends C<int> {
  int field = 100;
  String m() => 'E.m';
  String toString() => 'E';
}

final saved = <String, Object? Function()>{};
final parked = StreamIterator(Stream<String>.empty());

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '${e.runtimeType}';
  }
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

Future<void> tick() async {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  await parked.moveNext();
  print('v2 ${out.join(', ')}; ${parked.current}');
}
