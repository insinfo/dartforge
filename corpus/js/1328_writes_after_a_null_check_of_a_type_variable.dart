// What `?.` and `?[` read and write on a type variable whose bound may be null is found in
// `T & NonNull(bound)`, also in a compound assignment and through an extension.
class C {
  int v = 5;
  int m() => v;
}

extension K on C {
  int get k => v;
  set k(int x) => v = x;
}

extension I on C {
  int operator [](int i) => v;
  void operator []=(int i, int x) => v = x;
}

extension A on Object {
  String get w => 'obj';
}

extension B on Object? {
  String get w => 'any';
}

void f<S extends C?>(S? s, S t) {
  s?.k += 1;
  t?.k += 1;
  s?.k++;
  s?.k ??= 3;
  s?.v += 1;
  t?.v++;
}

void g<S extends C?>(S? s, S t) {
  s?[0] += 1;
  t?[0] += 1;
  s?[0]++;
  s?..[0] += 2;
  s
    ?..k += 1
    ..v += 1;
}

void h<S>(S s, S? q) {
  if (s is C?) {
    print(s?.v);
    print(s?.k);
    s?.k += 1;
    s?[0] += 1;
    print(s?.m());
    print(K(s)?.k);
  }
  if (q is C?) {
    print(q?.v);
    q?.v += 1;
  }
}

void i<S>(S s) {
  if (s is C?) {
    if (s != null) print(s.v);
    print(s!.v);
  }
}

void j<T>(T? x) {
  print(x?.w);
}

void r<S extends List<int>?>(S? s, S t) {
  List<int> l = [...?s, ...?t];
  print(l);
}

void p<S extends C?>(S? s, S t) {
  switch (s) {
    case var z?:
      print(z.v);
    case null:
      print('null');
  }
  if (s case final z?) print(z.k);
  if (t case final z!) print(z.v);
}

void nn<S extends C?>(S? s) {
  final z = s ?? C();
  print(z.v);
  final w = s!;
  print(w.v);
  if (s != null) print(s.v);
  while (s == null) return;
  print(s.k);
}

void q<S extends C?, N extends int?, U extends S>(S? s, N? n, U? u) {
  final (C z!, int k!) = (s, n);
  print(z.v + k);
  switch ((s, n)) {
    case (C a?, int b?):
      print(a.v + b);
  }
  if ((s, n) case (var a?, var b?)) print(a.v + b);
  if (s case != null && C c) print(c.v);
  print(u?.v);
  u?.k += 1;
  u?[0] += 1;
  final [C y!, ...] = [s];
  print(y.v);
}

void t<S extends int Function(int)?>(S? s) {
  print(s?.call(3));
  print(s?.hashCode == s.hashCode);
  final l = [s?.runtimeType == s.runtimeType];
  print(l);
}

void y<S extends C?>(S? s) {
  s?.v = 9;
  s?.k = 8;
  s?[0] = 7;
  s
    ?..v = 6
    ..k = 5
    ..[0] = 4;
  print(s?[0]);
  K(s)?.k = 3;
  K(s)?.k += 1;
  I(s)?[0] += 1;
  print(K(s)?.k);
  final tear = s?.m;
  print(tear?.call());
}

void main() {
  var c = C();
  f<C?>(c, c);
  print(c.v);
  g<C?>(c, c);
  print(c.v);
  h<Object?>(c, c);
  print(c.v);
  i<Object?>(c);
  j<int>(1);
  j<int?>(null);
  r<List<int>?>([1], [2]);
  r<List<int>?>(null, null);
  p<C?>(c, c);
  p<C?>(null, c);
  nn<C?>(c);
  f<C?>(null, null);
  q<C?, int?, C?>(c, 1, c);
  t<int Function(int)?>((x) => x + 1);
  y<C?>(c);
  y<C?>(null);
}
