// A receiver read with `?.`, `?[` or `?..` is not null there: a `T?` whose bound may be null is
// `T & NonNull(bound)`, as a `T` is, and its members and extensions are found in that.
class C { int v = 5; void call(int x) => print(x); int m() => 6; int operator [](int i) => i; void operator []=(int i, int w) { v = w; } }
extension L<T> on T { R let<R>(R Function(T) f) => f(this); T self() => this; List<T> one() => [this]; }
extension O on Object { int get n => 1; }
extension CC on C { int get w => v; }
extension E2 on C { int get h => v; }
typedef F = int Function(int);
void plain<S>(S? f) {
  print(f?.n);
  print(f?.let((it) => it));
  print(f?.self());
  final l = f?.one();
  print('${l is List<S>} ${l is List<int>}');
  var s = f?.self();
  s = f;
  print(s);
  print(f?.let((it) {
    var z = it;
    return [z];
  }));
  print(f?.toString());
}
void bound<S extends C?>(S? f) {
  print(f?.w);
  print(f?.let((it) => it)?.v);
  print(f?.one().first?.v);
  print(f?.m());
  print(f?[3]);
  f?.call(9);
  final x = f?..v = 3;
  print(x?.v);
  print(E2(f)?.h);
}
void function<S extends F?>(S? f, List<S?> l) {
  print(f?.call(1));
  print(l.first?.call(2));
}
class B<T extends C?> {
  T? f;
  B(this.f);
  int? get g => f?.v;
  int? m() => f?.m();
  void s() {
    f?.v = 4;
    f?.v += 2;
    print(f?.v);
    f?[2] = 8;
    print(f?.v);
    f?.v++;
    print(f?.v);
  }
}
class N<T extends N<T>?> {
  T? next;
  int depth() => 1 + (next?.depth() ?? 0);
}
class M extends N<M> {}
void main() {
  plain<int?>(1);
  plain<Object>('a');
  plain<int?>(null);
  bound<C?>(C());
  bound<C?>(null);
  function<F?>((x) => x + 1, [null]);
  for (final b in [B<C?>(C()), B<C?>(null)]) {
    print(b.g);
    print(b.m());
    b.s();
  }
  print((M()..next = M()).depth());
}
