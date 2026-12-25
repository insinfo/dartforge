// The superclass has the member and does not implement the interface of the
// SDK; the mixin of the application brings the interface.
import 'dart:collection';

class Numbers {
  Iterator<int> get iterator => [7, 8].iterator;
  int get length => 2;
}

class A extends Numbers with IterableMixin<int> {}

class B = Numbers with IterableMixin<int>;

class Deeper extends A {}

abstract class Store<K, V> {
  final store = <K, V>{};
  Iterable<K> get keys => store.keys;
  V? operator [](Object? k) => store[k];
  void operator []=(K k, V v) => store[k] = v;
  V? remove(Object? k) => store.remove(k);
  void clear() => store.clear();
}

class M<K, V> = Store<K, V> with MapMixin<K, V>;

class Cells {
  final cells = <int>[1, 2, 9];
  int get length => cells.length;
  set length(int n) => cells.length = n;
  int operator [](int i) => cells[i];
  void operator []=(int i, int v) => cells[i] = v;
}

class L extends Cells with ListMixin<int> {}

class Text {
  final parts = <String>[];
  void write(Object? o) => parts.add('$o');
  int compareTo(Text other) => parts.length - other.parts.length;
}

mixin Sink implements StringSink, Comparable<Text> {}

abstract class TextSink extends Text with Sink {}

class T extends TextSink {
  @override
  void writeAll(Iterable<dynamic> objects, [String separator = '']) => objects.forEach(write);
  @override
  void writeCharCode(int charCode) => write(String.fromCharCode(charCode));
  @override
  void writeln([Object? o = '']) => write('$o;');
}

void fill(StringSink sink) {
  sink.write(1);
  sink.writeAll([2, 3]);
  sink.writeCharCode(65);
  sink.writeln();
}

int order(Comparable<Text> a, Text b) => a.compareTo(b);

void main() {
  for (final Iterable<int> i in [A(), B(), Deeper()]) {
    print([i.toList(), i.length, i.first, i.map((e) => e + 1).toList()]);
    print([for (final e in i) e]);
  }
  final Map<String, int> m = M<String, int>();
  m['a'] = 1;
  m.addAll({'b': 2});
  m.update('a', (v) => v + 10);
  print([m, m.keys.length, m.remove('b'), m.containsKey('b')]);
  dynamic d = m;
  d['c'] = 3;
  print(d['c']);
  m.clear();
  print([m, m.isEmpty]);
  final List<int> l = L();
  l[0] = 5;
  l.sort((a, b) => b - a);
  l.length = 1;
  print([l, l.length, l.reversed.toList()]);
  final t = T();
  fill(t);
  print([t.parts, order(t, T())]);
}
