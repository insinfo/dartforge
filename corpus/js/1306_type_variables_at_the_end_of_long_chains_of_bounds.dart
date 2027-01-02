// A type variable at the end of a chain of 130 bounds is used as what the
// last bound is: members of String, int and List, a call of a function value
// and an `await`. The type arguments are inferred from the constructor.

import 'dart:async';

class S<
    X0 extends X1, X1 extends X2, X2 extends X3, X3 extends X4, X4 extends
    X5, X5 extends X6, X6 extends X7, X7 extends X8, X8 extends X9, X9
    extends X10, X10 extends X11, X11 extends X12, X12 extends X13, X13
    extends X14, X14 extends X15, X15 extends X16, X16 extends X17, X17
    extends X18, X18 extends X19, X19 extends X20, X20 extends X21, X21
    extends X22, X22 extends X23, X23 extends X24, X24 extends X25, X25
    extends X26, X26 extends X27, X27 extends X28, X28 extends X29, X29
    extends X30, X30 extends X31, X31 extends X32, X32 extends X33, X33
    extends X34, X34 extends X35, X35 extends X36, X36 extends X37, X37
    extends X38, X38 extends X39, X39 extends X40, X40 extends X41, X41
    extends X42, X42 extends X43, X43 extends X44, X44 extends X45, X45
    extends X46, X46 extends X47, X47 extends X48, X48 extends X49, X49
    extends X50, X50 extends X51, X51 extends X52, X52 extends X53, X53
    extends X54, X54 extends X55, X55 extends X56, X56 extends X57, X57
    extends X58, X58 extends X59, X59 extends X60, X60 extends X61, X61
    extends X62, X62 extends X63, X63 extends X64, X64 extends X65, X65
    extends X66, X66 extends X67, X67 extends X68, X68 extends X69, X69
    extends X70, X70 extends X71, X71 extends X72, X72 extends X73, X73
    extends X74, X74 extends X75, X75 extends X76, X76 extends X77, X77
    extends X78, X78 extends X79, X79 extends X80, X80 extends X81, X81
    extends X82, X82 extends X83, X83 extends X84, X84 extends X85, X85
    extends X86, X86 extends X87, X87 extends X88, X88 extends X89, X89
    extends X90, X90 extends X91, X91 extends X92, X92 extends X93, X93
    extends X94, X94 extends X95, X95 extends X96, X96 extends X97, X97
    extends X98, X98 extends X99, X99 extends X100, X100 extends X101, X101
    extends X102, X102 extends X103, X103 extends X104, X104 extends X105,
    X105 extends X106, X106 extends X107, X107 extends X108, X108 extends
    X109, X109 extends X110, X110 extends X111, X111 extends X112, X112
    extends X113, X113 extends X114, X114 extends X115, X115 extends X116,
    X116 extends X117, X117 extends X118, X118 extends X119, X119 extends
    X120, X120 extends X121, X121 extends X122, X122 extends X123, X123
    extends X124, X124 extends X125, X125 extends X126, X126 extends X127,
    X127 extends X128, X128 extends X129, X129 extends String> {
  final X0 x;
  S(this.x);
  String go() =>
      '${x.isEmpty} ${x.length} ${x.toUpperCase()} ${x.codeUnitAt(0)}';
}

class I<
    X0 extends X1, X1 extends X2, X2 extends X3, X3 extends X4, X4 extends
    X5, X5 extends X6, X6 extends X7, X7 extends X8, X8 extends X9, X9
    extends X10, X10 extends X11, X11 extends X12, X12 extends X13, X13
    extends X14, X14 extends X15, X15 extends X16, X16 extends X17, X17
    extends X18, X18 extends X19, X19 extends X20, X20 extends X21, X21
    extends X22, X22 extends X23, X23 extends X24, X24 extends X25, X25
    extends X26, X26 extends X27, X27 extends X28, X28 extends X29, X29
    extends X30, X30 extends X31, X31 extends X32, X32 extends X33, X33
    extends X34, X34 extends X35, X35 extends X36, X36 extends X37, X37
    extends X38, X38 extends X39, X39 extends X40, X40 extends X41, X41
    extends X42, X42 extends X43, X43 extends X44, X44 extends X45, X45
    extends X46, X46 extends X47, X47 extends X48, X48 extends X49, X49
    extends X50, X50 extends X51, X51 extends X52, X52 extends X53, X53
    extends X54, X54 extends X55, X55 extends X56, X56 extends X57, X57
    extends X58, X58 extends X59, X59 extends X60, X60 extends X61, X61
    extends X62, X62 extends X63, X63 extends X64, X64 extends X65, X65
    extends X66, X66 extends X67, X67 extends X68, X68 extends X69, X69
    extends X70, X70 extends X71, X71 extends X72, X72 extends X73, X73
    extends X74, X74 extends X75, X75 extends X76, X76 extends X77, X77
    extends X78, X78 extends X79, X79 extends X80, X80 extends X81, X81
    extends X82, X82 extends X83, X83 extends X84, X84 extends X85, X85
    extends X86, X86 extends X87, X87 extends X88, X88 extends X89, X89
    extends X90, X90 extends X91, X91 extends X92, X92 extends X93, X93
    extends X94, X94 extends X95, X95 extends X96, X96 extends X97, X97
    extends X98, X98 extends X99, X99 extends X100, X100 extends X101, X101
    extends X102, X102 extends X103, X103 extends X104, X104 extends X105,
    X105 extends X106, X106 extends X107, X107 extends X108, X108 extends
    X109, X109 extends X110, X110 extends X111, X111 extends X112, X112
    extends X113, X113 extends X114, X114 extends X115, X115 extends X116,
    X116 extends X117, X117 extends X118, X118 extends X119, X119 extends
    X120, X120 extends X121, X121 extends X122, X122 extends X123, X123
    extends X124, X124 extends X125, X125 extends X126, X126 extends X127,
    X127 extends X128, X128 extends X129, X129 extends int> {
  final X0 x;
  I(this.x);
  String go() => '${x.isEven} ${x + 1} ${x.toRadixString(2)} ${x.compareTo(3)}';
}

class L<
    X0 extends X1, X1 extends X2, X2 extends X3, X3 extends X4, X4 extends
    X5, X5 extends X6, X6 extends X7, X7 extends X8, X8 extends X9, X9
    extends X10, X10 extends X11, X11 extends X12, X12 extends X13, X13
    extends X14, X14 extends X15, X15 extends X16, X16 extends X17, X17
    extends X18, X18 extends X19, X19 extends X20, X20 extends X21, X21
    extends X22, X22 extends X23, X23 extends X24, X24 extends X25, X25
    extends X26, X26 extends X27, X27 extends X28, X28 extends X29, X29
    extends X30, X30 extends X31, X31 extends X32, X32 extends X33, X33
    extends X34, X34 extends X35, X35 extends X36, X36 extends X37, X37
    extends X38, X38 extends X39, X39 extends X40, X40 extends X41, X41
    extends X42, X42 extends X43, X43 extends X44, X44 extends X45, X45
    extends X46, X46 extends X47, X47 extends X48, X48 extends X49, X49
    extends X50, X50 extends X51, X51 extends X52, X52 extends X53, X53
    extends X54, X54 extends X55, X55 extends X56, X56 extends X57, X57
    extends X58, X58 extends X59, X59 extends X60, X60 extends X61, X61
    extends X62, X62 extends X63, X63 extends X64, X64 extends X65, X65
    extends X66, X66 extends X67, X67 extends X68, X68 extends X69, X69
    extends X70, X70 extends X71, X71 extends X72, X72 extends X73, X73
    extends X74, X74 extends X75, X75 extends X76, X76 extends X77, X77
    extends X78, X78 extends X79, X79 extends X80, X80 extends X81, X81
    extends X82, X82 extends X83, X83 extends X84, X84 extends X85, X85
    extends X86, X86 extends X87, X87 extends X88, X88 extends X89, X89
    extends X90, X90 extends X91, X91 extends X92, X92 extends X93, X93
    extends X94, X94 extends X95, X95 extends X96, X96 extends X97, X97
    extends X98, X98 extends X99, X99 extends X100, X100 extends X101, X101
    extends X102, X102 extends X103, X103 extends X104, X104 extends X105,
    X105 extends X106, X106 extends X107, X107 extends X108, X108 extends
    X109, X109 extends X110, X110 extends X111, X111 extends X112, X112
    extends X113, X113 extends X114, X114 extends X115, X115 extends X116,
    X116 extends X117, X117 extends X118, X118 extends X119, X119 extends
    X120, X120 extends X121, X121 extends X122, X122 extends X123, X123
    extends X124, X124 extends X125, X125 extends X126, X126 extends X127,
    X127 extends X128, X128 extends X129, X129 extends List<int>> {
  final X0 x;
  L(this.x);
  String go() =>
      '${x.isEmpty} ${x.length} ${x.first} ${x.map((e) => e + 1).toList()}';
}

class F<
    X0 extends X1, X1 extends X2, X2 extends X3, X3 extends X4, X4 extends
    X5, X5 extends X6, X6 extends X7, X7 extends X8, X8 extends X9, X9
    extends X10, X10 extends X11, X11 extends X12, X12 extends X13, X13
    extends X14, X14 extends X15, X15 extends X16, X16 extends X17, X17
    extends X18, X18 extends X19, X19 extends X20, X20 extends X21, X21
    extends X22, X22 extends X23, X23 extends X24, X24 extends X25, X25
    extends X26, X26 extends X27, X27 extends X28, X28 extends X29, X29
    extends X30, X30 extends X31, X31 extends X32, X32 extends X33, X33
    extends X34, X34 extends X35, X35 extends X36, X36 extends X37, X37
    extends X38, X38 extends X39, X39 extends X40, X40 extends X41, X41
    extends X42, X42 extends X43, X43 extends X44, X44 extends X45, X45
    extends X46, X46 extends X47, X47 extends X48, X48 extends X49, X49
    extends X50, X50 extends X51, X51 extends X52, X52 extends X53, X53
    extends X54, X54 extends X55, X55 extends X56, X56 extends X57, X57
    extends X58, X58 extends X59, X59 extends X60, X60 extends X61, X61
    extends X62, X62 extends X63, X63 extends X64, X64 extends X65, X65
    extends X66, X66 extends X67, X67 extends X68, X68 extends X69, X69
    extends X70, X70 extends X71, X71 extends X72, X72 extends X73, X73
    extends X74, X74 extends X75, X75 extends X76, X76 extends X77, X77
    extends X78, X78 extends X79, X79 extends X80, X80 extends X81, X81
    extends X82, X82 extends X83, X83 extends X84, X84 extends X85, X85
    extends X86, X86 extends X87, X87 extends X88, X88 extends X89, X89
    extends X90, X90 extends X91, X91 extends X92, X92 extends X93, X93
    extends X94, X94 extends X95, X95 extends X96, X96 extends X97, X97
    extends X98, X98 extends X99, X99 extends X100, X100 extends X101, X101
    extends X102, X102 extends X103, X103 extends X104, X104 extends X105,
    X105 extends X106, X106 extends X107, X107 extends X108, X108 extends
    X109, X109 extends X110, X110 extends X111, X111 extends X112, X112
    extends X113, X113 extends X114, X114 extends X115, X115 extends X116,
    X116 extends X117, X117 extends X118, X118 extends X119, X119 extends
    X120, X120 extends X121, X121 extends X122, X122 extends X123, X123
    extends X124, X124 extends X125, X125 extends X126, X126 extends X127,
    X127 extends X128, X128 extends X129, X129 extends int Function(int)> {
  final X0 x;
  F(this.x);
  int go() => x(20) + 1;
}

class A<
    X0 extends X1, X1 extends X2, X2 extends X3, X3 extends X4, X4 extends
    X5, X5 extends X6, X6 extends X7, X7 extends X8, X8 extends X9, X9
    extends X10, X10 extends X11, X11 extends X12, X12 extends X13, X13
    extends X14, X14 extends X15, X15 extends X16, X16 extends X17, X17
    extends X18, X18 extends X19, X19 extends X20, X20 extends X21, X21
    extends X22, X22 extends X23, X23 extends X24, X24 extends X25, X25
    extends X26, X26 extends X27, X27 extends X28, X28 extends X29, X29
    extends X30, X30 extends X31, X31 extends X32, X32 extends X33, X33
    extends X34, X34 extends X35, X35 extends X36, X36 extends X37, X37
    extends X38, X38 extends X39, X39 extends X40, X40 extends X41, X41
    extends X42, X42 extends X43, X43 extends X44, X44 extends X45, X45
    extends X46, X46 extends X47, X47 extends X48, X48 extends X49, X49
    extends X50, X50 extends X51, X51 extends X52, X52 extends X53, X53
    extends X54, X54 extends X55, X55 extends X56, X56 extends X57, X57
    extends X58, X58 extends X59, X59 extends X60, X60 extends X61, X61
    extends X62, X62 extends X63, X63 extends X64, X64 extends X65, X65
    extends X66, X66 extends X67, X67 extends X68, X68 extends X69, X69
    extends X70, X70 extends X71, X71 extends X72, X72 extends X73, X73
    extends X74, X74 extends X75, X75 extends X76, X76 extends X77, X77
    extends X78, X78 extends X79, X79 extends X80, X80 extends X81, X81
    extends X82, X82 extends X83, X83 extends X84, X84 extends X85, X85
    extends X86, X86 extends X87, X87 extends X88, X88 extends X89, X89
    extends X90, X90 extends X91, X91 extends X92, X92 extends X93, X93
    extends X94, X94 extends X95, X95 extends X96, X96 extends X97, X97
    extends X98, X98 extends X99, X99 extends X100, X100 extends X101, X101
    extends X102, X102 extends X103, X103 extends X104, X104 extends X105,
    X105 extends X106, X106 extends X107, X107 extends X108, X108 extends
    X109, X109 extends X110, X110 extends X111, X111 extends X112, X112
    extends X113, X113 extends X114, X114 extends X115, X115 extends X116,
    X116 extends X117, X117 extends X118, X118 extends X119, X119 extends
    X120, X120 extends X121, X121 extends X122, X122 extends X123, X123
    extends X124, X124 extends X125, X125 extends X126, X126 extends X127,
    X127 extends X128, X128 extends X129, X129 extends Future<int>> {
  final X0 x;
  A(this.x);
  Future<String> go() async {
    final v = await x;
    return '${v.isEven} ${v + 1}';
  }
}

void main() async {
  print(S('ab').go());
  print(I(5).go());
  print(L([1, 2]).go());
  print(F((int v) => v * 2).go());
  print(await A(Future.value(41)).go());
}
