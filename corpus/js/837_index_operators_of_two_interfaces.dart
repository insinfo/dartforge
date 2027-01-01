// `x[i] += v` when `[]` and `[]=` come from different interfaces of the class of `x`.
abstract interface class Readable<T> {
  T operator [](int i);
}

abstract interface class Writable<T> {
  void operator []=(int i, T v);
}

abstract interface class ReadWrite implements Readable<int>, Writable<int> {}

abstract interface class WriteAndRead implements Readable<int> {
  void operator []=(int i, int v);
}

abstract interface class ReadAndWrite implements Writable<int> {
  int operator [](int i);
}

abstract interface class Texts implements Readable<String?>, Writable<String?> {}

class Store implements ReadWrite, WriteAndRead, ReadAndWrite {
  final List<int> data;
  final List<String> ops = [];
  Store(this.data);
  @override
  int operator [](int i) {
    ops.add('get $i');
    return data[i];
  }

  @override
  void operator []=(int i, int v) {
    ops.add('set $i $v');
    data[i] = v;
  }
}

class Names implements Texts {
  final Map<int, String?> names = {};
  @override
  String? operator [](int i) => names[i];
  @override
  void operator []=(int i, String? v) => names[i] = v;
}

T step<T>(List<String> ops, String tag, T v) {
  ops.add(tag);
  return v;
}

int add<T extends ReadWrite>(T x) => x[0] += 7;

void main() {
  final s = Store([10, 20, 30]);
  final ReadWrite a = s;
  final WriteAndRead b = s;
  final ReadAndWrite c = s;
  print(step(s.ops, 'a', a)[step(s.ops, 'i', 0)] += step(s.ops, 'v', 5));
  print('${a[1]++} ${++a[2]} ${a[0]--}');
  print(step(s.ops, 'b', b)[step(s.ops, 'i', 1)] *= 2);
  print(step(s.ops, 'c', c)[step(s.ops, 'i', 2)] ~/= 3);
  print(add(s));
  b[0] <<= 1;
  print('${s.data} ${s.ops}');
  final Texts t = Names();
  print(t[0] ??= 'first');
  print(t[0] ??= step(s.ops, 'never', 'second'));
  t[0] = '${t[0]}!';
  final Texts? none = null;
  print('${none?[0] ??= 'x'} ${t[0]} ${s.ops.last}');
}
