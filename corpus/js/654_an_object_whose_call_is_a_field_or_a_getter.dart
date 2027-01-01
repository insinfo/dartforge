// vm-wrong: a dynamic invocation of an object calls its method `call`; a field or a getter with that name is not a method, and `noSuchMethod` gets `#call` (language specification, "Function Expression Invocation"; tests/language/call/method_must_not_be_field_test.dart and method_must_not_be_getter_test.dart). The VM 3.6.2 calls the value of the field or getter; the VM 3.14.5, DDC and dart2js do not.
// sdk-3.14: vm-right
class Field {
  int Function(int) call = (v) => v + 1;
}

class LateField {
  late final int Function(int) call;
}

class Getter {
  int Function(int) get call => (v) => v + 1;
}

class NotAFunction {
  dynamic get call => 3;
}

class Generic<T> {
  T Function(T) call;
  Generic(this.call);
}

class Nothing {
  @override
  dynamic noSuchMethod(Invocation i) =>
      'noSuchMethod ${i.memberName} ${i.isMethod} ${i.positionalArguments}';
}

class Method {
  int call(int v) => v + 1;
}

class BelowMethod extends Method {
  int call(int v) => super.call(v) * 10;
}

class Named {
  String call(int v, {int by = 1}) => '$v $by';
}

void run(String name, dynamic Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  dynamic field = Field();
  dynamic late = LateField()..call = (v) => v + 2;
  dynamic getter = Getter();
  dynamic notAFunction = NotAFunction();
  dynamic generic = Generic<int>((v) => v + 3);
  dynamic nothing = Nothing();
  dynamic method = Method();
  dynamic below = BelowMethod();
  dynamic named = Named();
  run('field', () => field(5));
  run('late field', () => late(5));
  run('getter', () => getter(5));
  run('not a function', () => notAFunction(5));
  run('generic', () => generic(5));
  run('nothing', () => nothing(5));
  run('method', () => method(5));
  run('below', () => below(5));
  run('named', () => named(5, by: 2));
  run('wrong arguments', () => method(5, 6));
  // As an argument and in a list, the object is still not a function.
  run('is Function', () => '${field is Function} ${method is Function}');
  run('map', () => [1, 2].map((v) => method(v)).toList());
}
