// ddc-wrong: dartdevc 3.6.2 looks for a method in `d.call(5)` with a dynamic `d`, and does not read the field or getter `call` (NoSuchMethodError); the VM is right.
// `object.call(5)` names the member: a field is read, a getter is called, and the
// value is called; a method `call` is called.
class Field {
  int Function(int) call = (v) => v + 1;
}

class LateField {
  late final int Function(int) call;
}

class Getter {
  int Function(int) get call => (v) => v + 2;
}

class Generic<T> {
  T Function(T) call;
  Generic(this.call);
}

class Handles {
  int Function(int) get call => (v) => v + 4;
  @override
  dynamic noSuchMethod(Invocation i) => 'noSuchMethod ${i.memberName}';
}

class Method {
  int call(int v) => v + 5;
}

void run(String name, dynamic Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  final typedField = Field();
  final typedGetter = Getter();
  final typedGeneric = Generic<int>((v) => v + 3);
  dynamic field = typedField;
  dynamic late = LateField()..call = (v) => v + 7;
  dynamic getter = typedGetter;
  dynamic generic = typedGeneric;
  dynamic handles = Handles();
  dynamic method = Method();
  run('typed field', () => typedField.call(5));
  run('typed getter', () => typedGetter.call(5));
  run('typed generic', () => typedGeneric.call(5));
  run('field', () => field.call(5));
  run('late field', () => late.call(5));
  run('getter', () => getter.call(5));
  run('generic', () => generic.call(5));
  run('handles', () => handles.call(5));
  run('method', () => method.call(5));
  run('(field)', () => (field.call)(5));
  run('(getter)', () => (getter.call)(5));
  run('(method)', () => (method.call)(5));
  run('twice', () => field.call.call(5));
  field.call = (int v) => v * 100;
  run('written', () => '${field.call(5)} ${typedField.call(5)}');
}
