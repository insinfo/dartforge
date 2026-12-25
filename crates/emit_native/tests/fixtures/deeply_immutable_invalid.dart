import 'dart:ffi';
import 'dart:typed_data';
import 'dart:isolate';
import 'dart:async';

const imm = pragma('vm:deeply-immutable');
const deep = 'vm:deeply-immutable';

@imm
class ViaConst {}

@pragma(deep)
class ViaName {}

@pragma('vm:deeply-' 'immutable')
class ViaConcat {}

@pragma('vm:deeply-immutable', true)
class WithOption {}

@pragma('vm:deeply-immutable')
base class Base1 {}

@pragma('vm:deeply-immutable')
interface class Iface1 {}

@pragma('vm:deeply-immutable')
abstract class Abstract1 {}

@pragma('vm:deeply-immutable')
abstract interface class AbsIface {}

@pragma('vm:deeply-immutable')
mixin class MixClass {}

@pragma('vm:deeply-immutable')
mixin M1 {}
@pragma('vm:deeply-immutable')
base mixin M2 {}

@pragma('vm:deeply-immutable')
enum E1 { a, b }

@pragma('vm:deeply-immutable')
extension type X1(int i) {}

@pragma('vm:deeply-immutable')
sealed class Sealed1 {}

class NotMarkedSub extends Sealed1 {}

class NotMarkedImpl implements Sealed1 {}

final class NotMarkedImpl2 implements Sealed1, Final1 {}

@pragma('vm:deeply-immutable')
final class Final1 {}

class Plain {}

@pragma('vm:deeply-immutable')
final class SubOfPlain extends Plain {}

@pragma('vm:deeply-immutable')
final class ImplOfPlain implements Plain {}

mixin PlainMixin {}
mixin PlainMixinF {
  final int z = 1;
}
mixin PlainMixinV {
  int zz = 1;
}

@pragma('vm:deeply-immutable')
final class WithPlain with PlainMixin {}

@pragma('vm:deeply-immutable')
final class WithPlainF with PlainMixinF {}

@pragma('vm:deeply-immutable')
final class WithPlainV with PlainMixinV {}

final class WithM1 with M1 {}

@pragma('vm:deeply-immutable')
final class WithM1b with M1 {}

@pragma('vm:deeply-immutable')
final class App = Object with PlainMixin;
final class App2 = Object with M1;

@pragma('vm:deeply-immutable')
final class Fields<T, U extends int, V extends String?> {
  final Object o = 1;
  final Object? oq = 1;
  final dynamic d = 1;
  final num n = 1;
  final int i = 1;
  final int? iq = 1;
  final double dd = 1;
  final bool b = true;
  final String s = '';
  final Null nn = null;
  final T? t = null;
  final U? u = null;
  final V? v = null;
  final List<int> l = [];
  final (int, int) r = (1, 1);
  final void Function()? f = null;
  final FutureOr<int> fo = 1;
  final E1 e = E1.a;
  final E2 e2 = E2.a;
  final X1 x1 = X1(1);
  final Symbol sy = #a;
  final Type ty = int;
  final Never? nv = null;
  final Pointer<Void>? p = null;
  final SendPort? sp = null;
  final Capability? c = null;
  final RegExp? re = null;
  final BigInt? bi = null;
  final DateTime? dt = null;
  final Float32x4? f4 = null;
  final Int32x4? i4 = null;
  final Float64x2? f2 = null;
  final ByteData? bd = null;
  final Function? fn = null;
  final StackTrace? st = null;
  final TransferableTypedData? tt = null;
  int a = 1;
  var g = 1;
  late int h;
  late final int j;
  late final int k = 1;
  final Plain? pl = null;
  Plain? pl2;
  static int sa = 1;
  static late int sb;
  final m = 1;
  final q = [1];
  int w = 1, y = 2;
  external int ex;
  external final List<int> ex2;
}

enum E2 { a }

@pragma('vm:deeply-immutable')
final class Cyc {
  final Cyc? c = null;
}

@imm
final class BA {}

@imm
sealed class BS {}

@imm
sealed class BS2 {}

mixin BP {}
mixin BQ {}
@imm
mixin BM {}
@imm
mixin BN {}

class BC1 extends BS with BM {}

class BC2 with BP, BM, BN {}

class BC3 extends BS implements BS2 {}

class BC4 extends BS with BP implements BS2, BS {}

@imm
final class BC5 extends BS with BM {}

@imm
final class BC6 extends BS with BP, BQ implements BS2 {}

enum BE with BM { a }

enum BE3 implements BS { a }

@imm
final class BG<T, U extends T, V extends int, W extends V> {
  final T a;
  final V b;
  final W c;
  final W? d;
  final List<V> e;
  BG(this.a, this.b, this.c, this.d, this.e);
}

typedef BI = int;
typedef BFF = void Function();

@imm
final class BH {
  final BI a = 1;
  final BFF b = main2;
  final Function c = main2;
  final (int,) d = (1,);
}

@imm
final class BK {
  final num? a = 1;
  final BA? b = null;
  final BS? c = null;
  final Never? n = null;
}

extension type const BX(int i) {}
extension type const BY(List<int> i) {}
extension type const BZ(BX i) implements BX {}

@imm
final class BL {
  final BX a = BX(1);
  final BY b = BY([]);
  final BZ c = BZ(BX(1));
}

mixin class MC {}

class BC7 = BS with BM;
class BC8 = Object with BM, BN;
@imm
final class BC9 = BS with BM;

@imm
final class BPriv {
  final int _a = 1;
  final _b = [1];
  int get g => 1;
  set g(int x) {}
  final List<int> Function() _f = () => [];
}

void main2() {}

@imm
sealed class CS {}

@imm
sealed class CS2 {}

class CP {}

class CP2 {}

mixin CY on CS {}
mixin CY2 on CS, CS2 {}
mixin CY3 on CP implements CS {}
@imm
mixin CZ on CP {}
@imm
mixin CZ2 on CP, CP2 {}
@imm
mixin CZ3 on CS {}
@imm
base mixin CZ4 on CS, CS2 {
  final List<int> l = [];
  int x = 1;
}
@imm
mixin CZ5 on CS implements CP {}
class CD = CS with CM;
class CD2 = CP with CM, CN;
class CD3 = CP with CP0, CM implements CS;
mixin CP0 {}
mixin CM {}
mixin CN {}
@imm
final class CD4 = CP with CP0;
@imm
final class CD5 = CS with CM, CN;
@imm
final class CD6 = Object with CM, CN;
@imm
class CD7 = CS with CM;

@imm
enum CEn {
  a(1);

  final List<int>? z = null;
  final int k;
  const CEn(this.k);
}

@imm
enum CEn2 with CM implements CS { a }

@imm
final class CT1 {
  late final List<int> l;
  late int a;
  static final x = <int>[];
}

@imm
abstract final class CT2 {
  abstract List<int> a;
  abstract final List<int> b;
  external List<int> c;
  external static List<int> d;
  int get e;
  covariant int f = 1;
  final int? z;
  CT2(this.z);
}

class CT3 {
  @imm
  final List<int> l = [];
  @imm
  void f() {}
}

@imm
void f() {}
@imm
int v = 1;
@imm
typedef CTd = int;

@imm
extension CEx on int {}

@pragma('vm:deeply-immutable ')
class CSp {}

@CPragma2('vm:deeply-immutable')
class CSp2 {}

class CPragma2 {
  final String name;
  const CPragma2(this.name);
}

@imm
@imm
final class CTwice {
  int a = 1;
}

// `Never?` is `Null` to the type system, but only `Null` is deeply immutable.
typedef NNever = Never?;
typedef NNever2 = Never;
typedef NOpt<T> = T?;
typedef NId<T> = T;
typedef NSecond<A, B> = NOpt<B>;
typedef NRaw<T extends Never?> = T;
typedef NNull = Null;
Never? nTopNever() => null;
Null nTopNull() => null;

@imm
final class NFields<T extends Never?, U extends T, V extends NOpt<Never>,
    W extends Null> {
  final Never? a = null;
  final NNever b = null;
  final NNever2? c = null;
  final NOpt<Never> d = null;
  final NOpt<Null> e = null;
  final NId<Never?> f = null;
  final NSecond<int, Never> g = null;
  final NSecond<Never, Null> h = null;
  final NNull i = null;
  final T? j = null;
  final U? k = null;
  final V? l = null;
  final W? m = null;
  final NRaw n = null;
  final o = null;
  final p = nTopNever();
  final q = nTopNull();
  final r = null as Never?;
  final s = null as Null;
  final NId<Null> t = null;
  final NOpt<int> u = null;
  final NId<T>? v = null;
}

abstract class NI {
  Never? get a;
  Null get b;
  Null get c;
  set d(Never? value);
  set e(Null value);
}

abstract class NJ<T> {
  T? get a;
  T get b;
}

abstract class NBelow<T> implements NJ<T> {}

typedef NAlias<T> = NBelow<T>;

@imm
final class NInherits implements NI {
  final a = null;
  final b = null;
  final Null c = null;
  late final d;
  late final e;
}

@imm
final class NInherits2 implements NI {
  final Null a = null;
  final Never? b = null;
  final c = null;
  late final Null d;
  late final Never? e;
}

@imm
final class NInherits3 implements NJ<Never> {
  final a = null;
  final Never b = throw 0;
}

@imm
final class NInherits4 implements NBelow<Never?> {
  final a = null;
  final b = null;
}

@imm
final class NInherits5 implements NAlias<Null> {
  final a = null;
  final b = null;
}

@imm
final class NInherits6<T extends Never?> implements NAlias<T> {
  final a = null;
  final T b = throw 0;
}

void main() {}
