// `Object` is here another name of `A`, whose superclass is still the class of
// `dart:core`.
class A {
  String who() => 'A';
}

class B extends A {}

typedef Object = A;

String run() {
  final a = A();
  final Object b = B();
  final dynamic loose = a;
  return '${a.who()} ${b.who()} ${loose is Object} ${1 is Object} ${a == a} ${a == b} '
      '${[a, b].every((x) => x.toString().startsWith('Instance of'))} ${tests(1, <int>[1], [a])}';
}

List<bool> tests(int x, dynamic integers, dynamic own) =>
    [x is Object, integers is List<Object?>, own is List<Object?>];
