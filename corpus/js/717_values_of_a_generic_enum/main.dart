// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// `E.values` of a generic enum is a `List` of the enum instantiated to bounds, inside the
// enum and outside it: the enum's own parameters mean nothing in a static member.
enum Unbounded<T> {
  x<int>(1),
  y<String>('s');

  const Unbounded(this.v);
  final T v;
  static const all = values;
}

enum Bounded<T extends num> {
  x<int>(1),
  y<double>(2.5);

  const Bounded(this.v);
  final T v;
  static final inferred = values;
  static List<Object> get mine => values;

  static void look() {
    var l = values;
    print(l.runtimeType);
    l = [Bounded.x];
    print(l.runtimeType);
    print([...values].runtimeType);
    print({for (final e in values) e.name: e.v.isNegative});
    print(values.map((e) => e.v + 1).toList());
  }

  List<Object> here() {
    var l = values;
    return [l.first.v, l.runtimeType, l == inferred];
  }
}

enum Dependent<T, U extends List<T>> {
  written<int, List<int>>(),
  raw;

  const Dependent();
  static final all = values;
}

enum OneOfTwo<K extends Comparable<Object>, V extends Map<K, V?>?> {
  a<String, Null>(),
  b<num, Null>();

  static Object get type {
    final l = values;
    return l.runtimeType;
  }
}

enum Raw<T extends num> { only }

enum Nullable<T extends Object?> { only }

T first<T>(List<T> l) {
  print(T);
  return l.first;
}

const unbounded = Unbounded.values, bounded = Bounded.values;
const pair = (Unbounded.values, list: [Bounded.values]);

void main() {
  print([unbounded.runtimeType, Unbounded.all.runtimeType]);
  print([bounded.runtimeType, Bounded.inferred.runtimeType]);
  print([Bounded.values.runtimeType, Bounded.mine.runtimeType]);
  print([pair.$1.runtimeType, pair.list.runtimeType]);
  print(identical(Bounded.values, bounded));
  Bounded.look();
  print(Bounded.x.here());
  print([
    bounded is List<Bounded<num>>,
    (bounded as Object) is List<Bounded<int>>,
    (unbounded as Object) is List<Unbounded<Object>>,
  ]);
  print([Dependent.values.runtimeType, Dependent.all.runtimeType]);
  print([Dependent.written.runtimeType, Dependent.raw.runtimeType]);
  print([OneOfTwo.values.runtimeType, OneOfTwo.type]);
  print([Raw.values.runtimeType, Raw.only.runtimeType]);
  print([Nullable.values.runtimeType, Nullable.only.runtimeType]);
  var l = Bounded.values;
  l = [Bounded.y];
  print([l, l.runtimeType]);
  print(first(Bounded.values).v);
  try {
    Bounded.values.add(Bounded.x);
  } catch (e) {
    print(e is UnsupportedError);
  }
}
