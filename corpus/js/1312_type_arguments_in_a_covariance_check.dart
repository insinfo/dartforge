// ddc-wrong: dartdevc 3.6.2 and 3.14.5 stop at the covariance check of a generic method whose parameter has its type variable (UP221); the VM and dart2js are right.
// A method that checks an argument for the superclass's method: the type of the parameter
// has the type arguments of the call. JS366.

class Put<E> {
  void put<T>(covariant Object? x) => print('Put $T $x');
  void two<K, V>(K k, covariant Object? x, [covariant Object? y]) =>
      print('Put $K $V $k $x $y');
}

mixin Narrow<E> {
  void put<T>(List<T> x) => print('Narrow $T $x');
  void two<K, V>(K k, Map<K, V> x, [V? y]) => print('Narrow $K $V $k $x $y');
}

mixin OfClass<E> {
  void put<T>(Map<E, T> x) => print('OfClass $E $T $x');
}

class One extends Put<String> with Narrow<String> {}

class Two<A> extends Put<A> with OfClass<A> {}

abstract class Any {
  void plain<T>(covariant Object? x);
}

class Plain {
  void plain<T>(T Function(T) x) => print('Plain $T');
}

class Three extends Plain implements Any {}

void attempt(String name, void Function() body) {
  try {
    body();
  } on TypeError {
    print('$name rejected');
  }
}

void main() {
  final Put<String> one = One();
  final Put<String> two = Two<String>();
  attempt('num of String', () => one.put<num>(<String>[]));
  attempt('num of int', () => one.put<num>(<int>[1]));
  attempt('inferred', () => one.put(<String>['a']));
  attempt('dynamic', () => one.put<dynamic>(<String>['a']));
  attempt('text', () => one.put<String>('text'));
  attempt('map', () => one.two<String, int>('k', <String, int>{'a': 1}, 2));
  attempt('map key', () => one.two<String, int>('k', <int, int>{1: 1}));
  attempt('map value', () => one.two<String, int>('k', <String, String>{}));
  attempt('optional', () => one.two<String, int>('k', <String, int>{}, 'x'));
  attempt('class', () => two.put<int>(<String, int>{'a': 1}));
  attempt('class key', () => two.put<int>(<int, int>{1: 1}));
  attempt('class value', () => two.put<int>(<String, String>{'a': 'b'}));
  attempt('dynamic call', () => (one as dynamic).put<num>(<String>[]));
  attempt('dynamic call', () => (one as dynamic).put<num>(<int>[3]));
  final put = one.put;
  attempt('tear-off', () => put<num>(<String>[]));
  final Any any = Three();
  attempt('function', () => any.plain<int>((int x) => x));
  attempt('function of num', () => any.plain<int>((num x) => 1));
  attempt('function of String', () => any.plain<int>((String x) => x));
}
