// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// The value of a generic method of an extension: called with and without type arguments, instantiated by the context, and dynamically.
class P<T> {
  final T v;
  P(this.v);
}

extension X on String {
  P<T> maker<T>(T v) => P<T>(v);
  T named<T extends num>(T a, {T? b, int c = 3}) {
    print('$T $a $b $c $this');
    return a;
  }
}

extension L<E> on List<E> {
  Map<E, S> pair<S>(S s, [S? t]) {
    print('$E $S $t');
    return {first: s};
  }
}

void main() {
  P<int> Function(int) f = 'a'.maker;
  print(f(1).runtimeType);
  P<T> Function<T>(T) g = 'a'.maker;
  print(g<num>(1).runtimeType);
  print(g(1).runtimeType);
  print(g.runtimeType);
  final h = 'b'.named;
  print(h<int>(1, b: 2));
  print(h(1.5, c: 4));
  final hi = h<int>;
  print(hi(3));
  print(hi.runtimeType);
  final p = [1].pair;
  print(p<String>('s'));
  print(p('t', 'u') is Map<int, String>);
  Map<int, num> Function(num) q = [1].pair;
  print(q(2) is Map<int, num>);
  dynamic d = 'c'.maker;
  print(d(5).runtimeType);
  print(d<Object>(5).runtimeType);
  print(X('z').named(2));
  final z = X('z').named;
  print(z(2));
  print('a'.maker == 'a'.maker);
}
