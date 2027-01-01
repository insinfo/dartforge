// The operand of a `yield*` whose static type is `dynamic` is checked also when
// the `sync*` function has no element type, and `current` has no value before
// the first `moveNext` nor after the last.
class Box<T> {
  T value;
  Box(this.value);
  dynamic get getter => value;
}

class Empty {}

dynamic same(dynamic x) => x;

Iterable<int> variable(dynamic d) sync* {
  yield* d;
}

Iterable<int> call(dynamic d) sync* {
  yield* same(d);
}

Iterable<int> field(dynamic d) sync* {
  yield* Box<dynamic>(d).value;
}

Iterable<int> getter(dynamic d) sync* {
  yield* Box<dynamic>(d).getter;
}

Iterable<int> either(dynamic d) sync* {
  yield* d is String ? <int>[] : d;
}

Iterable<int> cases(dynamic d) sync* {
  yield* switch (d) { String() => <int>[], _ => d };
}

Iterable<T> generic<T>(dynamic d) sync* {
  yield* d;
}

dynamic untyped(dynamic d) sync* {
  yield* d;
}

Object object(dynamic d) sync* {
  yield* same(d);
}

bare(dynamic d) sync* {
  yield* d;
}

dynamic caught(dynamic source) sync* {
  try {
    yield* source;
    yield 9;
  } on TypeError {
    yield -1;
  }
}

Iterable<dynamic> loose() sync* {
  yield 1;
}

Iterable<int> tight() sync* {
  yield 1;
}

Iterable<int?> nullable() sync* {
  yield null;
  yield 2;
}

void main() {
  final values = <Object?>[tight(), [1], loose(), <dynamic>[1], 1, 'text', null, Empty()];
  final typed = [variable, call, field, getter, either, cases, generic<int>];
  for (final f in typed) {
    final seen = <Object?>[];
    for (final d in values) {
      try {
        seen.addAll(f(d));
      } on TypeError {
        seen.add('no');
      }
    }
    print(seen);
  }
  for (final dynamic f in [untyped, object, bare, caught]) {
    final seen = <Object?>[];
    for (final d in values) {
      try {
        seen.addAll(f(d) as Iterable<dynamic>);
      } on TypeError {
        seen.add('no');
      }
    }
    print(seen);
  }

  final it = tight().iterator;
  for (var more = true; more;) {
    try {
      final Object? now = it.current;
      print('value $now');
    } on TypeError {
      print('no value');
    }
    more = it.moveNext();
  }
  try {
    final Object? now = it.current;
    print('value $now');
  } on TypeError {
    print('no value');
  }
  final pair = nullable().iterator;
  print(pair.current);
  while (pair.moveNext()) {
    print(pair.current);
  }
  print(pair.current);
}
