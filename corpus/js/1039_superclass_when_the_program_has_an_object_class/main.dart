// The class of `dart:core` is the superclass of a class without `extends`,
// whatever the name `Object` is in the library.
import 'alias.dart' as alias;

class Object {
  final int level;

  Object(this.level);

  String hello() => 'hello $level';

  @override
  String toString() => 'mine $level';
}

class Strange {
  final int size;

  Strange(this.size);
}

mixin Loud {
  String shout() => 'SHOUT';
}

class Applied = Strange with Loud;

class Explicit extends Object {
  Explicit() : super(7);
}

abstract interface class Shape {
  String hello();
}

class Made implements Shape {
  @override
  String hello() => 'made';
}

String attempt(dynamic Function() read) {
  try {
    return '${read()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void main() {
  final strange = Strange(2);
  final own = Object(5);
  dynamic loose = strange;
  // The program's class is no superclass of the others.
  print([strange is Object, loose is Object, Applied(1) is Object, Made() is Object]);
  print([own is Object, Explicit() is Object]);
  print(attempt(() => loose.hello()));
  print(attempt(() => (loose as dynamic).level));
  print(attempt(() => loose.size));
  // It has a superclass of its own: the members of every object.
  print([own == own, own == Object(5), own.hashCode == own.hashCode]);
  print('$own ${Explicit()} ${own.hello()} ${Explicit().hello()}');
  print(['$strange', '${Made()}'].every((s) => s.startsWith("Instance of '")));
  print({own, own, strange}.length);
  print({own: 1, strange: 2}[own]);
  print(attempt(() => (own as dynamic).missing()));
  print(own.hashCode is int);
  print(tests(1, <int>[1], [own]));
  print(alias.run());
}

List<bool> tests(int x, dynamic integers, dynamic own) =>
    [x is Object, integers is List<Object?>, own is List<Object?>];
