// `class C extends A with M implements A`: the superclass of `C` is the
// application of the mixin, so `A` may come again in `implements`. `A` is
// abstract and declares no constructor: it still has the default one.
abstract class Shape<T> {
  final sides = <T>[];
  int get count => sides.length;
  String name() => 'shape';
  T get first;
}

mixin Counted {
  int calls = 0;
  int call1() => ++calls;
}

mixin Named<T> on Shape<T> {
  @override
  String name() => 'named ${super.name()} $count';
}

typedef Again<T> = Shape<T>;

class Square extends Shape<int> with Counted implements Shape<int> {
  @override
  int get first => sides.first;
}

class Poly<T> extends Shape<T>
    with Counted, Named<T>
    implements Shape<T>, Counted {
  Poly(this.other);
  Poly.none()
      : other = null,
        super();
  final T? other;
  @override
  T get first => sides.isEmpty ? other! : sides.first;
}

abstract class Middle = Shape<String> with Counted implements Counted;

class Text extends Middle with Named<String> implements Middle, Again<String> {
  @override
  final String first = 'text';
}

abstract class Plain {}

class Twice extends Plain with Counted implements Plain {}

class Third extends Twice with Counted implements Twice, Plain {}

class Alone implements Square {
  @override
  int calls = 7;
  @override
  int call1() => calls;
  @override
  int get count => 1;
  @override
  int get first => 2;
  @override
  String name() => 'alone';
  @override
  List<int> get sides => [2];
}

List<T> typed<T>(T value) => <T>[value];

void show(Shape<Object?> s) {
  print([s.name(), s.count, s.first, s.sides]);
}

void main() {
  show(Square()..sides.addAll([3, 4]));
  show(Poly<int>(1));
  show(Poly('x'));
  show(Text());
  print(Alone().first);
  final poly = Poly<double>.none()..sides.add(1.5);
  print([poly.first, poly.call1(), poly.call1(), poly.name()]);
  print([
    poly is Shape<double>,
    poly is Shape<int>,
    poly is Named<double>,
    poly is Counted,
  ]);
  print([
    typed(Square()) is List<Shape<int>>,
    typed(Poly(1)) is List<Poly<int>>,
  ]);
  final create = Square.new;
  print([create().sides is List<int>, create is Shape<int> Function()]);
  final third = Third();
  print([
    third.call1(),
    third.call1(),
    third.calls,
    (third as Plain) is Counted,
  ]);
  dynamic d = Poly<String>('y');
  print([d.first, d.call1(), d.count]);
}
