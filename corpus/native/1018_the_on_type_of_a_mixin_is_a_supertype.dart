// The `on` types of a mixin are superinterfaces of it: a class that implements the
// mixin is one of them in every test, cast, generic argument and call.
class A {
  String who() => 'A';
}

abstract interface class Named {
  String get name;
}

mixin M on A {
  int get m => 1;
}

mixin Both on A, Named {
  String get both => '${who()} $name';
}

mixin Over on M {}

class C implements M {
  @override
  String who() => 'C';
  @override
  int get m => 2;
}

class Base {}

class D extends Base implements Both {
  @override
  String who() => 'D';
  @override
  String get name => 'd';
  @override
  String get both => 'own';
}

class E extends Base implements Over {
  @override
  String who() => 'E';
  @override
  int get m => 3;
}

class F extends A with M {}

class G extends F with Over {
  @override
  String who() => 'G';
}

class H extends A implements Named {
  @override
  String get name => 'h';
}

class I extends H with Both {
  @override
  String who() => 'I';
}

class J implements C {
  @override
  String who() => 'J';
  @override
  int get m => 4;
}

bool isIt<T>(Object? x) => x is T;

T cast<T>(Object? x) => x as T;

String classify(A x) => switch (x) { Named(:final name) => 'named $name', M() => 'm', A() => 'a' };

String call(A x) => x.who();

String callDynamic(dynamic x) => x.who() as String;

void main() {
  final all = <Object?>[A(), C(), Base(), D(), E(), F(), G(), H(), I(), J(), null, 1];
  for (final x in all) {
    print([x is A, x is M, x is Named, x is Both, x is Over, isIt<A>(x), isIt<M>(x),
      isIt<Named>(x), isIt<Both>(x), isIt<Over>(x), isIt<A?>(x)]);
    if (x is A) print([classify(x), call(x), callDynamic(x)]);
    try {
      print(cast<A>(x).who());
    } on TypeError {
      print('refused');
    }
  }
  print(all.whereType<A>().length);
  print(all.whereType<Named>().length);
  final List<Object?> list = <A>[];
  for (final x in all) {
    try {
      list.add(x);
    } on TypeError {
      print('not in the list');
    }
  }
  print([for (final x in list) call(x as A)]);
  for (final e in <Object>[C(), D(), Base()]) {
    try {
      throw e;
    } on A catch (a) {
      print('caught ${a.who()}');
    } catch (_) {
      print('another');
    }
  }
}
