// `super` in a generator, and next to a field read or to members and parameters with
// names like those that the compiler makes, and in a mixin that is applied twice.
class A {
  int f() => 10;

  void log(Object? v) => print('log $v');

  int field = 0;

  int get value => 1;
}

class B extends A {
  final int _x;

  B(this._x);

  int result() => _x + super.f();

  void both() {
    super.log(_x);
    super.field = _x;
    print(super.field);
  }

  Iterable<int> written() sync* {
    yield super.field = super.field = _x + super.f();
    yield super.field;
  }
}

// A field read that a generator repeats, without `super`.
class Box {
  final int _value;

  Box(this._value);

  Iterable<int> values() {
    late final x = _value;
    Iterable<int> read() sync* {
      yield x;
    }

    return read();
  }
}

class Names extends A {
  int t$super0() => 99;

  Iterable<int> values() sync* {
    yield super.f();
  }
}

mixin M {
  Iterable<bool> values(int M$m, int t$home) sync* {
    yield M$m == 1;
    yield t$home == 2;
    yield super.toString().isNotEmpty;
  }
}

class C with M {}

class Message {
  String text() => r't$home.prototype.t$super0 t$home.prototype["super 0"]';
}

// The initializers of a mixin with two copies start above the copy that they are in.
mixin Late on A {
  late final int saved = super.value;

  late final List<int> several = (() sync* {
    yield super.value;
    yield super.value + 1;
  })().toList();

  Iterable<int> all() sync* {
    yield super.value;
    yield saved;
  }
}

mixin Times on A {
  late final int kept = super.value;

  late int set;

  @override
  int get value => super.value * 10;

  Iterable<int> all() sync* {
    yield super.value;
    yield kept;
    yield set;
  }
}

class LateOnce extends A with Late {}

class LateTwice extends LateOnce with Late {}

class TimesOnce extends A with Times {}

class TimesTwice extends TimesOnce with Times {}

abstract class View {
  int? get held;
}

class Fixed implements View {
  @override
  int? get held => 10;
}

mixin Step on View {
  @override
  int? get held => super.held! + 1;

  late final int? previous = super.held;
}

class Seven extends Fixed with Step {}

class Eight extends Seven with Step {}

// A class that is a mixin too: here and there, each with its own `super`.
class Root {
  @override
  String toString() => 'root';
}

mixin class Both {
  Iterable<String> texts() sync* {
    yield super.toString();
  }

  @override
  String toString() => 'both';
}

class FromRoot extends Root with Both {}

class FromBoth extends Both {
  @override
  Iterable<String> texts() sync* {
    yield* super.texts().map((t) => t == 'both' ? 'own' : 'object');
    yield super.toString();
  }
}

// The `call` of the superclass.
class Twice {
  T call<T>(T x, [T? other]) => other ?? x;
}

class Calls extends Twice {
  Iterable<Object> values() sync* {
    yield super(1);
    yield super<num>(1, 2.5);
  }

  String plain() => super('plain');

  @override
  T call<T>(T x, [T? other]) => throw 'not this one';
}

// Parameters with the names that come from those of classes.
mixin class Kept$ {
  Iterable<String> read(int t$home$L$$1218_names_of_the_helpers_for_super$Kept, int t$home$L$$1218_names_of_the_helpers_for_super$Kept$$m) sync* {
    yield super.toString();
  }
}

class FromKept extends Root with Kept$ {}

mixin Copied on A {
  late final int Function(int, int) read =
      (int CopiedTwice$mixin0$copy, int t$copy$CopiedTwice$mixin0$copy$m) =>
          super.value + CopiedTwice$mixin0$copy + t$copy$CopiedTwice$mixin0$copy$m;
}

class CopiedOnce extends A with Copied {}

class CopiedTwice extends CopiedOnce with Copied {}

// A getter of the superclass that is the list or the index of a read: read once, also
// when the element is null.
class Counted {
  int n = 0;

  int get index {
    n++;
    return 0;
  }

  List<int?> get items {
    n++;
    return <int?>[null];
  }
}

class Reads extends Counted {
  Iterable<Object?> each(List<int?> list) sync* {
    yield list[super.index];
    yield super.items[0];
    yield super.items[super.index];
    yield super.items is Object?;
    yield n;
  }

  List<Object?> plain(List<int?> list) =>
      [list[super.index], super.items[0], super.items[super.index], super.items is Object?, n];
}

void main() {
  print(B(2).result());
  B(3).both();
  print(B(4).written().toList());
  print(Box(42).values().single);
  final n = Names();
  print(n.values().single);
  print(n.t$super0());
  final dynamic d = n;
  print(d.t$super0());
  print(C().values(1, 2).toList());
  print(Message().text());
  for (final Late l in [LateOnce(), LateTwice()]) {
    print([l.saved, l.several, l.all().toList()]);
  }
  for (final Times t in [TimesOnce(), TimesTwice()]) {
    t.set = 5;
    print([t.kept, t.value, t.all().toList()]);
  }
  print([for (final Step s in [Seven(), Eight()]) ...[s.held, s.previous]]);
  print(FromRoot().texts().toList());
  print(FromBoth().texts().toList());
  print([Calls().plain(), ...Calls().values()]);
  print(FromKept().read(1, 2).single);
  print([CopiedOnce().read(1, 20), CopiedTwice().read(2, 30)]);
  print(Reads().each(<int?>[null]).toList());
  print(Reads().plain(<int?>[null]));
}
