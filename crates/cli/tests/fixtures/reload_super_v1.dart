// Closures and a suspended body of the first version use `super` after the edit of the
// superclass.
import 'dart:async';

class B<T> {
  int left = 9;
  int field = 1;
  int accessors = 5;
  T? kept;
  String log = '';
  Object kind() => 0;
  String m() => 'B.m';
  String defaults([int a = 1]) => 'B.defaults $a';
  String named({int a = 1}) => 'B.named $a';
  String dropped([int a = 1]) => 'B.dropped';
  String gone() => 'B.gone';
  String required(int a) => 'B.required $a';
  String becomes() => 'B.becomes';
  int get getter => 1;
  set setter(int v) => log = 'B.setter $v';
  String operator +(int o) => 'B+$o';
  String generic<U>(U u) => 'B.generic $U';
  String toString() => 'B';
}

class C<T> extends B<T> {}

mixin M on B<int> {
  String m() => 'M ${super.m()}';
  Map<String, Object? Function()> ofMixin() => {
        'mixin m': () => super.m(),
        'mixin defaults': () => super.defaults(),
        'mixin field': () => super.field,
        'mixin kind': () => super.kind(),
      };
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
  Object? noSuchMethod(Invocation i) => 'G';
}

abstract class F extends G {}

class H extends F {
  Object? Function() get saved => () => super.made();
}

class E extends C<int> {
  int field = 100;
  String m() => 'E.m';
  String toString() => 'E';
  Map<String, Object? Function()> all() => {
        'm': () => super.m(),
        'defaults': () => super.defaults(),
        'named': () => super.named(),
        'dropped': () => super.dropped(),
        'gone': () => super.gone(),
        'required': () => super.required(2),
        'becomes': () => super.becomes(),
        'getter': () => super.getter,
        'field': () => super.field,
        'left': () => super.left,
        'accessors': () => super.accessors,
        'setter': () {
          super.setter = 3;
          return log;
        },
        '+': () => super + 4,
        'generic': () => super.generic<int>(1),
        'tear-off': () => (super.m)(),
        'toString': () => super.toString(),
        'kept': () => super.kept = 7,
      };

  Stream<String> parked() async* {
    while (true) {
      yield '${super.m()} ${super.defaults()} ${super.field} ${super.getter}';
    }
  }
}

final e = E();
final saved = <String, Object? Function()>{
  ...e.all(),
  ...D().ofMixin(),
  'A kind': A().ofMixin()['mixin kind']!,
  'forwarded': H().saved,
};
final parked = StreamIterator(e.parked());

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
  print('v1 ${out.join(', ')}; ${parked.current}');
}
