// A `late` local of any type is read only after it has a value, and a `null`
// that JavaScript holds as `undefined` (the result of a `void` function) is a
// value: through a type parameter, and after a test that promotes the local on
// a path that did not read it.
void nothing() {}

void keep<T>(T v) {
  late Object? a;
  a = v;
  print(a);
}

void keepTyped<T>(T v) {
  late T a;
  a = v;
  print(a);
  late final T b;
  void write() => b = v;
  write();
  try {
    write();
    print('written twice');
  } catch (_) {
    print('already written');
  }
  print(b);
}

Object? make() {
  print('initialized');
  return 'value';
}

void promoted(List<String> args) {
  late Object? x;
  if (args.isNotEmpty) x = args.first;
  if (args.isEmpty ? true : x is String) {
    print(x);
  }
}

void promotedWithInitializer(List<String> args) {
  late Object? x = make();
  if (args.isEmpty ? true : x is String) {
    print(x);
  }
}

/// The local has its value before the pattern assigns to it.
void writtenByAPattern(bool first) {
  late final int a;
  var b = 0;
  void write() => (a, b) = (1, 2);
  write();
  print('$a $b');
  try {
    if (first) {
      (a, b) = (3, 4);
    } else {
      (b, a) = (5, 6);
    }
    print('written twice');
  } catch (_) {
    print('$a $b');
  }
}

void main() {
  keep<void>(nothing());
  keepTyped<void>(nothing());
  keep<int?>(null);
  keepTyped<int?>(null);
  try {
    promoted([]);
  } catch (_) {
    print('no value');
  }
  promoted(['text']);
  promotedWithInitializer([]);
  writtenByAPattern(true);
  writtenByAPattern(false);
}
