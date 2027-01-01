// An object with `call` becomes a function where a function is expected: also through a type
// variable and under `FutureOr`.
import 'dart:async';
class C { int call(int x) => x + 1; }
class G { T call<T>(T x) => x; }
class B<T> { T call(T x) => x; }
void a<T extends C>(T x) { Function g = x; print(g is int Function(int)); int Function(int) h = x; print(h is C); print(h(1)); }
void b<T extends C?>(T x) { if (x != null) { int Function(int) h = x; print(h is C); print(h(2)); } }
void c<T>(T x) { if (x is C) { int Function(int) h = x; print(h is C); print(h(3)); Object o = x; print(o is C); } }
void d<S extends C, T extends S>(T x) { FutureOr<Function> f = x; print(f is C); }
void e<T extends B<num>>(T x) { num Function(num) f = x; print(f is B); print(f(4)); print(f is int Function(num)); }
FutureOr<int Function(int)> ret() => C();
Future<int Function(int)> aret() async => C();
void take(FutureOr<int Function(int)>? f) => print(f is C);
void main() {
  a(C()); b(C()); c(C()); d<C, C>(C()); e(B<num>());
  print(ret() is C);
  aret().then((f) => print('${f is C} ${f(6)}'));
  take(C());
  FutureOr<Function> f1 = C(); print(f1 is C);
  FutureOr<Object> f3 = C(); print(f3 is C);
  List<FutureOr<Function>> l = [C(), true ? C() : C()]; print(l.map((x) => x is C).toList());
}
