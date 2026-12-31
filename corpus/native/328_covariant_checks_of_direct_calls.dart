// A parameter whose type depends on the type arguments of the receiver is
// checked on every call, also of a generic method and of an SDK class that a
// single implementation serves.
import 'dart:collection';

class Box<T> {
  void put<U>(T value, U tag) => print('$value $tag');
  void puts<U>(Map<T, U> m) => print(m);
  void each<U extends Object>(List<U> xs, void Function(T, U) f) => print(xs);
  void named<U>({T? a, U? b}) => print('$a $b');
}

class Sub extends Box<int> {
  @override
  void put<U>(int value, U tag) => print('sub ${value + 1} $tag');
}

void t(String what, void Function() f) {
  try {
    f();
    print('$what accepted');
  } on TypeError {
    print('$what TypeError');
  }
}

void main() {
  for (final Box<Object> b in [Box<int>(), Sub()]) {
    t('put', () => b.put<String>('no', 'tag'));
    t('put ok', () => b.put(1, 'tag'));
    t('puts', () => b.puts<String>(<Object, String>{1: 'a'}));
    t('puts ok', () => b.puts<Object>(<int, String>{1: 'a'}));
    t('each', () => b.each<int>([1], (Object a, int c) {}));
    t('named', () => b.named<int>(a: 'x'));
    t('named ok', () => b.named(b: 'x'));
  }
  ListQueue<Object> q = ListQueue<int>();
  t('ListQueue.addAll', () => q.addAll(<Object>[]));
  t('ListQueue.add', () => q.add('x'));
  t('ListQueue.addFirst', () => q.addFirst('x'));
  t('ListQueue.add ok', () => q.add(1));
  t('ListQueue.remove', () => q.remove('x'));
  DoubleLinkedQueue<Object> dq = DoubleLinkedQueue<int>();
  t('DoubleLinkedQueue.add', () => dq.add('x'));
  SplayTreeSet<Object> st = SplayTreeSet<int>();
  t('SplayTreeSet.add', () => st.add('x'));
  SplayTreeMap<Object, Object> sm = SplayTreeMap<int, String>();
  t('SplayTreeMap[]=', () => sm[1] = 2);
  t('SplayTreeMap[]= key', () => sm['a'] = 'b');
  t('SplayTreeMap[]= ok', () => sm[1] = 'b');
  List<Object> l = <int>[1, 2];
  t('List.add', () => l.add('x'));
  t('List.[]=', () => l[0] = 'x');
  t('List.insert', () => l.insert(0, 'x'));
  t('List.addAll', () => l.addAll(['x']));
  t('List.fillRange', () => l.fillRange(0, 1, 'x'));
  t('List.setAll', () => l.setAll(0, ['x']));
  Set<Object> s = <int>{1};
  t('Set.add', () => s.add('x'));
  Map<Object, Object> m = <int, int>{1: 1};
  t('Map.putIfAbsent', () => m.putIfAbsent('x', () => 2));
  t('Map.update', () => m.update(1, (Object v) => v));
  t('Map.addAll', () => m.addAll(<Object, Object>{}));
  UnmodifiableListView<Object> u = UnmodifiableListView<int>([1]);
  t('UnmodifiableListView +', () => print(u + ['x']));
  print('$q $dq $st $sm $l $s $m');
}
