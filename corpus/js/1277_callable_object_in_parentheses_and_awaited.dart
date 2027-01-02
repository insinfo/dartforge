// The `call` of an object is torn off where a function is expected, also from a value
// in parentheses that is assigned, and from an awaited one.
typedef F = int Function(int);

class K {
  int call(int x) => x + 100;
}

class G {
  T call<T>(T x) => x;
}

extension type E(int n) {
  int call(int x) => n + x;
}

class C {
  F? field;
  static F? shared;
  F operator [](int i) => field!;
  void operator []=(int i, F f) => field = f;
}

F? top;

void show(F f, int x) =>
    print('${f(x)} ${(f as Object) is K} ${(f as Object) is F}');

void assigned(bool b) {
  F f = (K());
  show(f, 1);
  f = (K());
  show(f, 2);
  f = (b ? K() : K());
  show(f, 3);
  f = (switch (b) { true => K(), _ => K() });
  show(f, 4);
  f = ((switch (b) { true => G(), _ => G() }));
  show(f, 5);
  F? g;
  g ??= (switch (b) { true => K(), _ => K() });
  show(g, 6);
  g = null;
  g ??= (K());
  show(g, 7);
  final List<F> l = [f];
  l[0] = (switch (b) { true => K(), _ => K() });
  show(l[0], 8);
  l[0] = (K());
  show(l[0], 9);
  final c = C();
  c.field = (switch (b) { true => K(), _ => K() });
  show(c.field!, 10);
  c[0] = (b ? K() : K());
  show(c[0], 11);
  C.shared = (K());
  show(C.shared!, 12);
  top = (switch (b) { true => K(), _ => K() });
  show(top!, 13);
  final F v = (f = (K()));
  show(v, 14);
  for (final f in [f = (K()), l[0] = (K()), c.field = (K())]) {
    show(f, 15);
  }
}

void ofExtensionType() {
  F f;
  f = E(1);
  print(f(1));
  f = (E(2));
  print(f(1));
  f = (switch (1) { 1 => E(3), _ => E(4) });
  print(f(1));
  F? g;
  g ??= (E(5));
  print(g(1));
}

Future<void> awaited(bool b) async {
  show(switch (b) { true => await K(), false => K() }, 16);
  show(b ? await K() : K(), 17);
  final F h = await K();
  show(h, 18);
  final F i = await (b ? K() : K());
  show(i, 19);
  final F j = await G();
  show(j, 20);
  final F k = await Future.value(K());
  show(k, 21);
  final F l = (await K());
  show(l, 22);
  F m;
  m = (b ? await K() : K());
  show(m, 23);
}

// A variable promoted to a function keeps the object that is assigned to it.
void promoted(bool b) {
  Object p = (int x) => x;
  if (p is F) {
    p = switch (b) { true => K(), _ => K() };
    print(p is K);
  }
  p = (int x) => x;
  if (p is F) {
    p = K();
    print(p is K);
  }
  p = (int x) => x;
  if (p is F) {
    p = (b ? K() : K());
    print(p is K);
  }
}

void main() async {
  for (final b in [true, false]) {
    assigned(b);
    await awaited(b);
    promoted(b);
  }
  ofExtensionType();
}
