// A closure of an extension member keeps `this` next to what it captures. The
// receiver may be a number or a `bool`, which the member has without a box, and
// the closure may be nested, generic, `async` or a generator.
import 'dart:async';
import 'dart:typed_data';

extension OnDouble on double {
  double Function(double) plus(double a) => (x) => this + a + x;
  void Function() unused(List<Object?> out) => () => out.add('no receiver');
  List<double> scaled(List<int> values) => [for (final v in values) (() => this * v)()];
  List<double Function()> perTurn() {
    final out = <double Function()>[];
    for (var i = 1; i < 4; i++) {
      out.add(() => this * i);
    }
    return out;
  }

  double Function() lateLocal(int k) {
    late final double doubled = this * k;
    late int count;
    count = k + 1;
    return () => doubled + count + this;
  }

  double Function() assigned() {
    var sum = 0.5;
    void add(double x) => sum += x + this;
    final again = add;
    again(1);
    add(2);
    return () => sum += this;
  }

  double Function(int) Function(double) nested(bool minus) =>
      (a) => (b) => minus ? this - a - b : this + a + b;
  T Function<T>(T Function(double)) generic(double? a) => <T>(f) => f(this + (a ?? 0.25));
  Future<double> Function(double) later(int k) => (x) async {
        await null;
        return this * k + x;
      };
  Iterable<double> Function() each(List<double> more) => () sync* {
        yield this;
        for (final m in more) {
          yield this + m;
        }
      };
  Stream<double> Function() stream(int n) => () async* {
        for (var i = 0; i < n; i++) {
          yield this + i;
        }
      };
  Future<double> asyncMember(double a) async {
    await null;
    final f = (double x) => this + a + x;
    return f(1);
  }

  Iterable<double> member(int n) sync* {
    final f = (int i) => this * i + n;
    for (var i = 0; i < n; i++) {
      yield f(i);
    }
  }

  double caught(Object? thrown) {
    try {
      throw thrown ?? 'none';
    } catch (e, s) {
      final f = () => '$e'.length + this + (s.toString().isEmpty ? 1 : 0);
      return f();
    }
  }
}

extension OnNullableDouble on double? {
  Object? Function() orElse(double other) => () => this ?? other;
}

extension OnInt on int {
  int Function(int) plus(int a) => (x) => this + a + x;
  Iterable<int> Function() upTo(int step) => () sync* {
        for (var i = 0; i < this; i += step) {
          yield i;
        }
      };
  List<int> Function() both(bool twice, double d) => () => [this, if (twice) this, d.toInt()];
}

extension OnPair on Float64x2 {
  Float64x2 Function() plus(Float64x2 a, double k) => () => this + a.scale(k);
}

extension OnNum on num {
  num Function() times(num a) => () => this * a;
}

extension OnBool on bool {
  bool Function() and(bool a) => () => this && a;
  String Function(Object?) Function() text(String a) => () => (b) => '$this $a $b';
}

extension OnString on String {
  String Function() twice(int n) => () => this * n;
}

extension OnValue<T> on T {
  (T, U) Function() pair<U>(U other) => () => (this, other);
  bool Function(Object?) same(int n) => (o) => o is T && n > 0;
}

extension type Meters(double value) {
  double Function(double) plus(double a) => (x) => value + a + x;
  Meters Function() scaled(int k) => () => Meters(value * k);
}

extension type Flag(bool value) {
  Object Function() Function() show(int k) => () => () => '$value $k';
}

extension type Id(int value) implements int {
  Future<int> Function() next(int step) => () async => this + step;
}

// The same places without an extension: parameters, loop variables, `late`,
// nullable values and closures inside closures.
Object? Function() places(int i, double d, bool b, double? n, {num? m, double e = 0.75}) {
  late double unset;
  if (b) unset = d * 2;
  for (final x in [i, i + 1]) {
    for (double y = d; y < d + 2; y++) {
      if (x > i && y > d) return () => () => [i, d, b, n, m, e, x, y, b ? unset : null];
    }
  }
  return () => null;
}

class Box {
  Box(this.v);
  final double v;
  double Function() Function() twice(double a) => () => () => v + a;
}

Future<void> main() async {
  final out = <Object?>[];
  print((1.3).plus(2.25)(0.25));
  (1.3).unused(out)();
  print(out);
  print((1.3).scaled([1, 2, 3]));
  print([for (final f in (0.3).perTurn()) f()]);
  print((1.3).lateLocal(3)());
  final sum = (1.3).assigned();
  print('${sum()} ${sum()}');
  print('${(1.3).nested(true)(1.25)(3)} ${(1.3).nested(false)(1.25)(3)}');
  final g = (1.3).generic(null);
  print('${g((x) => '<$x>')} ${g<double>((x) => x * 2.5)} ${(1.3).generic(0.125)((x) => x)}');
  print(await (1.3).later(3)(0.25));
  print((1.3).each([0.25, 1])().toList());
  print(await (1.3).stream(3)().toList());
  print(await (1.3).asyncMember(0.25));
  print([for (final x in (1.3).member(3)) x + 0.25]);
  print((1.3).caught('four'));
  print('${(1.3 as double?).orElse(2.5)()} ${(null as double?).orElse(2.5)()}');
  print('${7.plus(8)(9)} ${7.upTo(3)().toList()} ${7.both(true, 2.5)()}');
  final pair = Float64x2(1.25, 2.5).plus(Float64x2(0.5, 1.5), 0.5)();
  print('${pair.x} ${pair.y}');
  print('${2.times(1.25)()} ${(2.5).times(3)()}');
  print('${true.and(false)()} ${true.and(true)()} ${false.text('or')()(null)}');
  print('ab'.twice(2)());
  print('${(1.3).pair(true)()} ${3.pair('x')()} ${(null as Object?).pair(2.5)()} ${true.same(1)(false)}');
  print('${Meters(1.3).plus(2)(0.25)} ${Meters(1.3).scaled(3)().value}');
  print('${Flag(true).show(2)()()} ${await Id(4).next(3)()}');
  print((places(1, 0.3, true, null)() as Function)());
  print((places(1, 0.3, false, 2.5, m: 1.25)() as Function)());
  print(Box(0.5).twice(0.25)()());
  final dynamic f = (1.3).plus(2.25);
  print(f(0.5));
}
