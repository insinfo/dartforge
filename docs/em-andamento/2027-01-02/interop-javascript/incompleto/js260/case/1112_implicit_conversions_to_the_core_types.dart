// diverge-ddc: the message of a failed conversion of the web has the value.
// prod-follows-dart2js: the same message, without the library of a class.
// The places where a dynamic value becomes one of the core types with no `as`: variables, arguments,
// results, conditions, patterns, elements, covariant members, and the answer of `noSuchMethod`.
abstract class Shape {
  int get sides;
  String? name(num scale);
  set width(double value);
  bool operator <(Shape other);
}

class Ghost implements Shape {
  final dynamic answer;
  Ghost(this.answer);
  @override
  noSuchMethod(Invocation invocation) => answer;
}

class Box<T> {
  T value;
  Box(this.value);
  void put(T value) => this.value = value;
}

class Animal {
  void feed(covariant num amount, [covariant String? food]) => print('animal $amount $food');
  void named({covariant bool? loud}) => print('animal $loud');
}

class Cat extends Animal {
  @override
  void feed(int amount, [String? food = 'fish']) => print('cat $amount $food');
  @override
  void named({bool? loud = false}) => print('cat $loud');
}

class Field {
  covariant num size = 0;
  late String label;
  static bool open = false;
}

class Small extends Field {
  @override
  int size = 1;
}

int result(dynamic v) => v;
String? arrow(dynamic v) => v;
double block(dynamic v) {
  return v;
}

Future<num> later(dynamic v) async => await v;

void take(int a, [double b = 0, String? c]) => print('$a $b $c');

void attempt(String what, void Function() body) {
  try {
    body();
  } on TypeError catch (e) {
    print('$what TypeError <$e>');
  }
}

Future<void> main() async {
  final List<dynamic> values = [1, 2.5, 'text', true, null];
  for (final v in values) {
    print('== $v');
    attempt('int', () { int x = v; print(x); });
    attempt('int?', () { int? x = v; print(x); });
    attempt('double', () { double x = v; print(x); });
    attempt('double?', () { double? x = v; print(x); });
    attempt('num', () { num x = v; print(x); });
    attempt('num?', () { num? x = v; print(x); });
    attempt('String', () { String x = v; print(x); });
    attempt('String?', () { String? x = v; print(x); });
    attempt('bool', () { bool x = v; print(x); });
    attempt('bool?', () { bool? x = v; print(x); });
    attempt('if', () { if (v) print('yes'); else print('no'); });
    attempt('!', () => print(!v));
    attempt('&&', () => print(v && true));
    attempt('result', () => print(result(v)));
    attempt('arrow', () => print(arrow(v)));
    attempt('block', () => print(block(v)));
    attempt('argument', () => take(v));
    attempt('optional', () => take(1, v, v));
    attempt('list', () => print(<int>[v, ...<dynamic>[v]]));
    attempt('map', () => print(<String, num>{v: v}));
    attempt('index', () => print('abcdef'[v]));
    attempt('for', () { for (int i = v; i < 2; i++) print(i); });
    attempt('for in', () { for (final String s in <dynamic>[v]) print(s); });
    attempt('covariant', () { Animal a = Cat(); a.feed(v, v); });
    attempt('covariant named', () { Animal a = Cat(); a.named(loud: v); });
    attempt('field', () { Field f = Small(); f.size = v; print(f.size); });
    attempt('late', () { final f = Field(); f.label = v; print(f.label); });
    attempt('static', () { Field.open = v; print(Field.open); });
    attempt('generic', () { Box<num> b = Box<int>(1); b.put(v); print(b.value); });
    attempt('generic field', () { Box<Object?> b = Box<String>(''); b.value = v; print(b.value); });
    final Shape ghost = Ghost(v);
    attempt('getter', () => print(ghost.sides));
    attempt('method', () => print(ghost.name(1)));
    attempt('operator', () => print(ghost < ghost));
    attempt('setter', () { ghost.width = v; print('written'); });
    try {
      print(await later(v));
      print(await later(Future<dynamic>.value(v)));
    } on TypeError catch (e) {
      print('async TypeError <$e>');
    }
  }
}
