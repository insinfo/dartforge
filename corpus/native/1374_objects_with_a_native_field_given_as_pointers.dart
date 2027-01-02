// A `@Native` function that takes an object with a native field where the C function takes
// a pointer. The field of an object of the program has no value, and the call throws: the
// arguments were all evaluated by then, and the symbol is not looked up. The field of some
// objects of `dart:io` has one, and the function gets it.
import 'dart:ffi';
import 'dart:io';
import 'dart:nativewrappers';

base class Wrapped extends NativeFieldWrapperClass1 {
  @Native<Int32 Function(Pointer<Void>, Pointer<Void>)>(
      symbol: 'no_such_symbol')
  external static int inClass(Wrapped x, Pointer<Void> y);

  @Native<Int32 Function(Pointer<Void>, Int32)>(symbol: 'no_such_symbol')
  external int method(int n);

  @Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
  external int get getter;

  @Native<Int32 Function(Handle, Pointer<Void>)>(symbol: 'no_such_symbol')
  external int asHandle(Wrapped other);
}

base class Below extends Wrapped {
  int get above => super.method(1);
}

base mixin Mixed on NativeFieldWrapperClass1 {
  @Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
  external int mixedIn();
}

base mixin MixedAgain on Mixed {}

base class WithMixins extends Wrapped with Mixed, MixedAgain {}

extension OnWrapped on Wrapped {
  @Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
  external int extended();
}

extension OnAny on NativeFieldWrapperClass1 {
  @Native<Pointer<Void> Function(Pointer<Void>, Pointer<Void>, Size)>(
      symbol: 'memcpy')
  external Pointer<Void> copied(NativeFieldWrapperClass1 x, int size);
}

base class Second extends NativeFieldWrapperClass2 {}

typedef Alias = Wrapped;

final class Two extends Struct {
  @Int32()
  external int a;
  @Int32()
  external int b;
}

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int integer(Wrapped x);

@Native<Void Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external void nothing(Wrapped x);

@Native<Pointer<Void> Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external Pointer<Void> pointer(Wrapped x);

@Native<Double Function(Double, Pointer<Void>)>(symbol: 'no_such_symbol')
external double number(double d, Wrapped x);

@Native<Bool Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external bool boolean(Wrapped x);

@Native<Handle Function(Pointer<Void>, Handle)>(symbol: 'no_such_symbol')
external Object object(Wrapped x, Object o);

@Native<Two Function(Two, Pointer<Void>)>(symbol: 'no_such_symbol')
external Two struct(Two s, Wrapped x);

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol', isLeaf: true)
external int leaf(Wrapped x);

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int nullable(Wrapped? x);

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int below(Below x);

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int second(Second x);

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int alias(Alias x);

@Native<Int32 Function(Pointer<Void>, Pointer<Void>)>(symbol: 'no_such_symbol')
external int base(Pointer<Void> p, NativeFieldWrapperClass1 x);

@Native<Int32 Function(Pointer<Void>, Int32)>(symbol: 'no_such_symbol')
external int ordered(Wrapped x, int n);

@Native<Pointer<Void> Function(Pointer<Void>, Pointer<Void>, Size)>(
    symbol: 'memcpy')
external Pointer<Void> copy(
    NativeFieldWrapperClass1 x, NativeFieldWrapperClass1 y, int size);

@Native<Int32 Function(Pointer<Void>, Pointer<Void>)>(symbol: 'no_such_symbol')
external int both(NativeFieldWrapperClass1 x, NativeFieldWrapperClass1 y);

@Native<Int32 Function(Pointer<Void>, Pointer<Void>)>(symbol: 'no_such_symbol')
external int ofMixins(Pointer<Void> p, MixedAgain x);

T told<T>(String name, T value) {
  print('evaluated $name');
  return value;
}

void main() {
  final tearOff = integer;
  final dynamic unknown = integer;
  final Object context = SecurityContext();
  final Object filter = RawZLibFilter.deflateFilter();
  context as NativeFieldWrapperClass1;
  filter as NativeFieldWrapperClass1;
  final calls = <String, Object? Function()>{
    'integer': () => integer(Wrapped()),
    'nothing': () {
      nothing(Wrapped());
      return 'returned';
    },
    'pointer': () => pointer(Wrapped()),
    'number': () => number(1.5, Wrapped()),
    'boolean': () => boolean(Wrapped()),
    'object': () => object(Wrapped(), 'o'),
    'struct': () => struct(Struct.create<Two>(), Wrapped()),
    'leaf': () => leaf(Wrapped()),
    'nullable': () => nullable(Below()),
    'below': () => below(Below()),
    'second': () => second(Second()),
    'alias': () => alias(Wrapped()),
    'base': () => base(nullptr, Wrapped()),
    'in a class': () => Wrapped.inClass(Wrapped(), nullptr),
    'ordered': () => ordered(told('object', Wrapped()), told('number', 1)),
    'tear-off': () => tearOff(Below()),
    'unknown function': () => unknown(Wrapped()),
    'method': () => told('object', Wrapped()).method(told('number', 1)),
    'method below': () => Below().method(1),
    'method above': () => Below().above,
    'method as a value': () => (Wrapped().method)(1),
    'unknown method': () => (Wrapped() as dynamic).method(1),
    'getter': () => Wrapped().getter,
    'object as a handle': () => Wrapped().asHandle(Wrapped()),
    'method of a mixin': () => WithMixins().mixedIn(),
    'mixin': () => ofMixins(nullptr, WithMixins()),
    'extension': () => Wrapped().extended(),
    'extension of the library': () => context.copied(filter, 0).address != 0,
    'of the library': () => copy(context, filter, 0).address != 0,
    'of the library, unknown function': () =>
        (copy as dynamic)(RawZLibFilter.inflateFilter(), SecurityContext(), 0)
            .address !=
        0,
    'first without a value': () => both(Wrapped(), context),
    'second without a value': () => both(filter, Wrapped()),
  };
  calls.forEach((name, call) {
    try {
      print('$name: ${call()}');
    } on NoSuchMethodError catch (e) {
      print('$name: $e');
    }
  });
  try {
    print(unknown(nullptr));
  } on TypeError {
    print('a pointer: TypeError');
  }
  try {
    print(both(context, filter));
  } on ArgumentError {
    print('a symbol that does not exist: ArgumentError');
  }
}
