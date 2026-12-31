// Tear-offs through the extension symbol of members that a mixin brings
// without implementing the native interface: `Pair` itself must give them the
// symbols of `Iterable`, with their signatures. Nothing tears off `first`.
import 'dart:collection';

mixin Ends<E> {
  Iterator<E> get iterator;
  E get first => (iterator..moveNext()).current;
  E elementAt(int i) {
    final it = iterator;
    for (var k = 0; k <= i; k++) {
      it.moveNext();
    }
    return it.current;
  }
}

class Pair<E> extends IterableBase<E> with Ends<E> {
  final List<E> _items;
  Pair(E a, E b) : _items = [a, b];
  @override
  Iterator<E> get iterator => _items.iterator;
}

void main() {
  final Iterable<int> pair = Pair<int>(7, 8);
  print(pair.first);
  final at = pair.elementAt;
  print(at.runtimeType);
  print(Function.apply(at, [1]));
  try {
    Function.apply(at, ['x']);
  } on TypeError {
    print('elementAt: TypeError');
  }
}
