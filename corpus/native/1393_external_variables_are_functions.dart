// An `external` variable is a getter and a setter without a body. With `@Native` the getter
// calls the C function; without an implementation each one throws `NoSuchMethodError`. It is
// a member as any other one: it hides the one that it overrides, a class below it overrides
// it, and `noSuchMethod` does not answer for it.
import 'dart:ffi';
import 'dart:io' show Platform;
import 'dart:nativewrappers';

String said = '';

void show(String name, Object? Function() run) {
  said = '';
  String result;
  try {
    result = '${run()}';
  } catch (e) {
    result = e is NoSuchMethodError ? 'none' : '${e.runtimeType}';
  }
  print('$name: $said$result');
}

int side(int x) {
  said += '($x) ';
  return x;
}

class Field {
  int a = 10;
  int inside() => a;
}

class Accessors {
  int get a => side(20);
  set a(int v) => side(v);
}

class External {
  external int a;
  int inside() => a;
  void writeInside() => a = 1;
}

class ExternalOverField extends Field {
  external int a;
  int above() => super.a;
}

class ExternalOverAccessors extends Accessors {
  external int a;
  void writeAbove() => super.a = 30;
}

class FieldOverExternal extends External {
  int a = 40;
  int above() => super.a;
  void writeAbove() => super.a = 1;
}

class AccessorsOverExternal extends External {
  int get a => side(50);
  set a(int v) => side(v);
}

class ExternalOverExternal extends External {
  external int a;
}

class FinalOverField extends Field {
  external final int a;
  int above() => super.a;
}

class FinalOverAccessors extends Accessors {
  external final int a;
}

mixin ExternalMixin on Field {
  external int a;
}

class Applied extends Field with ExternalMixin {}

mixin AccessorsMixin on External {
  int get a => side(super.a);
}

class AppliedOverExternal extends External with AccessorsMixin {}

class Answers extends External {
  noSuchMethod(Invocation i) => 7;
}

class OnlyAnswers implements External {
  noSuchMethod(Invocation i) => i.isSetter ? side(8) : 9;
}

class AnswersOverField extends ExternalOverField {
  noSuchMethod(Invocation i) => 7;
}

enum Value {
  one;

  external final int a;
}

class Box<E> {
  external E a;
}

class IntBox extends Box<int> {}

extension OnInt on int {
  external int a;
  external int Function(int) call1;
  external static int s;
  int get own => this.a;
}

extension type Wrapped(int v) {
  external int a;
  external int Function(int) call1;
  external static int s;
  int get own => a;
}

void dynamically(String name, dynamic o) {
  show('$name dynamic read', () => o.a);
  show('$name dynamic write', () => o.a = side(3));
  show('$name dynamic update', () => o.a += side(4));
}

void field(String name, Field o) {
  show('$name read', () => o.a);
  show('$name write', () => o.a = side(1));
  show('$name update', () => o.a += side(2));
  show('$name increment', () => o.a++);
  show('$name inside', () => o.inside());
  show('$name pattern', () {
    final Field(:a) = o;
    return a;
  });
  dynamically(name, o);
}

void accessors(String name, Accessors o) {
  show('$name read', () => o.a);
  show('$name write', () => o.a = side(1));
  show('$name update', () => o.a += side(2));
  dynamically(name, o);
}

void variable(String name, External o) {
  show('$name read', () => o.a);
  show('$name write', () => o.a = side(1));
  show('$name update', () => o.a += side(2));
  show('$name increment', () => o.a++);
  show('$name inside', () => o.inside());
  show('$name write inside', () {
    o.writeInside();
    return 0;
  });
  show('$name pattern', () => switch (o) { External(:final a) => a });
  dynamically(name, o);
}

// Getters that are C functions: the object comes first.
extension Absolute on int {
  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external final int absolute;
}

extension type Number(int v) {
  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external final int absolute;
  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int pid;
}

class Process {
  @Native<Int32 Function(Handle)>(symbol: 'getpid')
  external final int pid;
}

class SameProcess extends Process {
  int above() => super.pid;
}

class OtherProcess extends Process {
  int get pid => -1;
}

enum OneProcess {
  one;

  @Native<Int32 Function(Handle)>(symbol: 'getpid')
  external final int pid;
}

base class Native1 extends NativeFieldWrapperClass1 {
  @Native<Int32 Function(Pointer<Void>)>(symbol: 'getpid')
  external final int pid;
}

extension type NativeNumber(Native1 v) {
  @Native<Int32 Function(Pointer<Void>)>(symbol: 'getpid')
  external final int pid;
}

/// The C library of Windows has no `getpid`.
int process(int Function() read) => Platform.isWindows ? 1 : read();

void main() {
  field('field', Field());
  field('external over field', ExternalOverField());
  field('final over field', FinalOverField());
  field('mixin over field', Applied());
  field('noSuchMethod over field', AnswersOverField());
  show('above a field', () => ExternalOverField().above());
  show('above a field, final', () => FinalOverField().above());

  accessors('external over accessors', ExternalOverAccessors());
  accessors('final over accessors', FinalOverAccessors());
  show('above accessors', () {
    ExternalOverAccessors().writeAbove();
    return 0;
  });

  variable('external', External());
  variable('field over external', FieldOverExternal());
  variable('accessors over external', AccessorsOverExternal());
  variable('external over external', ExternalOverExternal());
  variable('mixin over external', AppliedOverExternal());
  variable('noSuchMethod', Answers());
  variable('only noSuchMethod', OnlyAnswers());
  show('above external', () => FieldOverExternal().above());
  show('write above external', () {
    FieldOverExternal().writeAbove();
    return 0;
  });

  show('enum', () => Value.one.a);
  final Box<Object?> box = IntBox();
  show('generic', () => box.a);
  show('generic write', () => box.a = side(1));

  show('extension read', () => 1.a);
  show('extension write', () => 1.a = side(2));
  show('extension update', () => 1.a += side(3));
  show('extension cascade', () => 1..a = side(4));
  show('extension call', () => 1.call1(side(5)));
  show('extension explicit', () => OnInt(side(6)).a);
  show('extension explicit call', () => OnInt(1).call1(side(9)));
  show('extension own', () => 1.own);
  show('extension static', () => OnInt.s);
  show('extension static write', () => OnInt.s = side(7));
  int? no = null;
  show('extension null', () => no?.a);
  show('extension type read', () => Wrapped(1).a);
  show('extension type write', () => Wrapped(1).a = side(8));
  show('extension type call', () => Wrapped(1).call1(side(10)));
  show('extension type own', () => Wrapped(1).own);
  show('extension type static', () => Wrapped.s);

  final pid = process(() => Number.pid);
  show('native extension',
      () => [(-3).absolute, Absolute(side(-4)).absolute, no?.absolute]);
  show('native extension type', () => Number(-5).absolute);
  show('native', () => pid > 0);
  show('native class', () => process(() => Process().pid) == pid);
  show('native above', () => process(() => SameProcess().above()) == pid);
  final Process other = OtherProcess();
  show('native overridden', () => other.pid);
  show('native enum', () => process(() => OneProcess.one.pid) == pid);
  final dynamic one = Process();
  show('native dynamic', () => process(() => one.pid) == pid);
  show('native field', () => Native1().pid);
  show('native field of an extension type', () => NativeNumber(Native1()).pid);
}
