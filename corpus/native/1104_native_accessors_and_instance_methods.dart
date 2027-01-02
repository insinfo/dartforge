// A getter or setter with `@Native` and the type of some data reads or writes the
// data, as an `external` variable does; with the type of a function, it calls it. An
// instance method gives `this` to the native function as the first argument, a handle
// for an object and a number or a pointer for an extension of one.
import 'dart:ffi';
import 'dart:io';

@Native<Int32>(symbol: 'opterr')
external int get errorFlag;

@Native<Int32>(symbol: 'opterr')
external set errorFlag(int value);

@Native<Int32>()
external int get optind;

@Native<Int32>()
external int opterr;

@Native<Int32 Function()>(symbol: 'getpid')
external int get process;

@Native<Int32 Function()>(symbol: 'getpid')
external int processAgain();

class Base {
  @Native<Int32 Function(Handle, Handle, Size)>(symbol: 'memcmp')
  external int compare(Object other, int length);

  @Native<Int32>(symbol: 'opterr')
  external static int get flag;

  int twice(Object other) => compare(other, 0) + compare(this, 0);
}

class Child extends Base {}

class Other extends Base {
  int compare(Object other, int length) => length + 5;
}

mixin Mixed {
  @Native<Handle Function(Handle, Handle, Size)>(symbol: 'memcpy')
  external Object same(Object other, int length);
}

enum Listed with Mixed { one }

class Generic<T> with Mixed {
  @Native<Handle Function(Handle, Handle, Size)>(symbol: 'memcpy')
  external Generic<T> typed(Object other, int length);

  @Native<Size Function(Handle)>(symbol: 'no_such_symbol')
  external int get missing;
}

// The name of a class of the SDK that the compiler knows.
class _StringBase {
  @Native<Int32 Function(Handle, Int32)>(symbol: 'no_such_symbol')
  external int codeUnitAt(int index);
}

extension Magnitude on int {
  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external int absolute();

  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external int get magnitude;
}

extension type Number(int value) implements int {
  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external int positive();
}

int through(Base base) => base.compare('a', 0);

void main() {
  // The C library of Windows does not have these symbols.
  if (!Platform.isWindows) {
    print([errorFlag, optind, Base.flag]);
    errorFlag = 0;
    print([errorFlag, opterr, Base.flag]);
    opterr = 7;
    print(errorFlag++);
    print([errorFlag, errorFlag += 2, opterr]);
    final address = Native.addressOf<Int32>(opterr);
    address.value = 1;
    print(errorFlag);
    print(process == processAgain());
  } else {
    print([1, 1, 1]);
    print([0, 0, 0]);
    print(7);
    print([8, 10, 10]);
    print(1);
    print(true);
  }

  print([through(Base()), through(Child()), through(Other())]);
  print(Child().twice(1));
  dynamic any = Child();
  print(any.compare(Object(), 0));
  final method = Child().compare;
  print(method('x', 0));

  print(identical(Listed.one.same('x', 0), Listed.one));
  final generic = Generic<int>();
  print([identical(generic.same('x', 0), generic), identical(generic.typed(1, 0), generic)]);
  for (final call in [() => generic.missing, () => _StringBase().codeUnitAt(-1)]) {
    try {
      print(call());
    } on RangeError {
      print('another implementation');
    } on ArgumentError {
      print('no symbol');
    }
  }
  final absolute = (-21).absolute;
  print([(-17).absolute(), (-18).magnitude, Number(-19).positive(), absolute()]);
}
