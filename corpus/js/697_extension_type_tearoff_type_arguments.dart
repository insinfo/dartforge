// The type arguments of a dynamic call of the tear-off of an extension type constructor: the
// instantiation to bounds when none is passed, and a check against the bounds when some are.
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
  dynamic a = E.new;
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
}
