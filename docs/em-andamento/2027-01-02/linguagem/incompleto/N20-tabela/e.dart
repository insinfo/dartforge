import 'dart:async' deferred as p show Timer, scheduleMicrotask;
void r(String n, Function() f) { try { print('$n ${f()}'); } catch (e) { print('$n: ${'$e'.replaceAll('\n', ' | ')}'); } }
int f(int a, {int? b, int? zz}) => a;
class N { noSuchMethod(Invocation i) => i.namedArguments; void m({int? k}) {} void _p(int a) {} }
class G<T> { T? v; Object? get g => (T a) => a; void n(void Function<S extends T>(S, T) h) {} U z<U extends List<T>>(U u, {required T t}) => u; }
class H<A, B> extends G<List<A>> { B? w; void o(A a, B b, {List<A>? c}) {} }
class I extends H<int, String> { call(int a) => 1; }
abstract class Q { void gone(int a); }
class R implements Q { noSuchMethod(Invocation i) => super.noSuchMethod(i); }
void main() async {
  dynamic x = f;
  r('order', () => x(1, zz: 1, b: 2, a: 3));
  r('applyorder', () => Function.apply(f, [1], {#zz: 1, #b: 2, #a: 3}));
  r('applyok', () => Function.apply(f, [1], {#zz: 1, #b: 2}));
  r('nsmorder', () => (N() as dynamic).m(1, zz: 1, b: 2, a: 3));
  r('private', () => (N() as dynamic)._p(z: 1));
  dynamic h = H<int, String>();
  r('n', () => h.n()); r('z', () => h.z(1, 2)); r('z1', () => h.z<int, int>(1, t: 2)); r('o', () => h.o(1)); x = h.g; r('g', () => x()); x = h.z; r('zt', () => x()); x = h.o; r('ot', () => x());
  dynamic i = I(); r('icall', () => i()); r('io', () => i.o(1)); r('iz', () => i.z(1));
  dynamic q = R(); r('gone', () => q.gone()); r('goneok', () => q.gone(1)); x = q.gone; r('gonet', () => x());
  x = null; r('nulln', () => x(1, b: 2)); r('nulleq', () => x.noSuchMethod()); r('nullapply', () => Function.apply(x as dynamic, []));
  r('object', () => (Object() as dynamic).toString(1)); r('rec', () => ((1, 2) as dynamic).toString(1)); r('typet', () => (int as dynamic).toString(1));
  r('list', () => ([1] as dynamic).insert(1)); r('map', () => ({1: 2} as dynamic).putIfAbsent(1)); r('dbl', () => (1.5 as dynamic).toStringAsFixed()); r('bool', () => (true as dynamic).toString(1)); r('set', () => ({1} as dynamic).add()); r('sb', () => (StringBuffer() as dynamic).write());
  x = p.loadLibrary; r('load', () => x(1));
  await p.loadLibrary();
  x = p.Timer.run; r('timer', () => x());
  x = p.scheduleMicrotask; r('micro', () => x());
}
