// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// The type arguments left out of a dynamic call, and the default types of a bound written
// as `Object?` or that names another parameter.
class C<T extends Object?> {}
class V<T extends void Function(U), U> {}
void f<T extends Object?, S extends num, U extends S, W extends List<U>>([Object? x]) => print('$T $S $U $W');
void g<X extends List<X>>() => print(X);
void h<X extends void Function(X)>() => print(X);
void i<A extends B, B extends num>() => print('$A $B');
class K { void m<S extends num, U extends S>() => print('$S $U'); }
void main() {
  print(C);
  print(<C>[].runtimeType);
  print(V);
  print(<V>[].runtimeType);
  dynamic d = f; d();
  try { d = g; d(); } on TypeError { print('TypeError'); }
  try { d = h; d(); } on TypeError { print('TypeError'); }
  d = i; d();
  d = K(); d.m();
  d = K().m; d();
  Function e = f; e(1);
}
