// Attacks the read of late fields (`late_field_read`, `(recv[store] ?? getter)`)
// and the `dart.lateFields` getter (`v !== void 0 || s in this`): late
// fields not set, set, set to null (nullable and generic-nullable), late
// final assigned twice, initializers that throw once, implementations of the
// class through `implements` in another library (no storage), and generic
// late fields instantiated with nullable types.

import 'a09_lib.dart';

class Impl implements L {
  @override
  int noInit = -1;
  @override
  int get finalNoInit => -2;
  @override
  int get withInit => -3;
  @override
  String? nullable = 'impl';
  @override
  int get reentrant => -4;
  @override
  int get throwsOnce => -5;
  @override
  int get privInit => -6;
  @override
  set privInit(int v) {}
  @override
  int get privNoInit => -7;
  @override
  set privNoInit(int v) {}
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

void main() {
  final l = L();
  print(readAll(l));
  l.noInit = 1;
  l.finalNoInit = 2;
  l.nullable = null;
  l.privNoInit = 3;
  print(readAll(l));
  print(guard('finalTwice', () => l.finalNoInit = 5));
  print(guard('privInit', () => l.privInit));
  l.privInit = 9;
  print(guard('privInit', () => l.privInit));
  print(guard('privNoInit', () => l.privNoInit));
  print('inits=$inits');

  print(readAll(Impl()));

  final g = Gen<int?>();
  print(readGen(g));
  g.value = null;
  print(readGen(g));
  print(readGenFin(g));
  g.fin = null;
  print(readGenFin(g));
  print(guard('finTwice', () => g.fin = 3));
  final g2 = Gen<String>();
  print(readGen(g2));
  g2.value = 'x';
  print(readGen(g2));
  final g3 = GenNN<int>();
  print(readGenNN(g3));
  g3.value = 0;
  print(readGenNN(g3));
}
