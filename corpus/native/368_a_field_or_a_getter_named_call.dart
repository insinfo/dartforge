// sdk-wrong: UP68, language specification, "Function Expression Invocation": in `d(5)` only a method `call` makes the object callable, and a field or a getter gives noSuchMethod. The VM 3.6.2 calls the value (the VM 3.14.5 does not), and so does dart2js when the program also reads `call`; dartdevc refuses `d.call(5)`, which reads the member.
// sdk-3.14: vm-right
// `d(5)` and `d.call(5)` are different: the second one reads the member `call`,
// whatever it is, and calls the value.
class Field {
  int Function(int) call = (v) => v + 1;
}

class Getter {
  int Function(int) get call => (v) => v + 1;
}

class Generic {
  Type call<T>(T v) => T;
}

class Method {
  int call(int v) => v + 1;
}

void show(String name, dynamic Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  dynamic field = Field();
  dynamic getter = Getter();
  dynamic method = Method();
  show('field(5)', () => field(5));
  show('field.call(5)', () => field.call(5));
  show('(field.call)(5)', () => (field.call)(5));
  show('getter(5)', () => getter(5));
  show('getter.call(5)', () => getter.call(5));
  show('(getter.call)(5)', () => (getter.call)(5));
  show('method(5)', () => method(5));
  show('method.call(5)', () => method.call(5));
  show('(method.call)(5)', () => (method.call)(5));
  show('field?.call(5)', () => field?.call(5));
  show('getter?.call(5)', () => getter?.call(5));
  dynamic closure = (int v) => v + 2;
  show('closure.call(5)', () => closure.call(5));
  show('closure?.call(5)', () => closure?.call(5));
  dynamic generic = Generic();
  dynamic function = <T>(T v) => T;
  show('generic.call<num>(5)', () => generic.call<num>(5));
  show('function.call<num>(5)', () => function.call<num>(5));
  dynamic nothing = null;
  show('null.call(5)', () => nothing.call(5));
  show('field.call()', () => field.call());
}
