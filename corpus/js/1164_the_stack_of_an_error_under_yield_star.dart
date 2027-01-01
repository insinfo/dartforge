// An error thrown by a nested iterator of a `yield*` that is not a `sync*` keeps its stack.
Iterable<int> outer(Iterable<int> inner) sync* {
  yield 1;
  yield* inner;
}

Iterable<int> caught(Iterable<int> inner) sync* {
  try {
    yield* inner;
  } catch (e, s) {
    print('inside $e ${s.toString().isEmpty}');
  }
  yield 3;
}

int bad(int x) => x == 2 ? throw StateError('two') : x;
int worse(int x) => x == 2 ? throw 'text' : x;

void main() {
  for (final f in [bad, worse]) {
    final xs = [1, 2].map(f);
    try {
      for (final v in outer(xs)) print(v);
    } catch (e, s) {
      print('outside $e ${s.toString().isEmpty}');
    }
    print(caught(xs).toList());
  }
}
