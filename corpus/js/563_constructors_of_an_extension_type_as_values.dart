// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// prod-list-class: 1, 2, 4, 5, 6, 7, 9, 10, 11, 12, 14, 16, 19: dart2js cannot be the reference, because it names type parameters as dartdevc does.
// The value `E.name` of a constructor of a generic extension type is generic, and a canonical constant.
extension type E(int v) {
  E.o(int a, [int b = 2]) : this(a * b);
}
extension type EG<T extends Object>(List<T> v) {
  EG.o(T a, [T? b]) : this([a, if (b != null) b]);
  EG.n(T a, {T? b}) : this([a, if (b != null) b]);
  factory EG.f(T a) => EG([a]);
  void show() => print('$T $v');
}
extension type const C<A, B>(A a) {
  const C.two(A a, B b) : this(a);
}
typedef TE<S extends Object> = EG<List<S>>;
R build<A, R>(R Function(A) f, A v) => f(v);
bool same(Object? a, Object? b) => a == b;
void main() {
  final a = EG.o;
  print(a(1).v.runtimeType);
  print(a<num>(1, 2).v.runtimeType);
  print(a.runtimeType);
  final b = EG.n;
  print(b<num>(1, b: 2).v.runtimeType);
  print(b('s').v.runtimeType);
  final n = EG.new;
  print(n([1, 2]).v.runtimeType);
  print(n<num>([1]).v.runtimeType);
  print(n.runtimeType);
  final f = EG.f;
  print(f(1.5).v.runtimeType);
  EG<num> Function(num) c = EG.o;
  print(c(1).v.runtimeType);
  print(EG<num>.o(1).v.runtimeType);
  final e = EG<num>.o;
  print(e(1, 2).v.runtimeType);
  print(e.runtimeType);
  final t = TE.new;
  print(t<int>([
    [1]
  ]).v.runtimeType);
  print(t.runtimeType);
  final ti = TE<int>.o;
  print(ti([1]).v.runtimeType);
  final c2 = C.two;
  print(c2<int, String>(1, 'a').a);
  print(c2.runtimeType);
  const k = EG.o;
  print(k<num>(1).v.runtimeType);
  print(same(E.o, E.o));
  print(same(E.new, E.new));
  print(same(EG.o, EG.o));
  print(identical(E.o, E.o));
  const e1 = E.o, e2 = E.o;
  print(identical(e1, e2));
  print(E.new.runtimeType);
  print(E.o.runtimeType);
  print(same(EG<int>.o, EG<int>.o));
  print(same(EG<int>.o, EG<num>.o));
}
