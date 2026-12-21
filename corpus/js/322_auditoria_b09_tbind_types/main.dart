// Attacks: typed bind of tear-offs (dart.tbind, emit_js expr.rs +
// ctx.single_method_type): when every method of a name has the same closed
// type, the tear-off takes that type from the call site. Covers overrides in
// another library, a noSuchMethod implementation, a mixin, unrelated classes
// whose same-named methods differ only by `required` / optional / nullability
// / return type, a generic class whose method does not mention T, tear-off
// equality and the reified function types.
import 'b09_lib.dart';

abstract class Shape {
  int area(int scale);
}

class Square implements Shape {
  final int side;
  Square(this.side);
  @override
  int area(int scale) => side * side * scale;
}

class Gen<T> {
  int area(int scale) => -scale;
}

class ReqA {
  String run({required int a}) => 'A$a';
}

class OptB {
  String run({int a = 0}) => 'B$a';
}

class PosA {
  String go(int a, [int b = 2]) => 'P$a$b';
}

class PosB {
  String go(int a, int b) => 'Q$a$b';
}

class NulA {
  int? get2(int? x) => x;
  int ret(int x) => x;
}

class NulB {
  int get2(int x) => x;
  num ret(int x) => x + 0.5;
}

void main() {
  final shapes = <Shape>[Square(2), Big(), Ghost()];
  for (final s in shapes) {
    final f = s.area;
    print('${f(3)} ${f is int Function(int)} ${f is int Function(Object)}');
  }
  final mixed = Mixed().area;
  print('${mixed(2)} ${mixed is int Function(int)}');
  final g = Gen<String>().area;
  print('${g(4)} ${g is int Function(int)}');

  final r1 = ReqA().run;
  final r2 = OptB().run;
  print('${r1(a: 1)} ${r2()} ${r2(a: 3)}');
  print('${r1 is String Function()} ${r2 is String Function()}');
  print('${r1 is String Function({required int a})} ${r2 is String Function({int a})}');
  try {
    print((r1 as dynamic)());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
  print((r2 as dynamic)());

  final p1 = PosA().go;
  final p2 = PosB().go;
  print('${p1(1)} ${p2(1, 3)} ${p1 is String Function(int)} ${p2 is String Function(int)}');

  final n1 = NulA().get2;
  final n2 = NulB().get2;
  print('${n1(null)} ${n1 is int? Function(int?)} ${n2 is int? Function(int?)}');
  print('${n2 is int Function(int)} ${NulA().ret is num Function(int)} ${NulB().ret is int Function(int)}');

  final sq = Square(5);
  print(sq.area == sq.area);
  print(sq.area == Square(5).area);
  final Object o = sq.area;
  print(o is Function);
  print(o.runtimeType == sq.area.runtimeType);
  print(Function.apply(sq.area, [2]));
}
