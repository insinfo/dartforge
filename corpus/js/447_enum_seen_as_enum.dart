// An enum is an `Enum` for what production proves about a receiver: an
// extension's `length` and `[]=` on an `Enum` are not those of an array (JS39).
extension En on Enum {
  int get length => 7;
  bool get isEmpty => true;
  String operator [](int i) => 'En[$i]';
  void operator []=(int i, int v) => print('En[$i] = $v');
}

extension Ob on Object {
  int get size => 8;
  int get length => 12;
  String operator [](int i) => 'Ob[$i]';
  void operator []=(int i, int v) => print('Ob[$i] = $v');
}

mixin Named {
  String get shown => 'named';
}

enum E { a, b }

enum F with Named implements Comparable<F> {
  x(1),
  y(2);

  const F(this.weight);
  final int weight;

  @override
  int compareTo(F other) => weight - other.weight;
  @override
  String toString() => 'F($weight)';
}

extension Rec on Record {
  int get length => 9;
  String operator [](int i) => 'Rec[$i]';
}

extension Fun on Function {
  int get length => 10;
  String operator [](int i) => 'Fun[$i]';
}

/// What a value is, asked through the static type `Enum`, `Object` or `dynamic`.
String viaEnum(Enum v) {
  final Object same = v;
  final shape = switch (v) {
    List<Object?> _ => 'list',
    Iterable<Object?> _ => 'iterable',
    Named(:final shown) => 'named $shown',
    _ => 'other',
  };
  return '${v is List} ${v is Iterable} ${v is String} ${v is Comparable} '
      '${identical(same, v)} $shape';
}

String viaObject(Object v) {
  final shape = switch (v) {
    [] => 'empty',
    [final a] => 'one $a',
    [final a, ...final rest] => 'many $a $rest',
    Iterable<Object?>(:final length) => 'iterable $length',
    Enum(:final index) => 'enum $index',
    {'k': final k} => 'map $k',
    _ => 'other',
  };
  return '${v is List} ${v is Iterable} ${v is Enum} ${v is E} $shape';
}

String viaDynamic(dynamic v) {
  final shape = switch (v) {
    [_, _] => 'two',
    List<Object?>(:final length) => 'list $length',
    Enum(:final name) => 'enum $name',
    _ => 'other',
  };
  return '${v is List} ${v is Iterable} ${v is Enum} ${v is F} $shape';
}

/// `for`-`in` and spread over a value whose type only the run knows.
String walk(dynamic v) {
  final out = <Object?>[];
  try {
    for (final x in v) {
      out.add(x);
    }
    out.addAll([...v, 'end']);
  } catch (e) {
    out.add(e is Error ? 'error' : 'exception');
  }
  return '$out';
}

String walkObject(Object v) {
  final out = <Object?>[];
  if (v is Iterable<Object?>) {
    for (final x in v) {
      out.add(x);
    }
    out.addAll([...v]);
  } else {
    out.add('no');
  }
  if (v case [final a, ...]) out.add('first $a');
  return '$out';
}

T same<T extends Enum>(T v) => v;

String read(Enum e) => '${e.name} ${e.index} ${e.length} ${e.isEmpty} ${e[1]}';

int compare(Comparable<F> a, F b) => a.compareTo(b);

void main() {
  Enum e = E.a;
  e[0] = 1;
  e[1] = '!'.length;
  print(read(e));
  print(read(F.y));
  print(e.size);
  for (final Enum x in [...E.values, ...F.values]) {
    print(
        '$x ${x is E} ${x is Named} ${x is Comparable} ${x.hashCode == x.hashCode}');
  }
  print(compare(F.x, F.y));
  Named n = F.x;
  print(n.shown);
  Object o = E.b;
  print(o is Enum ? o.length : 'none');
  print(<Enum>{E.a, F.x, E.a}.length);
  final values = <Object>[
    E.b,
    F.y,
    <int>[],
    <Object>[E.a],
    <int>[1, 2, 3],
    <F>{F.x, F.y},
    'text',
    <String, Enum>{'k': E.b},
    (1, 2),
    main,
  ];
  for (final v in values) {
    print(viaObject(v));
    print(viaDynamic(v));
    print(walkObject(v));
    if (v is! String && v is! Function && v is! Record && v is! Map)
      print(walk(v));
    if (v is Enum) print(viaEnum(v));
  }
  final Object any = values.first;
  any[5] = 6;
  print('${any.length} ${any[4]}');
  print(same(E.a).length);
  print(same(F.x)[2]);
  Record r = (1, 2);
  print('${r.length} ${r[0]}');
  Function f = read;
  print('${f.length} ${f[0]}');
}
