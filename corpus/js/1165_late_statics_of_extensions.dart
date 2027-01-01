// JS302. A `late` static field without an initializer, of an extension and of an
// extension type: reading it before the first write throws, and so does writing a
// final one twice. The unnamed extension has a member with the name of a field of `E`.
extension E on int {
  static late int number;
  static late final int once;
  static late int? nullable;
  static late final String? onceNullable;
  static late int initialized = 4;
  int get sum => this + number + (nullable ?? 0);
}

extension type T(int value) {
  static late int number;
  static late final int once;
  static late int? nullable;
  static late final String? onceNullable;
  static late int initialized = 5;
}

extension on String {
  static late String last;
  String remember() => last = this;
  String get recalled => last;
  int get number => 100 + length;
}

class C {
  static late final int once;
}

void attempt(String what, Object? Function() action) {
  try {
    print('$what: ${action()}');
  } on Error catch (e) {
    print('$what: ${'$e'.split(':').first}');
  }
}

void main() {
  attempt('E.number', () => E.number);
  attempt('E.once', () => E.once);
  attempt('E.nullable', () => E.nullable);
  attempt('E.onceNullable', () => E.onceNullable);
  attempt('sum', () => 1.sum);
  attempt('T.number', () => T.number);
  attempt('T.once', () => T.once);
  attempt('T.nullable', () => T.nullable);
  attempt('T.onceNullable', () => T.onceNullable);
  attempt('recalled', () => ''.recalled);

  E.number = 1;
  E.nullable = null;
  T.number = 2;
  T.nullable = null;
  attempt('E.once =', () => E.once = 10);
  attempt('E.once = again', () => E.once = 11);
  attempt('E.onceNullable =', () => E.onceNullable = null);
  attempt('E.onceNullable = again', () => E.onceNullable = 'x');
  attempt('T.once =', () => T.once = 20);
  attempt('T.once = again', () => T.once = 21);
  attempt('T.onceNullable =', () => T.onceNullable = null);
  attempt('T.onceNullable = again', () => T.onceNullable = 'x');
  attempt('C.once =', () => C.once = 30);
  attempt('C.once = again', () => C.once = 31);
  E.number += 5;
  T.number++;
  E.initialized++;
  T.initialized--;
  print([E.number, E.once, E.nullable, E.onceNullable, E.initialized, 1.sum]);
  print([T.number, T.once, T.nullable, T.onceNullable, T.initialized, C.once]);
  'text'.remember();
  print([''.recalled, ''.number]);
}
