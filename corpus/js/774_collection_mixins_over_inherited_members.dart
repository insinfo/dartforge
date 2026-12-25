// The mixins of `dart:collection` over members that a plain superclass or a plain
// mixin declares: getters, setters, operators, methods and a field, one or more
// levels up.
import 'dart:collection';

class Source {
  Iterator<int> get iterator => [7, 8].iterator;
}

class Items extends Source with IterableMixin<int> {}
class More extends Items {}

mixin First<T> {
  List<T> data = [];
  Iterator<T> get iterator => data.iterator;
}

class Layer<T> with First<T> {}
class Middle<T> extends Layer<T> {}
class Deep<T> extends Middle<T> with IterableMixin<T> {}

mixin Last {
  Iterator<int> get iterator => [9].iterator;
}

class Override extends Source with Last, IterableMixin<int> {}

class Storage<T> {
  final data = <T>[];
  int get length => data.length;
  set length(int n) => data.length = n;
  T operator [](int i) => data[i];
  void operator []=(int i, T x) => data[i] = x;
}

class Values<T> extends Storage<T> with ListMixin<T> {}

class Slots {
  int length = 2;
  final slots = [3, 4];
  int operator [](int i) => slots[i];
  void operator []=(int i, int x) => slots[i] = x;
}

class FixedSlots extends Slots with ListMixin<int> {}

abstract class Store<K, V> {
  final data = <K, V>{};
  Iterable<K> get keys => data.keys;
  V? operator [](Object? key) => data[key];
  void operator []=(K key, V value) => data[key] = value;
  V? remove(Object? key) => data.remove(key);
  void clear() => data.clear();
}

class Table<K, V> = Store<K, V> with MapMixin<K, V>;

class UniqueStorage<E> {
  final data = <E>{};
  bool add(E value) => data.add(value);
  bool contains(Object? value) => data.contains(value);
  E? lookup(Object? value) => data.lookup(value);
  bool remove(Object? value) => data.remove(value);
  Iterator<E> get iterator => data.iterator;
  Set<E> toSet() => data.toSet();
  int get length => data.length;
}

class Unique<E> extends UniqueStorage<E> with SetMixin<E> {}

void main() {
  Iterable<int> items = Items();
  print('iterator ${items.toList()}');
  Iterable<int> more = More();
  print('inherited ${more.toList()}');
  Iterable<String> deep = Deep<String>()..data.add('deep');
  print('deep ${deep.toList()}');
  Iterable<int> last = Override();
  print('last ${last.toList()}');
  List<int> list = Values<int>()..data.addAll([1, 2, 3]);
  list[0] = 5;
  list.length = 2;
  print('list ${list.length} ${list[1]} ${list.toList()}');
  List<int> slots = FixedSlots();
  slots.length = 1;
  print('field ${slots.length} ${slots.toList()}');
  Map<String, int> map = Table<String, int>();
  map['x'] = 1;
  map.addAll({'y': 2});
  print('map ${map.keys.toList()} ${map['x']} ${map.remove('y')}');
  final clear = map.clear;
  clear();
  print('clear ${map.length}');
  Set<int> set = Unique<int>();
  set.addAll([1, 2, 1]);
  print('set ${set.length} ${set.contains(1)} ${set.toList()}');
}
