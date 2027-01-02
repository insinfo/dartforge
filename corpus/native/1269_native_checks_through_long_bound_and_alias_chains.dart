// Native checks through long chains: a deeply immutable class whose field
// has a type parameter with 66 bounds, and a `@Native` signature behind ten
// typedefs (only compiled: the symbol is never looked up).
import 'dart:ffi';

@pragma('vm:deeply-immutable')
final class Box<T0 extends int, T1 extends T0, T2 extends T1, T3 extends T2, T4 extends T3, T5 extends T4, T6 extends T5, T7 extends T6, T8 extends T7, T9 extends T8, T10 extends T9, T11 extends T10, T12 extends T11, T13 extends T12, T14 extends T13, T15 extends T14, T16 extends T15, T17 extends T16, T18 extends T17, T19 extends T18, T20 extends T19, T21 extends T20, T22 extends T21, T23 extends T22, T24 extends T23, T25 extends T24, T26 extends T25, T27 extends T26, T28 extends T27, T29 extends T28, T30 extends T29, T31 extends T30, T32 extends T31, T33 extends T32, T34 extends T33, T35 extends T34, T36 extends T35, T37 extends T36, T38 extends T37, T39 extends T38, T40 extends T39, T41 extends T40, T42 extends T41, T43 extends T42, T44 extends T43, T45 extends T44, T46 extends T45, T47 extends T46, T48 extends T47, T49 extends T48, T50 extends T49, T51 extends T50, T52 extends T51, T53 extends T52, T54 extends T53, T55 extends T54, T56 extends T55, T57 extends T56, T58 extends T57, T59 extends T58, T60 extends T59, T61 extends T60, T62 extends T61, T63 extends T62, T64 extends T63, T65 extends T64> {
  final T65 x;
  Box(this.x);
}

typedef F0 = Void Function();
typedef F1 = F0;
typedef F2 = F1;
typedef F3 = F2;
typedef F4 = F3;
typedef F5 = F4;
typedef F6 = F5;
typedef F7 = F6;
typedef F8 = F7;
typedef F9 = F8;

@Native<F9>(symbol: 'dartforge_corpus_never_called')
external void never();

void main() {
  print(Box<int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int>(3).x);
  if (DateTime.now().year < 0) never();
  print('ok');
}
