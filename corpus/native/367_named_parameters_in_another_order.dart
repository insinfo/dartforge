// vm-wrong: the VM keeps the named parameters of a declared function in the order written, and its type is different from the same type written elsewhere
// Function types whose named parameters differ only in the order are the same type
// (specification, "Function Types"): equal, with one hash code.
void top({int? b, int? a}) {}
void sorted({int? a, int? b}) {}
void needs({required int b, int? a}) {}
typedef F = void Function({int? b, int? a});

class C<T> {
  void method({T? b, int? a}) {}
  static void of({int? b, int? a}) {}
}

Type typeOf<T>() => T;

void main() {
  void local({int? b, int? a}) {}
  final values = <Function>[top, sorted, local, C.of, ({int? b, int? a}) {}];
  for (final f in values.take(4)) {
    print('${f.runtimeType == F} ${f.runtimeType.hashCode == F.hashCode} ${f is F}');
  }
  print({F, for (final f in values.take(4)) f.runtimeType}.length);
  print(needs.runtimeType == F);
  print(typeOf<void Function({int? a, int? b})>() == F);
  print(top.runtimeType);
  print(C<int>().method.runtimeType == C<String>().method.runtimeType);
}
