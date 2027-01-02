// ddc-wrong: the web compilers of Dart 3.6.2 and 3.14.5 stop at a type variable in a static member (UP207), which the VM takes as `dynamic`.
// prod-follows-vm: the web compilers of Dart 3.6.2 and 3.14.5 stop at a type variable in a static member (UP207).
// In a static member of an enum, and in the initializer of a static field of an extension,
// the type literals and the tear-offs may name the type parameters of the declaration: each
// one is `dynamic`. What an alias does not use is not in the type.
class E<X> {
  const E();
}

typedef Q<X> = int;
typedef S<X> = List<X>;
typedef I<X> = X Function(X);

enum C<T> {
  a<int>();

  const C();
  static final type = E<T>;
  static final inside = E<List<T>>;
  static final function = E<T Function(T)>;
  static final alias = S<T>;
  static final ofFunction = I<T>;
  static final list = [E<T>, (E<T>, 1)];
  static final unused = E<Q<T>>;
  static Object? method() => E<T>;
  static Object? methodUnused() => E<Q<T>>;
  static Object? defaultValue([Object? o = E<Q<T>>]) => o;
  static final Object tearOff = E<T>.new;
}

extension X<T> on List<T> {
  static final type = E<T>;
  static const constant = E<T>;
  static final inside = E<List<T>>;
  static final function = E<T Function(T)>;
  static final alias = S<T>;
  static final ofFunction = I<T>;
  static const list = [E<T>, (E<T>, E<Q<T>>)];
  static final closure = () => E<T>;
  static final Object tearOff = E<T>.new;
}

// A name that a class of the library has too, next to a type parameter of the method.
class Shown {}

enum D<Shown> {
  a;

  static Object? whole<U>() => E<Shown>;
  static Object? both<U>() => E<Map<Shown, U>>;
  static Object? record<U>() => E<(Shown, {U u})>;
  static Object? function<U>() => E<Shown? Function(U, {List<Shown> v})>;
  static Object? alias<U>() => E<S<Map<U, Shown>>>;
}

extension Y<Shown> on List<Shown> {
  static final both = <U>() => E<Map<Shown, U>>;
}

void main() {
  print([C.type, C.inside, C.function, C.alias, C.ofFunction]);
  print([C.list, C.unused, C.method(), C.methodUnused(), C.defaultValue()]);
  print([C.tearOff is E<dynamic> Function(), C.tearOff is E<int> Function()]);
  print([X.type, X.constant, X.inside, X.function, X.alias, X.ofFunction]);
  print([X.list, X.closure()]);
  print([X.tearOff is E<dynamic> Function(), X.tearOff is E<int> Function()]);
  print([D.whole<int>(), D.both<int>(), D.record<int>(), D.function<int>()]);
  print([D.alias<int>(), Y.both<int>(), E<Shown>]);
}
