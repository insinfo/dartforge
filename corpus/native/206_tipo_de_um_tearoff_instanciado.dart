// O tipo de um tear-off instanciado é o da própria função com os argumentos de
// tipo, e não o tipo estático da expressão: um parâmetro covariante é `Object?`,
// e os parâmetros opcionais continuam no tipo.
class C<A, B> {
  String f<R>(A a, B b, R r) => '$A $B $R';
  R Function(R) nested<R>(A a, S Function<S>(S, R) g) => (R r) => g<R>(r, r);
  T bounded<T extends A>(T x, {List<T>? all}) => x;
}

T top<T>(T x, [List<T>? l]) => x;

extension X<E> on List<E> {
  Map<E, V> pair<V>(V v) => {for (final e in this) e: v};
}

void main() {
  String Function(int, String, int) t = C<int, String>().f;
  print(t.runtimeType);
  print(C<int, String>().f<int>.runtimeType);
  int Function(int) u = top;
  print(u.runtimeType);
  print(top<int>.runtimeType);
  dynamic d = t;
  print(d is String Function(Object?, Object?, int));
  print(d is String Function(Object?, Object?, Object?));
  print(d is String Function(int, String, int));
  T local<T>(T a) => a;
  int Function(int) l = local;
  print(l.runtimeType);
  T Function<T>(T) v = top;
  int Function(int) vi = v;
  print(vi.runtimeType);
  print(vi is int Function(int, [List<int>?]));
  print(C<int, String>().nested<double>.runtimeType);
  print(C<num, String>().bounded<int>.runtimeType);
  final C<Object, Object> wide = C<int, String>();
  print(wide.f<bool>.runtimeType);
  try {
    print(wide.bounded<String>.runtimeType);
  } on TypeError catch (e) {
    print(e);
  }
  Map<int, String> Function(String) p = [1, 2].pair;
  print(p.runtimeType);
  print(p('a'));
  print(t(1, 'a', 2));
  print(Function.apply(vi, [3, <int>[]]));
}
