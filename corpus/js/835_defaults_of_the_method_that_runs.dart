// An omitted optional argument has the default of the method that runs, not the one of the
// interface: through an interface, `dynamic`, a tear-off, `super` and `Function.apply`, with few or
// many implementations, and with a class that answers through `noSuchMethod`.
abstract class I {
  int pos(int x, [int a = 1, String b = 'i']);
  int named(int x, {int a = 1, String b = 'i'});
  T same<T>(T x, [T? y]);
  double real([double d = 1.5]);
}

class A implements I {
  int pos(int x, [int a = 10, String b = 'aa']) => x + a + b.length;
  int named(int x, {int a = 10, String b = 'aa'}) => x + a + b.length;
  T same<T>(T x, [T? y]) => y ?? x;
  double real([double d = 2.25]) => d;
}

class B extends A {
  int pos(int x, [int a = 100, String b = 'bbb']) => super.pos(x) + super.pos(x, a) + super.pos(x, a, b);
  int named(int x, {String b = 'bbb', int a = 100, int c = 7}) =>
      super.named(x) + super.named(x, a: a) + super.named(x, b: b) + c;
  double real([double d = 3.25]) => d + super.real();
}

class C implements I {
  int pos(int x, [int a = 1000, String b = 'cccc', int c = 5]) => x + a + b.length + c;
  int named(int x, {int a = 1000, String b = 'cccc'}) => x + a + b.length;
  T same<T>(T x, [T? y]) => x;
  double real([double d = 4.25]) => d;
}

class D implements I {
  int pos(int x, [int a = 10000, String b = '']) => x + a + b.length;
  int named(int x, {int a = 10000, String b = ''}) => x + a + b.length;
  T same<T>(T x, [T? y]) => x;
  double real([double d = 5.25]) => d;
}

class E implements I {
  int pos(int x, [int a = -1, String b = 'e']) => x + a + b.length;
  int named(int x, {int a = -1, String b = 'e'}) => x + a + b.length;
  T same<T>(T x, [T? y]) => x;
  double real([double d = 6.25]) => d;
}

class F implements I {
  int pos(int x, [int a = -2, String b = 'ff']) => x + a + b.length;
  int named(int x, {int a = -2, String b = 'ff'}) => x + a + b.length;
  T same<T>(T x, [T? y]) => x;
  double real([double d = 7.25]) => d;
}

/// Few implementations, one through `noSuchMethod`.
abstract class J {
  int calc(int x, [int step = 10, int? none]);
  int named(int x, {int step = 10, bool on = true});
}

class K implements J {
  int calc(int x, [int step = 100, int? none]) => x + step + (none ?? 0);
  int named(int x, {int step = 100, bool on = false}) => on ? x : x + step;
}

class Mock implements J {
  final log = <String>[];
  @override
  dynamic noSuchMethod(Invocation i) {
    final names = {for (final e in i.namedArguments.entries) '${e.key}': e.value};
    log.add('${i.positionalArguments} ${names.length}'
        ' ${names['Symbol("step")']} ${names['Symbol("on")']}');
    return 0;
  }
}

void all(I i) {
  final dynamic d = i;
  final pos = i.pos;
  final named = i.named;
  final Function f = i.pos;
  print([
    i.pos(1), i.pos(1, 2), i.pos(1, 2, 'x'), //
    d.pos(1), d.pos(1, 2), pos(1), pos(1, 2), f(1),
    Function.apply(i.pos, [1]), Function.apply(f, [1, 2]),
  ]);
  print([
    i.named(1), i.named(1, a: 2), i.named(1, b: 'x'), i.named(b: 'x', 1), i.named(1, b: 'x', a: 2), //
    d.named(1), d.named(1, b: 'x'), named(1), named(1, a: 2),
    Function.apply(i.named, [1]), Function.apply(d.named, [1], {#b: 'xyz'}),
  ]);
  print([i.same(1), i.same<int>(1, 2), i.same('a', 'b'), i.real(), i.real(2.5), d.real()]);
}

void main() {
  for (final i in <I>[A(), B(), C(), D(), E(), F()]) {
    all(i);
  }
  final mock = Mock();
  for (final j in <J>[K(), mock]) {
    final dynamic d = j;
    print('${j.calc(5)} ${j.calc(5, 6)} ${j.calc(5, 6, 7)} ${d.calc(5)} ${j.calc.call(5)}');
    print('${j.named(5)} ${j.named(5, on: true)} ${j.named(5, step: 9)} ${d.named(5)}');
    final f = j.calc;
    final g = j.named;
    print('${f(5)} ${g(5)} ${Function.apply(j.calc, [5])}');
  }
  mock.log.forEach(print);
}
