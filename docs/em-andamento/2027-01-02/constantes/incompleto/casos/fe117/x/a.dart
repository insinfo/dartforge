import 'dart:io' as io;
import 'dart:core' as core;
import 'dart:core';
const Object? a1 = true ? null : (io.stdout);
const Object? a2 = true ? null : (io.Platform.isMacOS);
const Object? a3 = true ? null : (core.identical(1, 2));
const Object? a4 = true ? null : (io.exitCode);
const Object? a5 = true ? null : (io.exitCode == 1);
class S {
  static int sv = 1; static final sf = 1; static int get sg => 1; static int sm() => 1; static const sc = 1; int iv = 1; int im() => 1;
  static const Object? b1 = true ? null : sv;
  static const Object? b2 = true ? null : sf;
  static const Object? b3 = true ? null : sg;
  static const Object? b4 = true ? null : sm;
  static const Object? b5 = true ? null : sc;
  static const Object? b6 = true ? null : S.sv;
  static const Object? b7 = true ? null : iv;
  static const Object? b8 = true ? null : im;
}
extension X on int {
  static int sv = 1; static int sm() => 1; static const sc = 1;
  static const Object? c1 = true ? null : sv;
  static const Object? c2 = true ? null : sm;
  static const Object? c3 = true ? null : sc;
  static const Object? c4 = true ? null : X.sv;
}
enum E { a, b;
  static const Object? d1 = true ? null : values;
  static const Object? d2 = true ? null : a;
  static const Object? d3 = true ? null : E.values;
  static const Object? d4 = true ? null : a.index;
}
extension type T(int i) { static int sv = 1;
  static const Object? e1 = true ? null : sv;
  static const Object? e2 = true ? null : T.sv;
}
typedef TS = S;
const Object? f1 = true ? null : TS.sv;
const Object? f2 = true ? null : TS.new;
const Object? f3 = true ? null : S.new.hashCode;
const Object? f4 = true ? null : 'a'..length.isEven;
const Object? f5 = true ? null : ('a'..length).isEven;
const Object? f6 = true ? null : 'a'?..isEmpty;
const Object? f7 = true ? null : 'a'.codeUnits[0];
const Object? f8 = true ? null : 'a'.codeUnits[0].isEven;
const Object? f9 = true ? null : 'a'.length..isEven;
Future<void> g(Future<int> w) async {
  int z = 0;
  const Object? g1 = true ? null : await 1;
  const Object? g2 = true ? null : ((z,) = (1,));
  const Object? g3 = true ? null : z;
  const Object? g4 = true ? null : await w;
  const Object? g5 = true ? null : 'a'.codeUnits.length;
  const Object? g6 = true ? null : 'a'.length.length;
}
class P<T> {
  const P();
  static const Object? h1 = true ? null : identical;
  Object? m<U>() => const [true ? null : (1 is U)];
  Object? n() => const [true ? null : (1 is T)];
  Object? o() => const [true ? null : U2<T>];
  Object? q() => const [true ? null : T];
  Object? r<U>() => const [true ? null : U];
}
class U2<T> {}
void main() {}
