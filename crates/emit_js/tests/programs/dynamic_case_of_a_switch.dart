// A case of a `switch` that is `dynamic` makes the whole `dynamic`: an object with a
// `call` in another case is not torn off, and is not a function.
class K {
  int call(int x) => x;
}

void show(String name, int Function(int) Function() f) {
  try {
    print('$name ${f()(1)}');
  } on TypeError {
    print('$name cast');
  }
}

void main() {
  final k = K();
  final dynamic d = (int x) => x + 1, o = k;
  for (final b in [true, false]) {
    show('object', () => switch (b) { true => k, false => d });
    show('checked', () => (switch (b) { true => k, false => d })!);
    show('dynamic', () => switch (b) { true => d, false => o });
    show('if null', () => (switch (b) { true => d, false => null }) ?? d);
  }
}
