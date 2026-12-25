// A generic method called through `dynamic` without type arguments: bounds that
// depend on the class or on another parameter, optional and named arguments.
mixin Methods<T extends num> {
  String optional<R extends num>([R? value]) => '$R $value';
  String bound<R extends T>({R? value}) => '$R $value';
  String named<R extends num>({R? value}) => '$R $value';
  String pair<A extends num, B extends A>(A a, {B? b}) => '$A $B $a $b';
  Type plain<R>() => R;
}

class Box<T extends num> with Methods<T> {}

void main() {
  dynamic box = Box<int>();
  print('optional ${box.optional()}');
  print('positional ${box.optional(1)}');
  print('named ${box.named(value: 2)}');
  print('omitted ${box.named()}');
  print('dependent ${box.pair(3, b: 4)}');
  dynamic bound = box.bound;
  print('tearoff ${bound(value: 5)}');
  print('unbounded ${box.plain()}');
  print('explicit ${box.optional<int>(6)}');
  dynamic map = {'a': 7};
  print('map ${map.map((k, v) => MapEntry(k, v))}');
  print('cast ${map.cast()}');
}
