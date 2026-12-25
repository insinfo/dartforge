// The type arguments of a dynamic call of a constructor tear-off: the instantiation to bounds
// when none is passed, and a check of their number and of the bounds when some are. The number
// is checked in a dynamic call of any function.
class C<T extends num> {
  C();
  C.of(List<T> x);
  factory C.f() = C<T>;
}
class S {}
mixin Mx<T> {}
class B<T extends num> {
  final T? v;
  B([this.v]);
  B.n(this.v);
}
class A<T extends int> = B<T> with Mx<T>;
class N<X extends void Function(X)?> {}
class P<K extends Object, V extends List<K>> {
  Type get t => List<Map<K, V>>;
}
typedef Q<T extends String> = P<T, List<T>>;
typedef R<T extends num, U extends List<T>> = P<U, List<U>>;
T f<T>(T x) => x;
int g(int x) => x;
class H {
  final dynamic field = f;
  dynamic get getter => g;
  static T s<T>(T x) => x;
  T m<T>(T x) => x;
  int n(int x) => x;
  T call<T>(T x) => x;
}
void show(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('TypeError');
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}

void main() {
  dynamic a = C.new;
  show(() => a().runtimeType);
  show(() => a<int>().runtimeType);
  show(() => a<String>().runtimeType);
  show(() => a<int, int>());
  a = C.of;
  show(() => a(<num>[]).runtimeType);
  show(() => a(<int>[]).runtimeType);
  show(() => a<int>(<num>[]).runtimeType);
  show(() => a(<Object>[]).runtimeType);
  a = C.f;
  show(() => a().runtimeType);
  a = A.new;
  show(() => a().runtimeType);
  show(() => a('x').runtimeType);
  show(() => a<num>().runtimeType);
  a = A.n;
  show(() => a(1).runtimeType);
  a = N.new;
  show(() => a().runtimeType);
  show(() => a<Never>().runtimeType);
  show(() => a<int>().runtimeType);
  a = P.new;
  show(() => a().t);
  show(() => a<int, List<int>>().t);
  show(() => a<int, List<num>>().t);
  a = Q.new;
  show(() => a().t);
  show(() => a<Never>().t);
  show(() => a<int>().t);
  a = R.new;
  show(() => a().t);
  show(() => a<int, List<int>>().t);
  show(() => a<int, List<num>>().t);
  final c = C.new;
  print(c<int>().runtimeType);
  print(c().runtimeType);
  C<int> Function() d = C.new;
  print(d().runtimeType);
  a = d;
  show(() => a().runtimeType);
  for (final dynamic a in [f, H.s, H().m, <T>(T x) => x, H()]) {
    show(() => a(1));
    show(() => a<int>(1));
    show(() => a<int, int>(1));
  }
  for (final dynamic a in [g, H().n, (int x) => x, f<int>]) {
    show(() => a(1));
    show(() => a<int>(1));
  }
  a = H();
  show(() => a.field<int>(1));
  show(() => a.field<int, int>(1));
  show(() => a.getter(1));
  show(() => a.getter<int>(1));
  show(() => a.m<int>(1));
  show(() => a.m<int, int>(1));
  show(() => a.n<int>(1));
  show(() => Function.apply(f, [1]));
  a = C<int>.new;
  show(() => a<int>());
  a = S.new;
  show(() => a() is S);
  show(() => a<int>());
}
