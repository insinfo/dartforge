// ddc-wrong: dartdevc 3.6.2 and 3.14.5 give a method taken with `super` the type that the class of the object has for it (UP224), and `noSuchMethod` the type arguments that nobody wrote (UP225); the VM and dart2js are right.
// A function taken from `super.m` is that of the superclass: its type and what it checks
// do not come from the class of the object. A dynamic call that a generic method refuses
// has only the type arguments that somebody wrote.

class Base<T extends num> {
  T _n;
  Base(this._n);

  String read(String x) => 'Base $x';
  String both(T x) => 'both $x';
  String each<S extends num>([S? x]) => '$S $x';
}

class Child extends Base<int> {
  Child() : super(0);

  @override
  String read(Object? x) => 'Child $x';
  @override
  String each<S extends num>([Object? x]) => 'Child $S $x';

  dynamic get readAbove => super.read;
  dynamic get eachAbove => super.each;
  String Function([int?]) get instantiated => super.each;
  bool get same => super.both == both && super.read != read;

  /// Each element reads the method again.
  Iterable<Object> suspended() sync* {
    final f = super.read;
    yield f is String Function(Object?);
    yield super.read('later');
  }

  void store(dynamic x) => _n = x;
}

mixin Above on Base<int> {
  dynamic get mixed => super.read;
}

class Mixed = Child with Above;

class Last extends Mixed {
  @override
  String read(Object? x, [int more = 0]) => 'Last $x';
}

class Generic {
  String m<T extends num>(int x) => 'm $T $x';

  @override
  dynamic noSuchMethod(Invocation i) =>
      '${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}';
}

void show(Object? Function() body) {
  try {
    print(body());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  final c = Child();
  for (final Child o in [c, Mixed(), Last()]) {
    final dynamic f = o.readAbove;
    print([f is String Function(Object?), f is String Function(String)]);
    show(() => f('x'));
    show(() => f(1));
    final dynamic each = o.eachAbove;
    print([each is String Function<S extends num>([S?]), each is String Function<S extends num>([Object?]), each(), each<int>(1)]);
    show(() => each<String>('x'));
    print([o.instantiated(2), o.same, o.suspended().toList()]);
  }
  for (final Above o in [Mixed(), Last()]) {
    final dynamic f = o.mixed;
    print([f is String Function(Object?), f is String Function(String), f('x')]);
  }
  show(() {
    c.store(1.5);
    return 'stored';
  });
  print(c._n);

  final dynamic g = Generic();
  show(() => g.m(1, 2));
  show(() => g.m<int>(1, 2));
  show(() => g.m());
  show(() => g.m<int, int>(1));
  show(() => g.m(1, a: 2));
  show(() => g.m(1));
}
