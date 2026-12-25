// The type of `a ?? b` where the bound of the type variable of `a` is nullable:
// `a` counts with its bound, without `null`.
class Base {
  int get n => 1;
  int call(int x) => x + n;
}

class Derived extends Base {
  @override
  int get n => 2;
}

Base ofBound<T extends Base?>(T a, Base b) => a ?? b;
int member<T extends Base?>(T a, Base b) => (a ?? b).n;
int Function(int) tornOff<T extends Base?>(T a, Base b) => a ?? b;
Base nested<S extends Base?, T extends S>(T a, Base b) => a ?? b;
num ofNumber<T extends num?>(T a) => (a ?? 0) + 1;
Object ofObject<T>(T a) => a ?? 'none';
Object ofNullable<T extends Object>(T? a) => a ?? 'none';
T same<T extends Object>(T? a, T b) => a ?? b;

class Holder<T extends Base?> {
  T value;
  Holder(this.value);
  int get read => (value ?? Derived()).n;
}

class NullableHolder<T extends Base> {
  T? value;
  T ensure(T other) => value ??= other;
  int ensured(T other) => (value ??= other).n;
}

void main() {
  print([ofBound(null, Derived()).n, ofBound(Base(), Derived()).n]);
  print([member(null, Derived()), member(Base(), Derived())]);
  print([tornOff(null, Derived())(1), tornOff(Base(), Derived())(1)]);
  print([nested<Base?, Base?>(null, Derived()).n]);
  print([ofNumber(null), ofNumber(1.5), ofNumber(2)]);
  print([ofObject(null), ofObject(1), ofNullable<int>(null), ofNullable(2)]);
  print([same<int>(null, 1), same<int>(2, 1)]);
  print([Holder<Base?>(null).read, Holder(Base()).read]);
  final holder = NullableHolder<Base>();
  print([holder.ensure(Derived()).n, holder.ensured(Base())]);
}
