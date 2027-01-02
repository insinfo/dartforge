// Two arguments are wrong: one of a parameter with the keyword `covariant`, one of a
// parameter covariant by the class. The one that the error names depends on what the method
// does before it checks them: optional parameters, type parameters, an `async` or generator
// body and a closure that uses a parameter or `this` put the keyword first.
abstract class Both<T> {
  void plain(covariant String a, T b, int c);
  void opt(covariant String a, T b, int c, [int d]);
  void named(covariant String a, T b, int c, {int d});
  void gen<S>(covariant String a, T b, int c);
  void genOwn<S>(covariant String a, T b, S c);
  void genCov<S>(covariant S a, T b, int c);
  void captured(covariant String a, T b, int c);
  void capturedLocal(covariant String a, T b, int c);
  void innerLocal(covariant String a, T b, int c);
  Future<void> later(covariant String a, T b, int c);
  Iterable<int> lazy(covariant String a, T b, int c);
  Stream<int> stream(covariant String a, T b, int c);
}

class F implements Both<double> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class R<T> implements Both<T> {
  @override
  void plain(String a, T b, int c) {}
  @override
  void opt(String a, T b, int c, [int d = 1]) {}
  @override
  void named(String a, T b, int c, {int d = 1}) {}
  @override
  void gen<S>(String a, T b, int c) {}
  @override
  void genOwn<S>(String a, T b, S c) {}
  @override
  void genCov<S>(S a, T b, int c) {}
  @override
  void captured(String a, T b, int c) {
    void f() => print(a);
    f();
  }

  @override
  void capturedLocal(String a, T b, int c) {
    var x = 1;
    void f() => x++;
    f();
    print(x);
  }

  @override
  void innerLocal(String a, T b, int c) {
    for (var x = 1; x < 2; x++) {
      void f() => print(x);
      f();
    }
  }

  @override
  Future<void> later(String a, T b, int c) async {}
  @override
  Iterable<int> lazy(String a, T b, int c) sync* {}
  @override
  Stream<int> stream(String a, T b, int c) async* {}
}

String failing(Object? Function() f) {
  try {
    f();
    return 'ok';
  } on TypeError catch (e) {
    return '$e'.split(' of ').last;
  }
}

void calls(dynamic o) {
  print(o.runtimeType);
  print(
      'plain ${failing(() => o.plain(1, 'b', 2))} ${failing(() => o.plain(1, 'b', 'c'))}');
  print(
      'opt ${failing(() => o.opt(1, 'b', 2))} ${failing(() => o.opt(1, 'b', 2, 'd'))} ${failing(() => o.opt(1, 'b', 2, 3))}');
  print(
      'named ${failing(() => o.named(1, 'b', 2))} ${failing(() => o.named(1, 'b', 2, d: 'd'))} ${failing(() => o.named(1, 'b', 2, d: 3))}');
  print(
      'gen ${failing(() => o.gen<int>(1, 'b', 2))} ${failing(() => o.gen(1, 'b', 2))}');
  print(
      'genOwn ${failing(() => o.genOwn<int>(1, 'b', 2))} ${failing(() => o.genOwn<int>(1, 'b', 'c'))}');
  print(
      'genCov ${failing(() => o.genCov<String>(1, 'b', 2))} ${failing(() => o.genCov<String>(1, 1.5, 2))}');
  print('captured ${failing(() => o.captured(1, 'b', 2))}');
  print('capturedLocal ${failing(() => o.capturedLocal(1, 'b', 2))}');
  print('innerLocal ${failing(() => o.innerLocal(1, 'b', 2))}');
  print('later ${failing(() => o.later(1, 'b', 2))}');
  print('lazy ${failing(() => o.lazy(1, 'b', 2))}');
  print('stream ${failing(() => o.stream(1, 'b', 2))}');
  final t = o.plain;
  print('torn ${failing(() => t(1, 'b', 2))} ${failing(() => Function.apply(t, [
            1,
            'b',
            2
          ]))}');
}

void typed(Both<Object> o) {
  // Only the parameter covariant by the class is wrong, and only the written one.
  void Function(Object, Object, int) t = (o as dynamic).plain;
  print(
      'typed ${failing(() => t(1, 'b', 2))} ${failing(() => t('a', 'b', 2))} ${failing(() => t(1, 1.5, 2))}');
}

abstract class Small<T> {
  void f(covariant String a, T b, int c);
}

class Base {
  int inherited = 1;
  int method() => 1;
}

class This<T> extends Base implements Small<T> {
  int field = 1;
  @override
  void f(String a, T b, int c) {
    Object? g() => this;
    g();
  }
}

class Field<T> extends Base implements Small<T> {
  int field = 1;
  @override
  void f(String a, T b, int c) {
    Object? g() => field;
    g();
  }
}

class Calls<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    Object? g() => method();
    g();
  }
}

class Super<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    Object? g() => super.method();
    g();
  }
}

class Param<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    Object? g() => T;
    g();
  }
}

class Inferred<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    List<T> x = [];
    void g() {
      x = [];
    }

    g();
  }
}

class Static<T> extends Base implements Small<T> {
  static int s = 1;
  @override
  void f(String a, T b, int c) {
    Object? g() => s;
    g();
  }
}

class Nested<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    void g() {
      void h() => print(c);
      h();
    }

    if (c > 1) {
      g();
    }
  }
}

class Shadow<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    void g(int a) => print(a);
    g(1);
  }
}

class Late<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    late final x = a.length;
    print(x);
  }
}

class LateClosure<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    late final x = a.length;
    void g() => print(x);
    g();
  }
}

class Written<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    void g() {
      c = 2;
    }

    g();
  }
}

class Tear<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    final g = method;
    g();
  }
}

class Arrow<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) => [1].map((x) => x + c).toList();
}

/// Without asserts, nothing in the closure uses `a` or `this`.
class Assert<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    void g() {
      assert(a.isNotEmpty && this.hashCode != -1);
      assert(<T>[].isEmpty);
    }

    assert((() => a.isNotEmpty)());
    g();
  }
}

/// The type of `x` in the closure is the class's, promoted.
class Promoted<T> extends Base implements Small<T> {
  @override
  void f(String a, T b, int c) {
    final y = b;
    void g() {
      if (y is int) {
        final x = y;
        print(x);
      }
    }

    g();
  }
}

mixin M<T> implements Small<T> {
  @override
  void f(String a, T b, int c) {}
}

class Mixed = Object with M<double>;

void main() {
  calls(F());
  calls(R<double>());
  typed(F());
  typed(R<double>());
  for (final Small<Object> o in [
    This<double>(),
    Field<double>(),
    Calls<double>(),
    Super<double>(),
    Param<double>(),
    Inferred<double>(),
    Static<double>(),
    Nested<double>(),
    Shadow<double>(),
    Late<double>(),
    LateClosure<double>(),
    Written<double>(),
    Tear<double>(),
    Arrow<double>(),
    Assert<double>(),
    Promoted<double>(),
    Mixed()
  ]) {
    final dynamic d = o;
    print(
        '${o.runtimeType} ${failing(() => d.f(1, 'b', 2))} ${failing(() => d.f(1, 'b', 'c'))} ${failing(() => d.f('a', 'b', 'c'))} ${failing(() => o.f('a', 'b', 2))}');
  }
}
