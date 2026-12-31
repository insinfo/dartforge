// `==` with null on either side: the answer is identity, and an `==` of the program is only called when both sides have a value.
var calls = 0;

class Loose {
  @override
  bool operator ==(Object other) {
    calls++;
    return true;
  }

  @override
  int get hashCode => 0;
}

class Strict {
  final int id;
  Strict(this.id);
  @override
  bool operator ==(Object other) => other is Strict && other.id == id;
  @override
  int get hashCode => id;
}

bool missing(Object? value) => value == null;
bool present(Object? value) => value != null;
bool reversed(Object? value) => null == value;
bool same(Object? a, Object? b) => a == b;
bool generic<T>(T a, T b) => a == b;
bool dynamicSame(dynamic a, dynamic b) => a == b;

int count(List<int>? buffer, {Object? marker}) {
  if (marker == null) return buffer?.length ?? -1;
  return marker == buffer ? 1 : 0;
}

Object? evaluated(String name, Object? value) {
  print('evaluates $name');
  return value;
}

void main() {
  final values = <Object?>[
    null,
    0,
    -1,
    1.5,
    0.0,
    double.nan,
    '',
    'a',
    true,
    false,
    Loose(),
    Strict(1),
    <int>[],
    const [],
    (1, 2)
  ];
  for (final v in values) {
    print(
        '${missing(v)} ${present(v)} ${reversed(v)} ${same(v, null)} ${same(null, v)} '
        '${generic<Object?>(v, null)} ${dynamicSame(null, v)} ${dynamicSame(v, null)}');
  }
  print('calls after null comparisons: $calls');
  for (final v in values) {
    print([for (final w in values) same(v, w) ? 1 : 0].join());
  }
  print('calls: $calls');
  print([
    count(null),
    count([1, 2]),
    count([1], marker: Strict(1)),
    count(null, marker: Loose())
  ]);
  print('calls: $calls');
  print(evaluated('left', null) == evaluated('right', Loose()));
  print(evaluated('left', Loose()) == evaluated('right', null));
  print(evaluated('left', Loose()) == evaluated('right', 3));
  print(evaluated('left', 3) != evaluated('right', Loose()));
  print('calls: $calls');
  final list = <Object?>[Strict(1), null, 2, null, 'x'];
  print([
    list.contains(null),
    list.indexOf(null),
    list.lastIndexOf(null),
    list.indexOf(2),
    list.indexOf('x'),
    list.indexOf(Strict(1))
  ]);
  int? small;
  double? real;
  print([small == null, real == null, small == 0, real == 0.0, small == real]);
  small = 0;
  real = -0.0;
  print([small == null, real == null, small == real, small == 0.0, real == 0]);
}
