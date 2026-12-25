// The type arguments of a dynamic call of a constructor tear-off: the instantiation to bounds
// when none is passed, and a check against the bounds when some are.
class C<T extends num> {
  C();
  C.of(List<T> x);
  factory C.f() = C<T>;
}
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
extension type E<T extends num>(List<T> v) {
  E.z(this.v);
}
extension type F<T extends num>.p(List<T> v) {
  F(T a) : v = <T>[a];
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
  a = E.new;
  show(() => a(<num>[1]).runtimeType);
  show(() => a(<Object>[1]).runtimeType);
  show(() => a<int>(<num>[1]).runtimeType);
  show(() => a<String>(<Never>[]).runtimeType);
  a = E.z;
  show(() => a(<num>[1]).runtimeType);
  show(() => a(<Object>[1]).runtimeType);
  show(() => a<String>(<Never>[]).runtimeType);
  a = F.new;
  show(() => a(1).runtimeType);
  show(() => a<int>(1).runtimeType);
  show(() => a<int>('x').runtimeType);
  show(() => a('x').runtimeType);
  final c = C.new;
  print(c<int>().runtimeType);
  print(c().runtimeType);
  C<int> Function() d = C.new;
  print(d().runtimeType);
  a = d;
  show(() => a().runtimeType);
}
