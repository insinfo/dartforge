class E<X> {
  const E();
}
typedef Q<X> = int;
class C<T> {
  final Object? v;
  const C() : v = const [1 is T];
  Object? a([Object? o = 1 is T, Object? p = 1 as T?]) => [o, p];
  Object? b() => const [1 is! T, null as T, 1 is Q<T>, 1 is List<T>, E<T>, '${1 is T}'];
}
class F<T> {
  const F();
  final Object? v = 1 is T;
}
class G<T> {
  final Object? v;
  const G() : v = 1 is T;
  const G.cast() : v = 1 as T;
}
enum N<T> {
  a<int>();
  final Object? v = (E<T>, 1 is T);
}
void f<T extends Object>() {
  const a = 1 is T?;
  const b = <Object>[if (1 is T) 2];
  print([a, b, const G<int>(), const G<num>.cast()]);
}
enum S<T> {
  a<int>();
  static final x = E<T>.new;
  static final y = List<T>.filled;
  static final z = E<T>;
}
extension X<T> on List<T> {
  static final x = E<T>.new;
  static Object? m() => [List<T>.filled, E<T>];
}
void main() {}
