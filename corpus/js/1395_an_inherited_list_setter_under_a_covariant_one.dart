// A setter that a list inherits and that the word `covariant` of an interface makes
// covariant checks its value, at every level: the setter of the SDK, and one that is
// written through `List<num>`.
import 'dart:collection';

const Object? text = 'text';

abstract class TakesAny {
  set first(covariant Object? v);
  set last(covariant Object? v);
  set length(covariant num v);
}

mixin AddsAny implements TakesAny {}

class Numbers extends ListBase<int> {
  final List<int> kept = [1, 2];

  @override
  int get length => kept.length;
  @override
  set length(int v) => print('length $v');
  @override
  int operator [](int i) => kept[i];
  @override
  void operator []=(int i, int v) {
    print('at $i');
    kept[i] = v;
  }
}

class WithFirst extends Numbers {
  @override
  int get first => 1;
  @override
  set first(int v) => print('first $v');
}

class Applied extends Numbers with AddsAny {}

class Under extends WithFirst with AddsAny {}

abstract class Middle extends WithFirst implements TakesAny {}

class Below extends Middle {}

void attempt(String name, void Function() body) {
  try {
    body();
    print('$name taken');
  } on TypeError {
    print('$name TypeError');
  }
}

void all(String name, TakesAny any, List<num> numbers, dynamic d) {
  print(name);
  attempt('first', () => any.first = text);
  attempt('last', () => any.last = text);
  attempt('length', () => any.length = 1.5);
  attempt('first of List<num>', () => numbers.first = 1.5);
  attempt('last of List<num>', () => numbers.last = 1.5);
  attempt('dynamic first', () => d.first = text);
  attempt('dynamic last', () => d.last = text);
  attempt('dynamic length', () => d.length = 1.5);
  numbers.first = 5;
  any.last = 6;
  d.length = 7;
  print(numbers);
}

void main() {
  final a = Applied(), u = Under(), b = Below();
  attempt('Applied.first', () => a.first = text);
  attempt('Under.first', () => u.first = text);
  attempt('Below.first', () => b.first = text);
  all('Applied', a, a, a);
  all('Under', u, u, u);
  all('Below', b, b, b);
}
