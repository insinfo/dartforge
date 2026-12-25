// Check all three core list layouts, growable, const and deleted map/set entries,
// collection wrappers, identity and hash containers, and error messages.
// User classes with SDK spellings or interfaces must never invoke getters or methods.
import 'dart:collection';

class MyList extends ListBase<int> {
  int get length => throw 'read length';
  set length(int value) => throw 'write length';
  int operator [](int index) => throw 'read item';
  void operator []=(int index, int value) => throw 'write item';
}

class _Map implements Map<int, int> {
  dynamic noSuchMethod(Invocation invocation) => throw 'called map';
}

class _Set implements Set<int> {
  dynamic noSuchMethod(Invocation invocation) => throw 'called set';
}

class _UserTag {}
class _WeakReference<T> {}
class Pointer {}

void main() {
  final map = {1: 2, 3: 4, 5: 6}..remove(3);
  final set = {1, 2, 3}..remove(1);
  for (final x in <Object>[
    <int>[], [1], List.filled(2, 0), const [1], List.unmodifiable([1, 2]),
    <int, int>{}, {1: 2}, map, const {1: 2}, const <int, int>{},
    <int>{}, {1}, set, const {1}, const <int>{},
    Map<int, int>.identity(), Set<int>.identity(), HashMap<int, int>(),
    HashSet<int>(), UnmodifiableListView<int>([1]), Map<int, int>.unmodifiable(map),
    Set<int>.unmodifiable(set), MyList(), _Map(), _Set(), _UserTag(),
    _WeakReference<int>(), Pointer(),
  ]) {
    print(Error.safeToString(x));
  }
  print(map);
  print(set);
  print(ArgumentError.value(map, 'data'));
  print(ConcurrentModificationError(set));
  print(ConcurrentModificationError(List.filled(2, 0)));
}
