// A default value that takes several steps to build (a constant collection with
// `if` or a spread, a constant map, a record), in every kind of function. It is
// one object, whichever call takes it.
import 'dart:async';

const bool yes = true;
const List<int> some = [1, 2];
const List<int>? none = null;

Object? plain([Object? x = const [if (yes) 'plain' else 'no', ...some]]) => x;

Object? named({
  Object? x = const {
    if (yes) 'named': 1,
    ...{'more': some}
  },
  Object? y = const {...some, if (!yes) 9, 3},
}) =>
    [x, y];

Object? several(
  int first, [
  Object? x = const [...some, ...?none],
  Object? y = const [if (!yes) 0 else ...some, 'y'],
  Object? z = const {
    'z': [...some]
  },
]) {
  var total = first;
  for (final v in x as List<int>) {
    total += v;
  }
  return [total, x, y, z];
}

Future<Object?> later([Object? x = const [if (yes) 'later', ...some]]) async {
  await null;
  return x;
}

Future<Object?> laterNamed({
  Object? x = const [if (yes) 'laterNamed'],
  Object? y = const (1, [2]),
}) async =>
    [x, y];

Iterable<Object?> lazy([Object? x = const [if (yes) 'lazy', ...some]]) sync* {
  yield x;
  yield* x as List<Object?>;
}

Iterable<Object?> lazyNamed({
  Object? x = const {if (yes) 'lazyNamed'},
}) sync* {
  yield x;
}

Stream<Object?> stream(
    [Object? x = const [if (yes) 'stream', ...some]]) async* {
  yield x;
  await null;
  yield x;
}

Stream<Object?> streamNamed({
  Object? x = const {if (yes) 'streamNamed': 1},
}) async* {
  yield x;
}

T? generic<T>([T? x, List<Object?> y = const [if (yes) 'generic', ...some]]) {
  print('$T $y');
  return x;
}

class Made {
  final Object? x, y;
  Made([
    this.x = const [if (yes) 'made', ...some],
  ]) : y = [for (final v in x as List<Object?>) v];
  Made.named(
      {this.x = const [if (yes) 'made.named'], Object? y = const {...some}})
      : y = y;
  Made.body([Object? x = const [...some, 'body']])
      : x = x,
        y = null {
    print('body $x');
  }
  factory Made.factory([Object? x = const [if (yes) 'factory']]) => Made(x);

  Object? method([Object? v = const [if (yes) 'method', ...some]]) => v;
  Object? methodNamed({Object? v = const [if (yes) 'methodNamed']}) => [x, v];
  static Object? fixed([Object? v = const [if (yes) 'static']]) => v;
  Future<Object?> asynchronous([
    Object? v = const [if (yes) 'asynchronous', ...some],
  ]) async =>
      [this.x, v];
  Iterable<Object?> generator(
      {Object? v = const [if (yes) 'generator']}) sync* {
    yield [this.x, v];
  }

  Object? operator [](Object? i) => i;

  final Object? Function([Object?]) field =
      ([Object? v = const [if (yes) 'field', ...some]]) => v;
  final Future<Object?> Function({Object? v}) asyncField =
      ({Object? v = const [if (yes) 'asyncField']}) async => v;
}

abstract class Shape {
  Object? area([Object? v = const [if (yes) 'area', ...some]]);
  Object? sides({Object? v = const [if (yes) 'sides']});
}

// The forwarders repeat the default values.
class Unknown implements Shape {
  @override
  Object? noSuchMethod(Invocation i) =>
      [i.positionalArguments, i.namedArguments.values.toList()];
}

mixin Mixed {
  Object? mixed([Object? v = const [if (yes) 'mixed', ...some]]) => v;
}

class Applied with Mixed {}

extension on int {
  Object? extended([Object? v = const [if (yes) 'extended', ...some]]) =>
      [this, v];
}

Future<void> main() async {
  print(plain());
  print(plain('given'));
  print(plain(null));
  print(identical(plain(), plain()));
  print(named());
  print(named(y: 0));
  print(several(1));
  print(several(1, [5]));
  print(several(1, [5], 'y', 'z'));
  print(await later());
  print(await later(1));
  print(identical(await later(), await later()));
  print(await laterNamed());
  print(await laterNamed(x: 2, y: 3));
  print(lazy().toList());
  print(identical(lazy().first, lazy().first));
  print(lazyNamed().toList());
  print(lazyNamed(x: 4).toList());
  print(await stream().toList());
  print(identical(await stream().first, await stream().first));
  print(await streamNamed().toList());
  print(generic<int>());
  print(generic<String>('t', []));

  final made = Made();
  print([made.x, made.y]);
  print([Made(some).x, Made.named().x, Made.named().y]);
  print(Made.body().x);
  print(Made.factory().y);
  print(identical(Made().x, Made().x));
  print(made.method());
  print(identical(made.method(), Made().method()));
  print(made.methodNamed());
  print(Made.fixed());
  print(await made.asynchronous());
  print(made.generator().toList());
  print(made.field());
  print(identical(made.field(), Made().field()));
  print(made.field(7));
  print(await made.asyncField());
  final tearOff = made.method;
  print([tearOff(), tearOff(8)]);

  Object? local([Object? x = const [if (yes) 'local', ...some]]) => [made.x, x];
  Future<Object?> localAsync({
    Object? x = const [if (yes) 'localAsync', ...some],
  }) async =>
      x;
  Iterable<Object?> localLazy(
      [Object? x = const [if (yes) 'localLazy']]) sync* {
    yield x;
  }

  print(local());
  print(await localAsync());
  print(localLazy().toList());
  for (var i = 0; i < 2; i++) {
    final closure =
        ([Object? x = const [if (yes) 'closure', ...some]]) => [i, x];
    print(closure());
  }
  final closures = [
    for (var i = 0; i < 2; i++)
      ({Object? x = const [if (yes) 'element']}) async => [i, x],
  ];
  for (final c in closures) {
    print(await c());
  }

  final Shape shape = Unknown();
  print(shape.area());
  print(shape.sides());
  print(shape.area(1));
  print(Applied().mixed());
  print(3.extended());
  final dynamic d = made;
  print(d.method());
  print(d.methodNamed(v: 1));
  print(Function.apply(plain, []));
  print(Function.apply(later, []) is Future);
  await runZoned(() async => print(await later()));
}
