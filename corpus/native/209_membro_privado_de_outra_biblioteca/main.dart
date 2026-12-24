// Uma classe que implementa a interface de outra biblioteca não pode ter os
// membros privados dela: a VM confere os argumentos e lança NoSuchMethodError
// sem chamar `noSuchMethod`; o nome de um setter de campo é `value`.
import 'base.dart';

class WithNoSuchMethod<T> implements A<T> {
  @override
  dynamic noSuchMethod(Invocation i) => 7;
}

class Plain<T> implements A<T> {}

class C<T> {
  T? f;
  set s(T v) {}
}

void main() {
  typed(WithNoSuchMethod<int>());
  print('--');
  typed(Plain<int>());
  print('--');
  dynamically(WithNoSuchMethod<int>());
  print('--');
  dynamically(Plain<int>());
  final C<Object> c = C<int>();
  print(attempt(() => c.f = 's'));
  print(attempt(() => c.s = 's'));
}
