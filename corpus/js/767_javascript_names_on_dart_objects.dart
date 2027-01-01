// ddc-wrong: with dartdevc 3.6.2 and 3.14.5 a dynamic call of a name that JavaScript gives to every object reaches the JavaScript method (UP116); the VM and dart2js find no such member.
// Names that every JavaScript object or function has (`valueOf`,
// `hasOwnProperty`, `bind`…) and no Dart one: a dynamic use finds nothing, or
// the `noSuchMethod` of the class.

class A {
  final int value = 1;
  int f(int a) => a;
  int Function(int) closure = (a) => a + 1;
}

class B extends A {
  @override
  dynamic noSuchMethod(Invocation i) =>
      '${i.memberName == #valueOf} ${i.isMethod} ${i.positionalArguments}';
}

/// These members are its own.
class C {
  int valueOf() => 1;
  int bind(int a) => a;
  bool get hasOwnProperty => true;
  int Function(int) toLocaleString = (a) => a * 2;
  int Function(int) caller = (a) => a * 3;
  int arguments(int a) => a * 4;
}

enum E { a }

int top(int a) => a;

Object? use(Object? Function() body) {
  try {
    return body();
  } on NoSuchMethodError {
    return '-';
  }
}

void all(String name, dynamic o) {
  final calls = [
    use(() => o.valueOf()),
    use(() => o.hasOwnProperty('value')),
    use(() => o.isPrototypeOf(1)),
    use(() => o.propertyIsEnumerable('value')),
    use(() => o.toLocaleString()),
    use(() => o.constructor()),
    use(() => o.bind(null)),
    use(() => o.apply(null, [1])),
    use(() => o.__defineGetter__('a', 1)),
    use(() => o.caller(1)),
    use(() => o.arguments()),
    use(() => o.charCodeAt(0)),
    use(() => o.push(1)),
    use(() => o.toFixed(1)),
    use(() => o.getTime()),
  ];
  final reads = [
    use(() => o.valueOf),
    use(() => o.hasOwnProperty),
    use(() => o.constructor),
    use(() => o.bind),
    use(() => o.caller),
    use(() => o.prototype),
    use(() => o.__proto__),
    use(() => o.size),
    use(() => o.byteLength),
  ];
  print('$name ${calls.join(' ')} | ${reads.join(' ')}');
}

void main() {
  all('closure', (int a) => a);
  all('top', top);
  all('method', A().f);
  all('object', A());
  all('enum', E.a);
  all('type', A);
  all('symbol', #a);
  all('record', (1, a: 2));
  all('int', 1);
  all('double', 1.5);
  all('bool', true);
  all('string', 'abc');
  all('list', [1]);
  all('map', {'a': 1});
  all('set', {1});
  all('error', StateError('m'));
  all('bigint', BigInt.one);
  all('null', null);

  final dynamic b = B();
  print('${b.valueOf()} | ${b.valueOf(1, 2)} | ${b.hasOwnProperty('a')} | ${b.valueOf}');
  final dynamic c = C();
  print('${c.valueOf()} ${c.bind(2)} ${c.hasOwnProperty} ${c.toLocaleString(4)} '
      '${c.caller(5)} ${c.arguments(6)}');
  final dynamic a = A();
  print('${a.closure(1)} ${a.f(3)}');
  final dynamic f = (int a) => a;
  print('${f(1)} ${f.call(2)} ${f.toString() == '$f'} ${f.hashCode == f.hashCode}');
  // JavaScript throws an error of its own when these two are read.
  for (final call in [() => f.caller(1), () => f.arguments(1)]) {
    try {
      call();
    } catch (e) {
      print('$e'.startsWith('NoSuchMethodError'));
    }
  }
  final dynamic record = (valueOf: () => 1, bind: 2, hasOwnProperty: 3);
  print('${record.valueOf()} ${record.bind} ${record.hasOwnProperty}');
}
