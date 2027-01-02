// The arguments of a constant of an enum take the types of the parameters, as those of
// any constructor: a generic function becomes the function of the parameter's type.
import 'dart:math' as math;

T larger<T extends num>(T a, T b) => a > b ? a : b;
T same<T>(T x) => x;
List<T> listOf<T>(T x) => [x];
int next(int x) => x + 1;

typedef Operation = int Function(int, int);

enum Inferred {
  imported(math.max),
  own(larger),
  written(larger<int>);

  const Inferred(this.run);
  final Operation run;
}

enum Named {
  first(run: math.min, 'a'),
  plain(run: null, 'p'),
  last('b', run: larger),
  none('c');

  const Named(this.text, {this.run});
  final String text;
  final Operation? run;
}

enum Redirected {
  one.of(larger),
  two(same),
  three.again(larger);

  const Redirected(this.run);
  const Redirected.of(Operation f) : run = f;
  const Redirected.again(Operation f) : this(f);
  final Function run;
}

enum Typed<T> {
  number<int>(same, 1),
  text('x'.length == 1 ? same : same, 'x'),
  list<List<int>>(same, [1, 2]),
  bare(null, 2.5);

  const Typed(this.change, this.value);
  final T Function(T)? change;
  final T value;
  T changed() => change == null ? value : change!(value);
}

enum Nested {
  lists([listOf, same], {'next': next, 'same': same}),
  ;

  const Nested(this.functions, this.byName);
  final List<Object Function(int)> functions;
  final Map<String, int Function(int)> byName;
}

enum Widened {
  whole(3),
  half(2.5);

  const Widened(this.size);
  final double size;
}

const T Function<T>(T)? maybe = same;
const T Function<T>(T)? nothing = null;

enum Maybe {
  a(maybe),
  b(maybe),
  c(nothing),
  d(same<int>),
  e(maybe == null ? nothing : maybe),
  f(nothing ?? maybe);

  const Maybe(this.change);
  final int Function(int)? change;
}

// A setter with the name of the constant, which then is not read as a plain property.
class Source {
  static const T Function<T>(T)? maybe = same;
  static set maybe(Object? value) {}
}

class Box<T> {
  Box();
}

typedef Maker = Box<T> Function<T>();

enum Made {
  source(Source.maybe, null),
  box(null, Box.new as Maker?);

  const Made(this.run, this.make);
  final int Function(int)? run;
  final Box<int> Function()? make;
}

mixin Runs {
  Operation get run;
  int go() => run(8, 9);
}

enum Mixed with Runs {
  largest(math.max);

  const Mixed(this.run);
  @override
  final Operation run;
}

// Not a constant expression: the function is instantiated at each call.
int Function(int)? convert() => maybe;

void main() {
  for (final e in Inferred.values) {
    print('$e ${e.run(3, 4)} ${e.run is Operation}');
  }
  for (final e in Named.values) {
    print('$e ${e.text} ${e.run?.call(3, 4)}');
  }
  print(Redirected.one.run(5, 6));
  print(Redirected.two.run('kept'));
  print(Redirected.three.run(7, 6));
  for (final e in Typed.values) {
    print('$e ${e.changed()} ${e is Typed<num>} ${e is Typed<String>}');
  }
  print(Typed.number.change is int Function(int));
  print(Typed.list.change is List<int> Function(List<int>));
  for (final f in Nested.lists.functions) {
    print(f(7));
  }
  Nested.lists.byName.forEach((name, f) => print('$name ${f(7)}'));
  print([for (final e in Widened.values) e.size / 2]);
  for (final e in Maybe.values) {
    print('$e ${e.change?.call(5)} ${identical(e.change, same<int>)}');
  }
  print(identical(Maybe.a.change, Maybe.b.change));
  const int Function(int)? local = maybe;
  print(identical(local, Maybe.a.change));
  print([convert() == convert(), convert()?.call(6)]);
  print([Made.source.run!(7), identical(Made.source.run, local)]);
  print(Made.box.make!() is Box<int>);
  print(Mixed.largest.go());
  print(identical(Inferred.own.run, Inferred.written.run));
}
