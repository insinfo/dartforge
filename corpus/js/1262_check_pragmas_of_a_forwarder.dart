// What does not change with the level of optimization in a method that passes the call to
// `noSuchMethod`: the checks that a `dart2js` pragma of its own declaration asks for, its
// type and its default type arguments.
class M<T> {
  @pragma('dart2js:downcast:check')
  T one();

  @pragma('dart2js:parameter:check')
  void two(covariant String x);

  @pragma('dart2js:downcast:check')
  T get three;

  @override
  dynamic noSuchMethod(Invocation i) => 1;
}

class N<T> extends M<T> {}

abstract class Plain<T> {
  String s([T x]);
  String n({String x, int y});
  List<Type> types<X extends T, Y extends List<X>>();
}

abstract class Checked {
  String s([covariant String x]);
}

class Forwards<T> implements Plain<T> {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.memberName == #types ? i.typeArguments : '${i.positionalArguments}';
}

class Both extends Forwards<String> implements Checked {}

class Text implements Checked {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

void tried(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on TypeError {
    print('$name rejected');
  }
}

void main() {
  for (final m in [M<String>(), N<String>()]) {
    tried('one', () => m.one());
    tried('two', () {
      (m as dynamic).two(3);
      return null;
    });
    tried('three', () => m.three);
  }
  for (final Plain<Object> p in [Forwards<String>(), Forwards<int>(), Both()]) {
    print([p.s is String Function([Object?]), p.s is String Function([String?])]);
    print([p.n is String Function({String? x, int? y}), p.n is String Function({Object? x})]);
    final dynamic d = p;
    print(d.types());
    print(d.s is String Function([Object?]));
  }
  final s = Text().s;
  print([s is String Function([Object?]), s('b')]);
}
