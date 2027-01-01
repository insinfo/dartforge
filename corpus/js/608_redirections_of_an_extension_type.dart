// Redirects cover fixed, inferred, nested and changed type arguments, including
// a raw alias and a different primary constructor. Calls through instantiated
// and generic constructor tear-offs check the target's named default and
// runtime types.
typedef Alias<X> = Target<X, List<X>>;

extension type Source<T>(Object? data) {
  factory Source.primary(T x) = Primary<T>.value;
  factory Source.list(T x) = Target<T, List<T>>.make;
  factory Source.inferred(T x) = Target.make;
  factory Source.fixed(T x) = Target<T, num>.make;
}
extension type Primary<T>.value(T item) implements Source<T> {}

extension type Target<T, U>(Object? data) implements Source<T> {
  factory Target.make(Object? x, {String tag = 'default'}) {
    print('$T/$U/$tag');
    return Target(x);
  }
  factory Target.chain(Object? x, {String tag}) = Target<T, Never>.make;
}
void main() {
  Source<int>.list(1);
  Source<String>.fixed('x');
  Source<double>.inferred(0);
  Target<int, Object>.chain(0);
  final make = Target<double, num>.chain;
  make(0, tag: 'tear-off');
  print(Source<String>.primary('primary').data);
  final raw = Source.list;
  raw<num>(3);
  final alias = Alias.make;
  alias<String>('s', tag: 'alias');
}
