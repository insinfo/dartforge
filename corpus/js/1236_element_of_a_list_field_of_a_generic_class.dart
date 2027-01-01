// An element of a list that a generic class keeps in a field, read from outside:
// its type has the type arguments of the receiver, not the parameters of the class.
class Item {
  final int score;
  Item(this.score);
  int twice() => score * 2;
  @override
  String toString() => 'item $score';
}

class Bag<T extends Object> {
  final List<T> _items = [];
  List<T> get items => _items;
  T first() => _items[0];
}

class Loose<T> {
  final _all = <T>[];
}

// The list changes, and every value of it is a new one.
class Changing<T extends Object> {
  List<T> _now = [];
  List<T>? _maybe;
  void renew() {
    _now = [];
    _maybe = [];
  }
}

class Pairs<K, V extends Comparable<V>> {
  final List<Map<K, V>> _maps = [];
  final List<V> _values = [];
}

class Sub extends Bag<Item> {
  int sum() => _items[0].score + this._items[0].twice();
}

@pragma('dart2js:never-inline')
int read(Bag<Item> b, int i) => b._items[i].score;

@pragma('dart2js:never-inline')
int readAll(Bag<Item> b) {
  var s = 0;
  for (final x in b._items) {
    s += x.score;
  }
  for (var i = 0; i < b._items.length; i++) {
    s += b._items[i].twice();
  }
  return s;
}

@pragma('dart2js:never-inline')
int local(Bag<Item> b) {
  final xs = b._items;
  final ys = xs;
  return xs[0].score + ys[0].twice();
}

@pragma('dart2js:never-inline')
int loose(Loose<Item> b) => b._all[0].score + b._all[0].twice();

@pragma('dart2js:never-inline')
String texts(Pairs<String, String> p) =>
    '${p._maps[0]['a']!.length} ${p._values[0].length} ${p._values[0].compareTo('b')} ${p._values[0][0]}';

@pragma('dart2js:never-inline')
int numbers(Pairs<String, num> p) => (p._values[0] + 1).toInt();

@pragma('dart2js:never-inline')
void write(Bag<Item> b) {
  b._items[0] = Item(b._items[0].score + 1);
}

@pragma('dart2js:never-inline')
int changing(Changing<Item> c, Changing<Item>? n) =>
    c._now[0].score + c._maybe![0].twice() + (n?._now[0].score ?? 0);

void main() {
  final b = Bag<Item>();
  b._items.add(Item(42));
  void t(String n, Object? Function() f) {
    try {
      print('$n ${f()}');
    } catch (e) {
      print('$n error');
    }
  }

  t('read', () => read(b, 0));
  t('all', () => readAll(b));
  t('local', () => local(b));
  t('getter', () => b.items[0].score);
  t('first', () => b.first().score);
  t('call', () => b._items[0].twice());
  t('text', () => '${b._items[0]}');
  t('sub', () => (Sub().._items.add(Item(3))).sum());
  t('loose', () => loose(Loose<Item>().._all.add(Item(5))));
  t(
      'texts',
      () => texts(Pairs<String, String>()
        .._maps.add({'a': 'xyz'})
        .._values.add('abcd')));
  t('numbers', () => numbers(Pairs<String, num>().._values.add(2)));
  final c = Changing<Item>()..renew();
  c._now.add(Item(7));
  c._maybe!.add(Item(8));
  t('changing', () => changing(c, c));
  t('changing null', () => changing(c, null));
  write(b);
  t('written', () => read(b, 0));
}
