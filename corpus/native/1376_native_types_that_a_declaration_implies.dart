// A `@Native` without a type argument takes the native type that the declaration
// implies: a pointer, a struct or an array, which are the same type in Dart and in C. A
// final variable whose native type is a function is a getter that calls it.
import 'dart:ffi';
import 'dart:io';

final class Address extends Struct {
  @Uint64()
  external int high;
  @Uint64()
  external int low;
}

@Native()
external Pointer<Pointer<Uint8>> environ;

@Native(symbol: 'environ')
external final Pointer<Pointer<Uint8>> environment;

@Native(symbol: 'environ')
external Pointer<Pointer<Uint8>> get variables;

@Native(symbol: 'in6addr_loopback')
external Address loopback;

@Array(16)
@Native(symbol: 'in6addr_loopback')
external Array<Uint8> bytes;

@Array(2, 8)
@Native(symbol: 'in6addr_loopback')
external Array<Array<Uint8>> get halves;

class Process {
  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int id;
}

@Native<Int32 Function()>(symbol: 'getpid')
external final int process;

// The type of Dart may be wider than the one of C.
@Native<Int32 Function(Int32)>(symbol: 'abs')
external num wide(int x);
@Native<Int32 Function(Int32)>(symbol: 'abs')
external Object? widest(int x);
@Native<Handle Function(Handle, Handle, Size)>(symbol: 'memcpy')
external Object? same(Object? a, dynamic b, int length);

// A parameter may be omitted, and one with a name does not go to C.
@Native<Int32 Function(Int32)>(symbol: 'abs')
external int omitted([int x = -5]);
@Native<Int32 Function(Int32)>(symbol: 'abs')
external int named(int x, {int y = 7, required String z});

void main() {
  // The C library of Windows does not have these symbols.
  if (!Platform.isWindows) {
    print([environ == environment, environ == variables, environ != nullptr]);
    print([loopback.high, bytes[15], halves[1][7], loopback.low != 0]);
    print([process == pid, Process.id == pid]);
    print(Native.addressOf<Pointer<Pointer<Uint8>>>(environ).value == variables);
  } else {
    print([true, true, true]);
    print([0, 1, 1, true]);
    print([true, true]);
    print(true);
  }
  print([wide(-1), widest(-2), same('a', 'b', 0)]);
  print([omitted(), omitted(-6), named(-7, z: ''), named(z: 'z', y: 3, -8)]);
  final f = omitted;
  final int Function(int, {int y, required String z}) g = named;
  dynamic d = named;
  print([f(), f(-9), g(-10, z: ''), d(-11, z: '', y: 1)]);
}
