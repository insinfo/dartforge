// In production the test of a class of the program compares the class id with the run
// of ids of the class and its subclasses: subclasses of subclasses, interfaces, mixins,
// abstract classes in the middle, null and numbers.
sealed class Shape { const Shape(); }
class Circle extends Shape { final double r; const Circle(this.r); }
sealed class Quad extends Shape { const Quad(); }
class Rect extends Quad { final double w, h; const Rect(this.w, this.h); }
class Square extends Rect { const Square(double s) : super(s, s); }
class Tilted extends Square { final int angle; const Tilted(super.s, this.angle); }
class Kite extends Quad { final double a, b; const Kite(this.a, this.b); }
final class Point extends Shape implements Comparable<Point>, Named {
  const Point();
  @override
  int compareTo(Point other) => 0;
  @override
  String get name => 'point';
}

abstract interface class Named { String get name; }
abstract class Animal implements Named {}
class Dog extends Animal { @override String get name => 'dog'; }
abstract class Bird extends Animal { bool get flies => true; }
class Penguin extends Bird with Swims { @override String get name => 'penguin'; }
class Eagle extends Bird { @override String get name => 'eagle'; }
class Zebra extends Animal { @override String get name => 'zebra'; }
mixin Swims { int get depth => 10; }
mixin Dives on Animal { int get deep => 20; }
class Seal extends Dog with Swims, Dives {}
class Alias = Zebra with Swims;
class Robot implements Dog { @override String get name => 'robot'; }
enum Level implements Named { low, high; @override String get name => 'level $index'; }
class Box<T> { final T value; Box(this.value); }
class IntBox extends Box<int> { IntBox(super.value); }
abstract class Unused {}
class Failure implements Exception { final String text; Failure(this.text); }
class Deep extends Failure { Deep(super.text); }

double area(Shape s) => switch (s) {
      Circle(:final r) => 3 * r * r,
      Tilted(:final w, :final angle) => w * angle,
      Rect(:final w, :final h) => w * h,
      Kite(:final a, :final b) => a * b / 2,
      Point() => 0,
    };

String nullable(Shape? s) => switch (s) {
      null => 'null', Quad() => 'quad', Circle() || Point() => 'round',
    };

String first(Object? x) {
  if (x is Tilted) return 'tilted ${x.angle}';
  if (x is Square) return 'square ${x.w}';
  if (x is Rect) return 'rect ${x.h}';
  if (x is Swims) return 'swims ${x.depth}';
  if (x is Named) return 'named ${x.name}';
  if (x is Box<int>) return 'int box ${x.value}';
  if (x is Box) return 'box ${x.value}';
  if (x is! Unused) return 'other';
  return 'unused';
}

T cast<T>(Object? x) => x as T;

void main() {
  final shapes = <Shape?>[
    const Circle(2), const Rect(2, 3), const Square(4), const Tilted(5, 6), const Kite(3, 4),
    const Point(), null,
  ];
  var sum = 0.0;
  for (var i = 0; i < 30000; i++) {
    final s = shapes[i % 6]!;
    sum += area(s);
  }
  print(sum);
  final others = <Object?>[
    Dog(), Penguin(), Eagle(), Zebra(), Seal(), Alias(), Robot(), Level.low, Box(1), Box('b'),
    IntBox(3), 1, 1.5, 'text', true, (1, 2), [1], () => 1, #symbol, 1 << 62, Dog,
  ];
  for (final x in [...shapes, ...others]) {
    print([first(x), x is Shape, x is Quad, x is Rect, x is Square, x is Kite, x is Shape?,
      x is Animal, x is Bird, x is Dog, x is Swims, x is Dives, x is Named, x is Zebra,
      x is Box, x is Comparable, x is Unused, x is Unused?]);
  }
  for (final s in shapes) {
    print([nullable(s), if (s != null) area(s)]);
  }
  for (final x in <Object?>[Square(1), Circle(1), null, 3]) {
    try {
      print((x as Rect).h);
    } on TypeError catch (e) {
      print('$e'.split('\n').first);
    }
    try {
      print(cast<Quad?>(x) == null);
    } on TypeError {
      print('refused');
    }
  }
  for (final e in <Object>[Deep('deep'), Failure('failure'), StateError('state')]) {
    try {
      throw e;
    } on Deep catch (e) {
      print('deep ${e.text}');
    } on Failure catch (e) {
      print('failure ${e.text}');
    } on Exception {
      print('exception');
    } catch (e) {
      print('other $e');
    }
  }
}
