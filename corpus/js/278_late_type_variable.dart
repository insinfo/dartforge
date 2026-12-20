// A `late` variable whose type is a type variable: the variable may be bound
// to a nullable type, so `null` is a value of it and does not mean "not
// assigned" (the CFE's `isPotentiallyNullable`). Instance fields with and
// without an initializer, `late final`, a subclass that fixes the argument,
// `FutureOr<T>`, a non-nullable bound, locals and static reads through a
// generic function.
import 'dart:async';

class Node<S, D> {
  late S source;
  late D value;
  late final D once;
  late D computed = make();
  late FutureOr<D> later;
  final D Function() make;
  Node(this.make);
}

class Bounded<T extends Object> {
  late T value;
}

class NullableBound<T extends num?> {
  late T value;
}

class Fixed extends Node<int?, String?> {
  Fixed() : super(() => null);
}

D read<S, D>(Node<S, D> node) => node.value;

D local<D>(D v, bool assign) {
  late D x;
  if (assign) x = v;
  return x;
}

void attempt(String label, Object? Function() f) {
  try {
    print('$label: ${f()}');
  } catch (e) {
    print('$label: ${e.runtimeType}');
  }
}

void main() {
  var calls = 0;
  final n = Node<int?, String?>(() {
    calls++;
    return null;
  });
  attempt('unset value', () => n.value);
  attempt('unset source', () => n.source);
  n.value = null;
  n.source = null;
  attempt('null value', () => n.value);
  attempt('null source', () => n.source);
  attempt('through a function', () => read(n));
  attempt('computed', () => n.computed);
  attempt('computed again', () => n.computed);
  print('calls: $calls');
  n.once = null;
  attempt('once', () => n.once);
  attempt('once again', () => n.once = 'b');
  attempt('unset later', () => n.later as Object?);
  n.later = null;
  attempt('later', () => n.later as Object?);

  final f = Fixed()..value = null;
  attempt('fixed', () => f.value);
  f.value = 'x';
  attempt('fixed set', () => f.value);

  final b = Bounded<String>();
  attempt('bounded unset', () => b.value);
  b.value = 'b';
  attempt('bounded', () => b.value);

  final nb = NullableBound<int?>()..value = null;
  attempt('nullable bound', () => nb.value);

  attempt('local', () => local<int?>(null, true));
  attempt('local unset', () => local<int?>(null, false));
}
