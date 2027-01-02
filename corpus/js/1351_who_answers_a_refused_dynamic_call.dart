// ddc-wrong: a dynamic call that the value of a field or getter refuses runs the `noSuchMethod` of the object that has the member (UP194), and the named arguments come in the order of the call.
// JS386: `o.f(x)`, with a dynamic `o` and `f` a field or a getter, is a call of
// the value: one that refuses it answers by itself, a function or `null` with
// `NoSuchMethodError` and an object with its own `noSuchMethod`. The
// `noSuchMethod` of `o` answers only for its methods and for the names that it
// does not have, and gets the named arguments in the order of their names.
String show(Invocation i) => '${i.memberName == #call ? 'call' : 'other'} '
    '${i.positionalArguments} ${i.namedArguments.values.toList()} ${i.typeArguments.length}';

class V {
  V(this.name);
  final String name;
  int call(int a) => a;
  @override
  dynamic noSuchMethod(Invocation i) => '$name.nsm ${show(i)}';
}

class Self {
  dynamic get me => this;
  dynamic get f => (int a) => a;
  dynamic _private = (int a) => 'private $a';
  dynamic field;
  dynamic late_ = (int a) => a;
  static int count = 0;
  dynamic get counted {
    count++;
    return (int a) => a;
  }

  int call(int a) => a * 10;
  int method(int a, {int b = 0, int z = 0}) => a + b + z;
  T generic<T>(T a, {int? b, int? z}) => a;
  @override
  dynamic noSuchMethod(Invocation i) => 'self.nsm ${show(i)}';
}

mixin Mixed {
  dynamic get mixed => <T extends num>(T a) => '$a';
}

class Sub extends Self with Mixed {
  @override
  dynamic get f => (String a, {required int n}) => '$a$n';
  dynamic superF() => super.f;
}

abstract class Shape {
  dynamic get forwarded;
  dynamic get function;
}

class Forward implements Shape {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.isGetter ? (i.memberName == #function ? (int a) => a : null) : 'forward.nsm ${show(i)}';
}

class Gen<T> {
  Gen(this.f);
  dynamic f;
  T Function(T) get id => (T x) => x;
  @override
  dynamic noSuchMethod(Invocation i) => 'gen.nsm ${show(i)}';
}

class Write {
  int written = 0;
  dynamic _value = (int a) => a;
  set only(int v) => written = v;
  set _only(int v) => written = v;
  set overridden(dynamic v) => _value = v;
  dynamic get overridden => _value;
  dynamic get nothing {}
  @override
  dynamic noSuchMethod(Invocation i) => 'write.nsm ${i.isMethod} ${show(i)}';
}

class Below extends Write {
  @override
  set overridden(dynamic v) => _value = null;
}

abstract class Setter {
  set forwarded(int v);
}

class ForwardSetter implements Setter {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.isMethod ? 'setter.nsm ${show(i)}' : null;
}

extension type Box(dynamic o) {}

void t(String name, Object? Function() f) {
  Object? r;
  try {
    r = f();
  } on NoSuchMethodError {
    r = 'NoSuchMethodError';
  }
  print('$name: $r');
}

int order(int x) {
  print('  argument $x');
  return x;
}

void main() {
  dynamic o = Self();
  t('me ok', () => o.me(4));
  t('me many', () => o.me(4, 5));
  t('f ok', () => o.f(4));
  t('f many', () => o.f(4, 5));
  t('f none', () => o.f());
  t('private ok', () => o._private(1));
  t('private many', () => o._private(1, 2));
  t('private missing', () => o._none(1, 2));
  t('field null', () => o.field(1));
  t('field null, args', () => o.field(order(1), order(2)));
  t('missing, args', () => o.none(order(1), order(2)));
  o.field = V('v');
  t('field object ok', () => o.field(1));
  t('field object many', () => o.field(1, 2));
  t('field object types', () => o.field<int>(1));
  o.field = V('v').call;
  t('field tear-off ok', () => o.field(1));
  t('field tear-off many', () => o.field(1, 2));
  o.field = o.noSuchMethod;
  t('field nsm tear-off', () => o.field(1, 2));
  o.field = print;
  t('field print two', () => o.field(1, 2));
  o.field = 'text';
  t('field text', () => o.field(1));
  o.field = [1];
  t('field list', () => o.field(0));
  t('late many', () => o.late_(1, 2));
  t('counted', () => o.counted(1, 2));
  print(Self.count);
  t('method ok', () => o.method(1, z: 2, b: 3));
  t('method name', () => o.method(1, zz: 1, b: 2));
  t('method many', () => o.method(1, 2, z: 1, b: 2));
  t('method none', () => o.method(z: 1, b: 2));
  t('method types', () => o.method<int>(1, z: 1, b: 2));
  t('generic types', () => o.generic<int, int>(1, z: 1, b: 2));
  t('missing names', () => o.none(1, z: order(1), a: order(2), m: order(3)));
  t('self names', () => o(1, z: 1, b: 2));
  t('self.call names', () => o.call(1, z: 1, b: 2));
  t('object names', () => (o..field = V('w')).field(1, z: 1, b: 2));
  o = Sub();
  t('sub f ok', () => o.f('a', n: 1));
  t('sub f missing', () => o.f('a'));
  t('sub f name', () => o.f('a', m: 1));
  t('sub mixed', () => o.mixed(1));
  t('sub mixed types', () => o.mixed<int, int>(1));
  t('super f', () => o.superF()(1, 2));
  o = Forward();
  t('forwarded', () => o.forwarded(1));
  t('function ok', () => o.function(1));
  t('function many', () => o.function(1, 2));
  t('forward none', () => o.none(1));
  o = Gen<int>((int x) => x);
  t('gen f many', () => o.f(1, 2));
  t('gen id ok', () => o.id(1));
  t('gen id many', () => o.id(1, 2));
  o = Write();
  o.only = 1;
  o._only = 2;
  t('setter only', () => o.only(1));
  t('private setter only', () => o._only(1, z: 1, b: 2));
  t('no return', () => o.nothing(1));
  o = Below();
  t('setter below, before', () => o.overridden(1));
  o.overridden = 1;
  t('setter below, after', () => o.overridden(1));
  o = ForwardSetter();
  o.forwarded = 1;
  t('forwarded setter', () => o.forwarded(1));
  o = (f: (int a) => a, n: null, 3);
  t('record ok', () => o.f(1));
  t('record many', () => o.f(1, 2));
  t('record null', () => o.n(1));
  t('record missing', () => o.g(1));
  t('record positional', () => o.$1(1));
  o = [1, 2];
  t('list length', () => o.length(1));
  t('list first', () => o.first(1));
  o = 'abc';
  t('string length', () => o.length(1));
  o = 5;
  t('int isEven', () => o.isEven(1));
  t('int missing', () => o.none(1));
  o = null;
  t('null missing', () => o.none(1));
  o = Box(Self());
  t('extension type', () => o.f(1, 2));
}
