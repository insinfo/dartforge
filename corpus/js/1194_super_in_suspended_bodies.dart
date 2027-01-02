// `super` in an `async` body, in a generator, in the closures of both and in a `late`
// local that a generator reads: in a class, in a constructor, in a mixin applied twice
// and in a class used as a mixin.
class A {
  int n = 7;
  int operator [](int i) => 10 + i;
  void operator []=(int i, int v) => print('A set $i $v');
  int operator -() => 1;
  int operator ~() => 2;
  int operator +(Object? x) => 30;
  int get v => 3;
  set v(int x) => print('A v $x');
  int m(int x, [int y = 0]) => x + y + 100;
  T same<T>(T x) => x;
  int Function() get g => () => n;
  dynamic get probe => (Object? o) => identical(this, o);
  @override
  String toString() => 'A';
}

class B extends A {
  int k = 0;
  @override
  int operator [](int i) => 20 + i;
  @override
  int get v => 4;
  @override
  int m(int x, [int y = 0]) => x + y + 200;

  B();
  B.named(int z) {
    super.v = z;
    k = super.g() + super.m(z) + -super;
  }

  Iterable<int> lateRead() {
    late final x = super[2] + super.v;
    Iterable<int> read() sync* {
      yield x;
    }

    return read();
  }
}

mixin M on A {
  Future<int> plain() async => super[1];
  Future<int> closure() async {
    final f = () => super[2] + super.g();
    return f();
  }

  Future<String> text() async {
    String g() => super.toString();
    return g();
  }

  Future<int> waited() async {
    await null;
    return super[3] + super.v + super.m(1) + super.m(1, super.m(2));
  }

  Iterable<Object?> made() sync* {
    yield super.v;
    yield super.m(2);
    yield -super;
    yield ~super;
    yield super + 1;
    yield super == this;
    yield super.same<String>('x');
    yield super.g();
    yield super.probe(this);
    final f = super.m;
    yield f(3);
    late final x = super.v + 1;
    Iterable<int> inner() sync* {
      yield x + super.v;
    }

    yield* inner();
  }

  Future<void> write() async {
    await null;
    super.v = 5;
    super.v += 2;
    super[1] = 6;
    print(super[1]++);
  }

  Stream<int> events() async* {
    yield [1, 2].map((i) => super[i]).first;
  }

  Iterable<int> late() sync* {
    late final list = [for (var i = 0; i < 2; i++) super[i]];
    final read = () => list;
    yield* read();
  }
}

class C extends B with M {}

class D extends A with M {
  @override
  int get v => 1000;
  @override
  int operator [](int i) => 2000 + i;
}

class E extends D with M {}

mixin class P {
  Future<String> t() async {
    await null;
    return super.toString();
  }
}

class Q extends A with P {}

Future<void> main() async {
  for (final c in <M>[C(), D(), E()]) {
    print(await c.plain());
    print(await c.closure());
    print(await c.text());
    print(await c.waited());
    print(c.made().toList());
    await c.write();
    print(await c.events().toList());
    print(c.late().toList());
  }
  final b = B.named(2);
  print(b.k);
  print(b.lateRead().toList());
  print(await Q().t());
  print((await P().t()).isNotEmpty);
}
