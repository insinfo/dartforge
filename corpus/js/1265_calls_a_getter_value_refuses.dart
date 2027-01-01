// ddc-wrong: a getter whose value does not accept the call gives it to the `noSuchMethod` of the object that has the getter (UP194).
// JS347: `o.f(x)`, with `f` a field or a getter of type `Function` or `dynamic`,
// calls the value: one that does not accept the arguments throws
// `NoSuchMethodError`, whatever the `noSuchMethod` of `o` says.
class A {
  Function any = () => 'any';
  dynamic dyn = (int x) => 'dyn $x';
  Function get g => ({int? n}) => 'g $n';
  dynamic nul;
  dynamic number = 3;
  dynamic gen = <T>(T x) => '$T $x';
  Function first = (int x) => x;
  @override
  dynamic noSuchMethod(Invocation i) => 'A.noSuchMethod ${i.memberName}';
}

class P {
  Function any = () => 'any';
  dynamic dyn = (int x) => 'dyn $x';
  dynamic nul;
  Function get g {
    print('get');
    return ({int? n}) => 'g $n';
  }

  void inside() {
    check('inside', () => any(1));
  }
}

class C {
  call() => 'call';
  @override
  dynamic noSuchMethod(Invocation i) => 'C.noSuchMethod ${i.positionalArguments}';
}

int arg(int x) {
  print('arg');
  return x;
}

void check(String label, Object? Function() f) {
  Object? r;
  try {
    r = f();
  } on NoSuchMethodError {
    r = 'NoSuchMethodError';
  } on TypeError {
    r = 'TypeError';
  }
  print('$label: $r');
}

void main() {
  final a = A(), p = P();
  check('any', () => a.any());
  check('any(1)', () => a.any(1));
  check('any(n:)', () => a.any(n: 1));
  check('any<int>', () => a.any<int>());
  check('dyn(1)', () => a.dyn(1));
  check('dyn()', () => a.dyn());
  check('g(n:)', () => a.g(n: 2));
  check('g(m:)', () => a.g(m: 2));
  check('nul()', () => a.nul());
  check('number()', () => a.number());
  check('gen<int>', () => a.gen<int>(1));
  check('gen', () => a.gen(1));
  check('gen<int,int>', () => a.gen<int, int>(1));
  check('p any(1)', () => p.any(1));
  check('p dyn()', () => p.dyn());
  check('p nul()', () => p.nul());
  check('p g(n: arg)', () => p.g(n: arg(2)));
  check('p g(arg)', () => p.g(arg(2)));
  p.inside();
  p.any = C().call;
  p.dyn = C();
  check('C', () => p.any());
  check('C(1)', () => p.any(1));
  check('C dyn(1)', () => p.dyn(1));
}
