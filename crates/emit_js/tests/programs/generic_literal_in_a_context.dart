// The signature of a generic function literal, and the operand of `!` whose type is
// `dynamic`: the conversion is that of the whole, which refuses a generic function.
typedef Gen = S Function<S>(S);

T id<T>(T x) => x;

void caught(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name cast');
  }
}

int whole(bool b, Gen stored, dynamic other) {
  int Function(int) f = (b ? stored : other)!;
  return f(7);
}

int cases(bool b, Gen stored, dynamic other) {
  int Function(int) f = (switch (b) { true => stored, false => other })!;
  return f(8);
}

int ifNull(Gen? stored, dynamic other) {
  int Function(int) f = (stored ?? other)!;
  return f(9);
}

void main() {
  Gen arrow = <T>(x) => x;
  print(arrow.runtimeType);
  Gen block = <T>(T x) {
    dynamic d = x;
    return d;
  };
  print('${block.runtimeType} ${block(1)}');
  Gen wrong = <T>(T x) {
    dynamic d = 'a';
    return d;
  };
  caught('returned', () => wrong<int>(1));
  W Function<W>(W, V Function<V>(V)) old = <T>(T x, V g<V>(V v)) => g(x);
  print('${old.runtimeType} ${old(4, <A>(a) => a)}');
  Object none = <T>(T x, V g<V>(V v)) => g(x);
  print(none.runtimeType);
  void Function(int) arrowVoid = <T>(T x) => x;
  print(arrowVoid.runtimeType);
  void Function(int) blockVoid = <T>(T x) {};
  print(blockVoid.runtimeType);
  rec<T>(T x, int n) {
    if (n == 0) return x;
    return rec(x, n - 1);
  }

  print('${rec.runtimeType} ${rec('a', 2)}');
  caught('whole', () => whole(true, id, null));
  caught('cases', () => cases(true, id, null));
  caught('if null', () => ifNull(id, null));
  int plain(int x) => x;
  caught('plain', () => whole(false, id, plain));
}
