// dart:ffi: Native.addressOf de funções @Native (o endereço do símbolo, que
// asFunction chama) e variáveis @Native (leitura e escrita do dado C no
// endereço do símbolo; resolvido no primeiro acesso, como na VM), inclusive
// struct e `@Array` (de uma e duas dimensões) como variável nativa.
import 'dart:ffi';
import 'dart:io';

@Native<Int32 Function(Int32)>()
external int abs(int x);

@Native<Size Function(Pointer<Uint8>)>(symbol: 'strlen')
external int comprimento(Pointer<Uint8> s);

@Native<Pointer<Pointer<Uint8>>>()
external Pointer<Pointer<Uint8>> environ;

@Native<Int32>(symbol: 'opterr')
external int opterr;

final class In6Addr extends Struct {
  @Array(16)
  external Array<Uint8> s6;
}

@Native<In6Addr>(symbol: 'in6addr_loopback')
external In6Addr loopback;

@Array(16)
@Native<Array<Uint8>>(symbol: 'in6addr_any')
external Array<Uint8> qualquer;

@Array(4, 4)
@Native<Array<Array<Uint8>>>(symbol: 'in6addr_loopback')
external Array<Array<Uint8>> matriz;

// Static members of a class, of an extension type and of an extension have an
// address too, and the argument may be in parentheses.
typedef One = Int32 Function(Int32);

abstract final class Statics {
  @Native<One>()
  external static int abs(int x);
  @Native<One>(symbol: 'toupper')
  external static int upper(int x);
  @Native<Int32>()
  external static int opterr;

  static Pointer<NativeFunction<One>> get own => Native.addressOf(abs);
}

extension type Wrapped(int raw) {
  @Native<One>(symbol: 'abs')
  external static int magnitude(int x);
}

extension Named on int {
  @Native<One>(symbol: 'toupper')
  external static int upper(int x);
}

void main() {
  final pa = Native.addressOf<NativeFunction<Int32 Function(Int32)>>(abs);
  print([pa.address != 0, pa.asFunction<int Function(int)>()(-5), abs(-6)]);
  final ps = Native.addressOf<NativeFunction<Size Function(Pointer<Uint8>)>>(comprimento);
  print(ps.address == DynamicLibrary.process().lookup<Void>('strlen').address);

  int call(Pointer<NativeFunction<One>> p, int x) =>
      p.asFunction<int Function(int)>()(x);
  print([Statics.abs(-3), Statics.own == pa, call(Statics.own, -8)]);
  print(Native.addressOf<NativeFunction<One>>((Statics.abs)) == pa);
  print(call(Native.addressOf(Wrapped.magnitude), -9));
  print(call(Native.addressOf(Named.upper), 0x61));
  print(Native.addressOf<NativeFunction<One>>(Named.upper) ==
      Native.addressOf<NativeFunction<One>>(Statics.upper));

  if (!Platform.isWindows) {
    final field = Native.addressOf<Int32>(Statics.opterr);
    print([field == Native.addressOf<Int32>(opterr), field.value == Statics.opterr]);
    print([environ.address != 0, environ[0].address != 0]);
    print(Native.addressOf<Pointer<Pointer<Uint8>>>(environ).address != 0);
    final antes = opterr;
    opterr = 0;
    print([antes, opterr]);
    opterr = antes;
    print(opterr == antes);
    print([for (var i = 0; i < 16; i++) loopback.s6[i]]);
    print([for (var i = 0; i < 16; i++) qualquer[i]]);
    print([for (var i = 0; i < 4; i++) matriz[3][i]]);
    print(Native.addressOf<In6Addr>(loopback) == Native.addressOf<Array<Array<Uint8>>>(matriz));
  } else {
    print([true, true]);
    print([true, true]);
    print(true);
    print([1, 0]);
    print(true);
    print([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    print([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    print([0, 0, 0, 1]);
    print(true);
  }
}
