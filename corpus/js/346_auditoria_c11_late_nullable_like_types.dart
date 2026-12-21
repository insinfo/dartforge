// late_field_read: `(store ?? getter)` is used for a `late` field whose type
// is not potentially nullable. Types whose nullability is easy to get wrong:
// an extension type over a nullable representation, a typedef of a nullable
// type, FutureOr<int?>, a type parameter bounded by `Object?` (instantiated
// with a nullable type), `dynamic`, `Object?`. Stored `null` must read back
// as `null`, and an initializer must run once.

import 'dart:async';

extension type Id(int? v) {}
extension type Wrap<T>(T v) {}

typedef MaybeInt = int?;

int runs = 0;

Id makeId() {
  runs++;
  return Id(null);
}

class L<T extends Object?> {
  late Id id;
  late Id idInit = makeId();
  late Wrap<int?> wrap;
  late MaybeInt alias;
  late FutureOr<int?> fut;
  late T t;
  late T tInit = maker();
  late dynamic dyn;
  late Object? obj;
  late final Id idFinal = makeId();
  T Function() maker;
  L(this.maker);
}

void main() {
  final l = L<int?>(() {
    runs += 10;
    return null;
  });
  l.id = Id(null);
  print(['id', l.id.v, l.id.v]);
  print(['idInit', l.idInit.v, l.idInit.v, runs]);
  print(['idFinal', l.idFinal.v, l.idFinal.v, runs]);
  l.wrap = Wrap<int?>(null);
  print(['wrap', l.wrap.v]);
  l.alias = null;
  print(['alias', l.alias]);
  l.fut = null;
  print(['fut', l.fut]);
  l.t = null;
  print(['t', l.t]);
  print(['tInit', l.tInit, l.tInit, runs]);
  l.dyn = null;
  print(['dyn', l.dyn]);
  l.obj = null;
  print(['obj', l.obj]);

  final fresh = L<String>(() => 's');
  try {
    print(fresh.id);
  } on Error {
    print('id unset');
  }
  try {
    print(fresh.t);
  } on Error {
    print('t unset');
  }
  print(['tInitString', fresh.tInit]);
}
