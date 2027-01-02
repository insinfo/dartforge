// The annotations of `dart:ffi` count by their constant value, and the types in
// them by what the names mean in the library, not by how they are written: a
// class of the program can have the name of a class of `dart:ffi`, and a type,
// a symbol or a whole annotation can have a name of its own.
import 'dart:ffi';
import 'dart:ffi' as ffi;
import 'dart:io';

// Classes of the program with names of `dart:ffi`.
final class Array extends Struct {
  @Uint8()
  external int value;
}

final class Size extends Struct {
  @Int32()
  external int width;
  @Int32()
  external int height;
}

final class Arrays extends Struct {
  @ffi.Array(2)
  external ffi.Array<Array> values;
  @ffi.Array(2, 3)
  external ffi.Array<ffi.Array<Array>> tables;
}

@Native<Size Function(Int32 a, Int32 b)>(symbol: 'div')
external Size divide(int a, int b);

@Native<ffi.Size Function(Pointer<Uint8>)>(symbol: 'strlen')
external int length(Pointer<Uint8> text);

// Aliases, in the signature and for the whole annotation.
typedef WORD = Int32;
typedef Quotient = Size;
typedef Divide<T extends NativeType> = Quotient Function(T a, WORD b);
typedef OnWords = Native<WORD Function(WORD)>;

@Native<Divide<WORD>>(symbol: 'div')
external Quotient divideAgain(int a, int b);

@OnWords(symbol: 'abs')
external int absoluteByAlias(int a);

// A mapping with a prefix, and one that is a constant.
@ffi.AbiSpecificIntegerMapping({
  ffi.Abi.macosArm64: ffi.Int32(),
  ffi.Abi.macosX64: ffi.Int32(),
  ffi.Abi.linuxX64: ffi.Int32(),
  ffi.Abi.linuxArm64: ffi.Int32(),
  ffi.Abi.windowsX64: ffi.Int32(),
  ffi.Abi.windowsArm64: ffi.Int32(),
})
final class Word extends ffi.AbiSpecificInteger {
  const Word();
}

const arm = Abi.linuxArm64;
const mapping = AbiSpecificIntegerMapping({
  Abi.macosArm64: Int16(),
  Abi.macosX64: Int16(),
  Abi.linuxX64: WordOf16(),
  arm: Int16(),
  Abi.windowsX64: Int16(),
  Abi.windowsArm64: Int16(),
});

typedef WordOf16 = Int16;

@mapping
final class Half extends AbiSpecificInteger {
  const Half();
}

final class Words extends Struct {
  @Word()
  external int a;
  @Half()
  external int b;
  @Half()
  external int c;
}

// The symbol is any constant.
const start = 'a';
const name = '${start}bs';

abstract final class Names {
  static const absolute = 'abs';
  @Native<Word Function(Word)>(symbol: absolute)
  external static int ofClass(int a);
}

@Native<Int32 Function(Int32)>(symbol: name)
external int absoluteByName(int a);

@Native<Int32 Function(Int32)>(symbol: 'a' 'bs')
external int absoluteByPieces(int a);

// The annotation is a constant, or one that another constant chooses.
const onAbs = Native<Int32 Function(Int32)>(symbol: 'abs');
const onOther = Native<Int32 Function(Int32)>(symbol: 'no_such_symbol');
const chosen = bool.fromEnvironment('no.such.name') ? onOther : (onAbs);
const copy = chosen;

@onAbs
external int absoluteByConstant(int a);

@copy
external int absoluteByCopy(int a);

const three = ffi.Array<Uint8>(3);
const alsoThree = three;
const five = bool.fromEnvironment('no.such.name') ? three : ffi.Array<Uint8>(5);

final class Bytes extends Struct {
  @alsoThree
  external ffi.Array<Uint8> a;
  @five
  external ffi.Array<Uint8> b;
}

// The operators of a constant, over constants of the SDK too.
const Native<Int32 Function(Int32)>? noBinding = null;
const byNull = noBinding ?? Native<Int32 Function(Int32)>(symbol: 'tolower');
const Object anyBinding = Native<Int32 Function(Int32)>(symbol: 'tolower');
const byCast = anyBinding as Native<Int32 Function(Int32)>;
const byCondition = double.maxFinite > 0
    ? Native<Int32 Function(Int32)>(symbol: 'tolower')
    : Native<Int32 Function(Int32)>(symbol: 'abs');
const lower = Duration.hoursPerDay == 24 ? 'tolower' : 'abs';

@byNull
external int lowerByNull(int a);

@byCast
external int lowerByCast(int a);

@byCondition
external int lowerByCondition(int a);

@Native<Int32 Function(Int32)>(symbol: lower)
external int lowerByName(int a);

class Bindings {
  static const bind = Native<Int32 Function(Int32)>(symbol: 'abs');
  @bind
  external static int ofTheClass(int a);
  @Native<Int32 Function(Int32)>.new(symbol: 'abs')
  external static int byNew(int a);
}

// The variadic part of a signature.
@Native<
  Int32 Function(
    Pointer<Uint8>,
    ffi.Size,
    Pointer<Uint8>,
    VarArgs<(Int32, Double)>,
  )
>(symbol: 'snprintf')
external int format(
  Pointer<Uint8> to,
  int size,
  Pointer<Uint8> text,
  int a,
  double b,
);

@Native<
  Int32 Function(
    Pointer<Uint8>,
    ffi.Size,
    Pointer<Uint8>,
    VarArgs<(Int32, Double)>,
  )
>(symbol: '_snprintf')
external int formatOnWindows(
  Pointer<Uint8> to,
  int size,
  Pointer<Uint8> text,
  int a,
  double b,
);

@Native<Pointer<Uint8> Function(ffi.Size)>(symbol: 'malloc')
external Pointer<Uint8> allocate(int size);

// A static constant of an alias, an extension, an extension type, a mixin or an enum,
// and an alias without type arguments.
class Kinds {
  static const packed = Packed(1);
  static const four = ffi.Array<Uint8>(4);
  static const absolute = Native<Int32 Function(Int32)>(symbol: 'abs');
}

typedef AlsoKinds = Kinds;
typedef Vector<T extends NativeType> = ffi.Array<T>;

extension OnInt on int {
  static const absolute = Native<Int32 Function(Int32)>(symbol: 'abs');
}

extension type Named(int value) {
  static const absolute = Native<Int32 Function(Int32)>(symbol: 'abs');
}

mixin Mixed {
  static const absolute = Native<Int32 Function(Int32)>(symbol: 'abs');
}

enum Listed {
  one;

  static const absolute = Native<Int32 Function(Int32)>(symbol: 'abs');
}

// What is not an object of a class says nothing to `dart:ffi`.
const pair = (1, 2);
const function = identical;

@AlsoKinds.packed
@pair
@function
final class Tight extends Struct {
  @pair
  @Uint8()
  external int a;
  @Uint32()
  external int b;
  @AlsoKinds.four
  external ffi.Array<Uint8> c;
  @Vector(4)
  external ffi.Array<Uint8> d;
}

@AlsoKinds.absolute
external int byAlias(int a);
@OnInt.absolute
external int byExtension(int a);
@Named.absolute
external int byExtensionType(int a);
@Mixed.absolute
external int byMixin(int a);
@pair
@Listed.absolute
@function
external int byEnum(int a);

// The object that an extension type makes is the one that its constructor takes.
typedef Absolute = Native<Int32 Function(Int32)>;

extension type const Wrapped(Absolute native) {
  const Wrapped.first(Absolute one, Absolute other) : native = one;
}

extension type const Sized.of(ffi.Array<Uint8> size) {}

extension type const Close(Packed packed) {}

typedef AlsoWrapped = Wrapped;
const wrapped = Wrapped(Absolute(symbol: 'abs'));

@wrapped
external int byWrappedConstant(int a);
@Wrapped(Absolute(symbol: 'abs'))
external int byWrapped(int a);
@Wrapped.first(Absolute(symbol: 'abs'), Absolute(symbol: 'toupper'))
external int byFirst(int a);
@AlsoWrapped(Absolute(symbol: 'abs'))
external int byWrappedAlias(int a);

@Close(Packed(1))
final class Wrapping extends Struct {
  @Sized.of(ffi.Array<Uint8>(3))
  external ffi.Array<Uint8> a;
  @Uint32()
  external int b;
}

void attempt(String what, Object? Function() body) {
  try {
    print('$what ${body()}');
  } catch (error) {
    print('$what ${error.runtimeType}');
  }
}

void main() {
  print([sizeOf<Array>(), sizeOf<Size>(), sizeOf<Arrays>()]);
  print([sizeOf<Word>(), sizeOf<Half>(), sizeOf<Words>(), sizeOf<Bytes>()]);
  attempt('class', () {
    final r = divide(17, 5);
    return [r.width, r.height];
  });
  attempt('alias', () {
    final r = divideAgain(23, 7);
    return [r.width, r.height];
  });
  attempt('alias of the annotation', () => absoluteByAlias(-1));
  attempt('static', () => Names.ofClass(-2));
  attempt('name', () => absoluteByName(-3));
  attempt('pieces', () => absoluteByPieces(-4));
  attempt('constant', () => absoluteByConstant(-5));
  attempt('copy', () => absoluteByCopy(-6));
  attempt(
    'operators',
    () => [lowerByNull(65), lowerByCast(66), lowerByCondition(67), lowerByName(68)],
  );
  attempt('of the class', () => [Bindings.ofTheClass(-8), Bindings.byNew(-9)]);
  attempt('address', () {
    final p = Native.addressOf<NativeFunction<Int32 Function(Int32)>>(
      absoluteByCopy,
    );
    return p.asFunction<int Function(int)>()(-7);
  });
  attempt('variadic', () {
    final to = allocate(32);
    final text = allocate(32);
    final pattern = '%d;%.2f'.codeUnits;
    for (var i = 0; i < pattern.length; i++) {
      text[i] = pattern[i];
    }
    text[pattern.length] = 0;
    final size = Platform.isWindows
        ? formatOnWindows(to, 32, text, 12, 3.5)
        : format(to, 32, text, 12, 3.5);
    return [
      size,
      length(to),
      String.fromCharCodes([for (var i = 0; i < size; i++) to[i]]),
    ];
  });
  attempt('names', () {
    return [
      byAlias(-7),
      byExtension(-8),
      byExtensionType(-9),
      byMixin(-10),
      byEnum(-11),
      sizeOf<Tight>(),
    ];
  });
  attempt('extension types', () {
    return [
      byWrappedConstant(-12),
      byWrapped(-13),
      byFirst(-14),
      byWrappedAlias(-15),
      sizeOf<Wrapping>(),
    ];
  });
}
