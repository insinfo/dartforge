// The type of a pattern may be named `_`: a name after it makes it a type, not the wildcard.
typedef _ = int;

class A {
  const A(this.a);
  final Object a;
}

bool yes(Object? _) => true;
String all(Object? o) {
  switch (o) {
    case _ z when z > 8:
      return 'guard $z';
    case _ z:
      return 'typed $z';
    case [_ y, _ _]:
      return 'list $y';
    case [_ y, ...]:
      return 'rest $y';
    case (_ a, final _ b):
      return 'record $a $b';
    case (name: _ a):
      return 'named $a';
    case A(a: _ c):
      return 'object $c';
    case {'k': _? d}:
      return 'map $d';
    case _() || (_, _, _):
      return 'or';
    case A(a: _ as String):
      return 'cast';
    case A(a: _?):
      return 'check';
    case A(a: _):
      return 'wildcard';
    case _? when yes(o):
      return 'rest';
    case _:
      return 'null';
  }
}

void main() {
  for (final o in [
    9,
    1,
    [2, 3],
    [4, 5, 6],
    (7, 8),
    (name: 9),
    const A(10),
    {'k': null},
    (1, 2, 3),
    const A('s'),
    'text',
    null
  ]) {
    try {
      print(all(o));
    } on TypeError {
      print('refused');
    }
  }
  final (_ a, _ b) = (1, 2);
  final [_ c, _ _] = [3, 4];
  print([a, b, c]);
  for (final (_ i, _) in [(1, 'a')]) {
    print(i);
  }
  print(switch (5 as Object) {
    _ n when n > 5 => 'big',
    _ n => 'small $n',
    _ => 'other'
  });
  if ((6 as Object) case _ n && > 5) print(n);
  if ((6 as Object) case _ n || [_ n]) print(n);
  if (<Object>[1] case [_ n!]) print(n);
}
