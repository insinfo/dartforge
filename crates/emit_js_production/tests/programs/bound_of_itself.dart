// JS353: a type parameter whose bound has it inside a record. What the conversion to
// it needs is found once, also in a chain of bounds that each name the one before twice.
import 'dart:js_interop';

@JS('other')
external JSAny? other(String source);

@pragma('dart2js:never-inline')
T? read<T extends (T?, int)>(dynamic value) {
  final T? result = value;
  return result;
}

@pragma('dart2js:never-inline')
T? both<T extends (T?, List<Object?>)>(dynamic value) {
  final T? result = value;
  return result;
}

@pragma('dart2js:never-inline')
T? chain<A extends (int, int), B extends (A, A), C extends (B, B), D extends (C, C), E extends (D, D), F extends (E, E),
    G extends (F, F), H extends (G, G), I extends (H, H), J extends (I, I), K extends (J, J), L extends (K, K),
    M extends (L, L), N extends (M, M), O extends (N, N), P extends (O, O), Q extends (P, P), R extends (Q, Q),
    S extends (R, R), T extends (S, S)>(dynamic value) {
  final T? result = value;
  return result;
}

void main() {
  print(read<Never>(other('null')));
  final Object? array = other('[1, 2]');
  print(both<(Null, List<Object?>)>((null, array))!.$2.last);
  print(chain<Never, Never, Never, Never, Never, Never, Never, Never, Never, Never, Never, Never, Never, Never, Never,
      Never, Never, Never, Never, Never>(other('null')));
}
