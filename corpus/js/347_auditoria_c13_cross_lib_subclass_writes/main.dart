// field_writes, regression coverage: a field of another library written
// from a subclass (`super.x =`, implicit `this`, cascades, compound `+=`,
// `??=` with a typed literal), from top-level code, through an initializer
// list with a non-literal, with `<int>[]` into `List<num>`, const,
// unmodifiable, `growable: false` and `List.empty()`.

import 'c13_lib.dart';

class Sub extends Data {
  Sub() : super();
  Sub.ctor(List<int> v) : super.withCtor(v);

  void viaSuper() => super.items = const [1];
  void viaImplicit() => items = List.unmodifiable([2]);
  void viaCascade(List<int> v) => this..items = v;
  void viaCompound() => items += [3];
  void viaIfNullTyped() => maybe ??= <int>[];
  void viaNums() => nums = <int>[];
}

void main() {
  final s = Sub();
  print(['start', s.addItem(1), s.itemCount]);
  s.viaSuper();
  print(['super', s.addItem(1), s.itemCount]);
  s.viaImplicit();
  print(['implicit', s.addItem(1), s.itemCount]);
  s.viaCascade(List<int>.filled(2, 0, growable: false));
  print(['cascade', s.addItem(1), s.itemCount]);
  s.viaCompound();
  print(['compound', s.addItem(1), s.itemCount]);
  s.items = List.empty();
  print(['empty', s.addItem(1), s.itemCount]);
  s.viaNums();
  print(['nums', s.addNum(1.5), s.addNum(2)]);
  s.viaIfNullTyped();
  print(['maybe', s.addMaybe(1)]);
  final c = Sub.ctor(const [5]);
  print(['ctor', c.addCtor(1)]);
  final d = Data()..nums = <int>[];
  print(['cascadeTop', d.addNum(0.5)]);
  d.maybe = const [];
  print(['maybeConst', d.addMaybe(1)]);
}
