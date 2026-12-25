// The fields of a `Struct`/`Union` written as `external` accessors: each getter
// takes its place in the layout, between the variables, and the setter of the
// same name that comes after it stores to the same place.
import 'dart:ffi';

final class Mixed extends Struct {
  @Uint8()
  external int first;

  @Int32()
  external int get second;
  external set second(int value);

  @Array(3)
  external Array<Uint8> get bytes;

  @Double()
  external double get ratio;
  external set ratio(double value);

  @Bool()
  external bool get flag;
  external set flag(bool value);

  external Pointer<Int16> get link;
  external set link(Pointer<Int16> value);

  @Uint16()
  external int last;
}

@Packed(1)
final class Tight extends Struct {
  @Int8()
  external int get kind;
  external set kind(int value);

  @Int64()
  external int get value;
  external set value(int v);
}

final class Either extends Union {
  @Uint32()
  external int get word;
  external set word(int value);

  @Array(4)
  external Array<Uint8> get bytes;
}

final class Outer extends Struct {
  @Int8()
  external int tag;

  external Either get inner;
  external set inner(Either value);

  external Tight get tight;
}

/// By value through a C signature: the leaves of the layout count.
Outer swap(Outer value) {
  value.tag += 1;
  value.inner.word += 256;
  value.tight.value = -value.tight.value;
  return value;
}

typedef SwapNative = Outer Function(Outer);

void main() {
  print([sizeOf<Mixed>(), sizeOf<Tight>(), sizeOf<Either>(), sizeOf<Outer>()]);

  final m = Struct.create<Mixed>();
  m.first = 255;
  m.second = -7;
  m.bytes[2] = 9;
  m.ratio = 1.5;
  m.flag = true;
  m.link = Pointer<Int16>.fromAddress(4096);
  m.last = 65535;
  print([m.first, m.second, m.bytes[0], m.bytes[2], m.ratio, m.flag]);
  print([m.link.address, m.last]);

  m.second += 10;
  m.second++;
  print([m.second, m.second = 5, m.second]);

  // The accessors by name, not by the static type.
  final dynamic d = m;
  d.second = 41;
  d.ratio = 2.25;
  print([d.second, d.ratio, d.bytes is Array<Uint8>, d.first]);
  try {
    d.bytes = m.bytes;
  } on NoSuchMethodError {
    print('no setter');
  }
  try {
    d.second = 'text';
  } on TypeError {
    print('type error');
  }

  final o = Struct.create<Outer>();
  o.tag = 3;
  o.inner.word = 0x01020304;
  o.tight
    ..kind = -2
    ..value = 1 << 40;
  print([for (var i = 0; i < 4; i++) o.inner.bytes[i]]);
  final other = Struct.create<Outer>()..inner = o.inner;
  print([other.tag, other.inner.word, o.tight.kind, o.tight.value]);

  final callback = NativeCallable<SwapNative>.isolateLocal(swap);
  final back = callback.nativeFunction.asFunction<SwapNative>()(o);
  print([back.tag, back.inner.word, back.tight.kind, back.tight.value]);
  print([o.tag, o.inner.word, o.tight.value]);
  callback.close();
}
