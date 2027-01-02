// The `call` of an object is torn off from the value of the whole `switch`, and a
// generic function is instantiated in its case.
T id<T>(T x) => x;
typedef F = int Function(int);

class K {
  int call(int x) => x + 100;
}

class G {
  T call<T>(T x) => x;
}

class Sub extends K {
  @override
  int call(int x) => x + 200;
}

Future<F> waited(bool b) async => switch (b) { true => K(), _ => Sub() };

void main() async {
  for (final b in [true, false]) {
    final F s = switch (b) { true => K(), _ => Sub() };
    print(s(5));
    final F t = switch (b) { true => G(), _ => G() };
    print(t(6));
    final Function u = switch (b) { true => K(), _ => K() };
    print('${u(7)} ${u is F}');
    final F? v = switch (b) { true => id, _ => null };
    print(v?.call(8));
    final num w = switch (b) { true => 1, _ => 2.5 };
    print(w);
    final double x = switch (b) { true => 1, _ => 2 };
    print(x / 4);
    final List<F> l = [
      switch (b) { true => K(), _ => K() },
      (switch (b) { true => Sub(), _ => Sub() })!,
      switch (b) { true => id, _ => (x) => x + 1 },
    ];
    print(l.map((f) => f(9)).toList());
    F y() => switch (b) { true => K(), _ => switch (!b) { _ => Sub() } };
    print(y()(10));
    print((await waited(b))(11));
    final Object o = switch (b) { true => K(), _ => K() };
    print(o is K);
    final K k = switch (b) { true => K(), _ => Sub() };
    print(k(12));
  }
}
