// `op=`, `++` and `--` call the operator that an extension type declares, with the
// type arguments of what was read from the target.

extension type Bag<T>(List<T> v) {
  Bag<T> operator +(Object? o) {
    print('+ $T $o');
    return Bag([...v]);
  }
  Bag<T> operator -(num o) {
    print('- $T $o');
    return this;
  }
}
extension type Own<T>(List<T> v) implements List<T> {
  Own<T> operator +(Object? o) {
    print('+ $T $o');
    return Own([...v]);
  }
}
extension type Sub(Bag<String> v) implements Bag<String> {
  Sub operator -(num o) => this;
}
class Box<T> {
  Box(this.bag);
  Bag<T> bag;
  static Bag<bool> shared = Bag([true]);
}
Bag<num> top = Bag([1]);
/// The operators give another type, which only the setter takes.
extension type Count(int v) {
  String operator +(int o) => 'plus ${v + o}';
  dynamic operator -(int o) => v - o;
}

class Pair<T> {
  final log = <Object?>[];
  List<T> items;
  Pair(this.items);
  Bag<T> get bag => Bag(items);
  set bag(Bag<T> b) => items = [...b.v, ...b.v];
  Count get count => Count(5);
  set count(Object? o) => log.add(o);
  Count operator [](int i) => Count(i);
  void operator []=(int i, Object? o) => log.add('$i: $o');
}

T param<T extends Bag<int>>(T t) {
  Bag<int> b = t;
  b += 1;
  return t;
}
void generic<X>(Bag<X> b) {
  b += 'g';
  b--;
  b++;
}
void main() {
  var b = Bag<int>([1]);
  b += 2;
  b++;
  --b;
  top += 1;
  top++;
  Box.shared += 1;
  final box = Box<double>(Bag([1.5]));
  box.bag += 1;
  box.bag--;
  var o = Own<String>(['a']);
  o += 1;
  o++;
  final l = [Bag<int>([1])];
  l[0] += 1;
  l[0]++;
  generic<Symbol>(Bag([#a]));
  param(Bag([1]));
  Bag<int>? n = b;
  n += 3;
  n++;
  Bag<String> s = Sub(Bag(['x']));
  s += 1;
  s--;
  print(o.length);

  final pair = Pair<num>([1])
    ..bag += 1
    ..count += 2
    ..count -= 2
    ..[3] += 4;
  print(pair.items);
  String text = ++pair.count;
  print((++pair.count).length);
  print([text, (pair.count++).v, (++pair[6]).length, (pair[7]++).v]);
  pair.count--;
  print(pair.log);
}
