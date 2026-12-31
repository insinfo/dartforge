// `Invocation.namedArguments` of `noSuchMethod` gives the names of the
// source, also when a class has members with those names and the
// production output shortens the keys of the named arguments.
class Other {
  int foo = 1;
  int bar(int x) => x;
  int beta = 4;
  int alpha = 3;
  String get baz => 'b';
  set qux(int v) {}
}

class Catch {
  @override
  dynamic noSuchMethod(Invocation i) {
    final names = i.namedArguments.keys.map((s) => '$s').toList()..sort();
    return '${i.memberName} ${i.isGetter} ${i.isSetter} ${i.isMethod} '
        '${i.positionalArguments} $names ${i.namedArguments[#alpha]}';
  }
}

void main() {
  final o = Other();
  print('${o.foo} ${o.bar(2)} ${o.alpha} ${o.beta} ${o.baz}');
  o.qux = 4;
  final dynamic d = Catch();
  print(d.foo);
  print(d.bar(5));
  print(d.baz);
  print(d.bar(6, alpha: 7));
  print(d.bar(6, beta: 8, alpha: 9));
  print(d.other(gamma: 1));
  print(d(baz: 10, foo: 2));
  d.qux = 8;
  print(#foo == Symbol('foo'));
  print(#bar);
  print(Symbol('alpha'));
  print(const Symbol('qux') == #qux);
}
