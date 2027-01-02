// The operand of a `yield*` whose static type is `dynamic` is checked as an
// `Iterable` or a `Stream` of the elements, never null, whatever return type the
// generator declares.
dynamic s0(dynamic d) sync* {
  yield* d;
}

Object? s1(dynamic d) sync* {
  yield* d;
}

s2(dynamic d) sync* {
  yield* d;
}

Iterable s3(dynamic d) sync* {
  yield* d;
}

Iterable<int>? s4(dynamic d) sync* {
  yield* d;
}

Iterable<dynamic>? s5(dynamic d) sync* {
  yield* d;
}

Iterable<T>? s6<T>(dynamic d) sync* {
  yield* d;
}

dynamic a0(dynamic d) async* {
  yield* d;
}

Object a1(dynamic d) async* {
  yield* d;
}

a2(dynamic d) async* {
  yield* d;
}

Stream<int>? a3(dynamic d) async* {
  yield* d;
}

Stream<dynamic>? a4(dynamic d) async* {
  yield* d;
}

Stream<T>? a5<T>(dynamic d) async* {
  yield* d;
}

dynamic caught(dynamic d) async* {
  try {
    yield* d;
    yield 9;
  } on TypeError {
    yield -1;
  }
}

Future<void> main() async {
  final iterables = [
    null,
    1,
    <int>[2],
    <dynamic>[3],
    () sync* {}()
  ];
  for (final dynamic f in [s0, s1, s2, s3, s4, s5, s6<int>, s6<dynamic>]) {
    final seen = <Object?>[];
    for (final d in iterables) {
      try {
        seen.addAll(f(d) as Iterable);
      } on TypeError {
        seen.add('no');
      }
    }
    print(seen);
  }
  final streams = [
    () => null,
    () => 1,
    () => Stream<int>.value(2),
    () => Stream<dynamic>.value(3),
  ];
  for (final dynamic f in [a0, a1, a2, a3, a4, a5<int>, a5<dynamic>, caught]) {
    final seen = <Object?>[];
    for (final d in streams) {
      try {
        seen.addAll(await (f(d()) as Stream).toList());
      } on TypeError {
        seen.add('no');
      }
    }
    print(seen);
  }
}
