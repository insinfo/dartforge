// In a pattern a type and a name are a variable whatever comes after them: there is no
// conditional expression for the `?` of `A<num>? x` to belong to.
import 'dart:async';
import 'dart:math' as math;

class A<T> {
  final T value;
  A(this.value);
}

String arrow<T>(Object? o) => switch (o) {
      (A<num>? x, 0) => 'A ${x?.value}',
      (_, 0) => 'no A',
      math.Random? _ => 'Random or null',
      A<num>? _ => 'A<num>',
      (int, int)? x => 'pair $x',
      A<String> Function()? f => 'f ${f!().value}',
      int? Function(int)? f => 'g ${f!(1)}',
      Function()? f => 'function ${f!()}',
      Map<String, A<num?>>? x => 'map ${x!.length}',
      List<A<T>?>? x => 'list ${x!.length}',
      FutureOr<String>? x => 'text $x',
      _ => 'other',
    };

String statement(Object? o) {
  switch (o) {
    case final A<num>? x:
      return 'A ${x?.value}';
    case [A<num>? x, final math.Point<num>? y]:
      return 'list ${x?.value} $y';
    case {'a': (int, int)? x}:
      return 'map $x';
    case (A<num>? x?) || (_, A<num>? x):
      return 'either ${x?.value}';
    case A<Object>? x when x!.value != 1:
      return 'guarded ${x.value}';
    default:
      return 'other';
  }
}

void main() {
  for (final o in <Object?>[
    (A(1), 0),
    (null, 0),
    (A('a'), 0),
    null,
    math.Random(),
    A(2),
    (1, 2),
    () => A('s'),
    (int x) => x + 1,
    () => 'called',
    <String, A<num?>>{},
    <A<int>?>[null],
    's',
    1.5,
  ]) {
    print(arrow<int>(o));
  }
  for (final o in <Object?>[
    null,
    A(3),
    [null, null],
    [A(4), math.Point(1, 2)],
    {'a': null},
    {'a': (1, 2)},
    (1, A(5)),
    A('b'),
    1,
  ]) {
    print(statement(o));
  }
  if (A(6) case A<num>? x && A<Object>? y) print(identical(x, y));
  final (A<num>? first, int Function()? second) = (null, () => 7);
  final [A<num>? third, ...] = [A(7), null];
  print([first, second?.call(), third?.value]);
  for (final (A<num>? a, Function()? f) in [(A(8), () => 9), (null, null)]) {
    print([a?.value, f?.call()]);
  }
}
