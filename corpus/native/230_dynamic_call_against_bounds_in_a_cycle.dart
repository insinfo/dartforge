// A dynamic call without type arguments takes the instantiation to bounds,
// which does not satisfy a bound that depends on itself.
class Box<E> {
  Type own<T extends List<T>>() => T;
  Type outer<T extends E>() => T;
  Type both<T extends Map<E, T>>([T? value]) => T;
  Type optional<T extends num>([T? value]) => T;
}

Type top<T extends Comparable<T>>([T? value]) => T;

mixin class Node<T extends Node<T>> {}

class Leaf extends Node<Leaf> {}

Type node<N extends Node<N>>() => N;

void call(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError {
    print('$name: TypeError');
  }
}

void main() {
  Type self<T extends Iterable<T>>() => T;
  Type pair<T extends Iterable<S>, S extends T>() => T;
  Type dependent<S extends num, T extends List<S>>() => T;
  Type beside<S extends Comparable<S>, T>() => T;
  Type through<T extends List<S>, S extends Iterable<S>>() => T;
  Type value<T extends Comparable<T>>(T x) => T;
  Type plain<T>() => T;
  final dynamic box = Box<int>();
  call('self', () => (self as dynamic)());
  call('pair', () => (pair as dynamic)());
  call('dependent', () => (dependent as dynamic)());
  call('beside', () => (beside as dynamic)());
  call('through', () => (through as dynamic)());
  call('value', () => (value as dynamic)(1));
  call('plain', () => (plain as dynamic)());
  call('top', () => (top as dynamic)());
  call('node', () => (node as dynamic)());
  call('own', () => box.own());
  call('outer', () => box.outer());
  call('both', () => box.both());
  call('optional', () => box.optional(1));
  // With type arguments, those are checked.
  call('value<num>', () => (value as dynamic)<num>(1));
  call('node<Leaf>', () => (node as dynamic)<Leaf>());
  call('node<Node>', () => (node as dynamic)<Node>());
  call('self<List>', () => (self as dynamic)<List<Never>>());
  call('own<List>', () => box.own<List<int>>());
  // The same through torn-off methods and Function.apply.
  call('own tear-off', () => (box.own as Function)());
  call('apply', () => Function.apply(top, [2]));
  call('apply plain', () => Function.apply(plain, []));
}
