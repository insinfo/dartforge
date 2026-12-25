// A constant expression names the local constants of its own place: a constant of
// an inner block ends with the block, a variable hides the constant of its name,
// and the initializer of a constant keeps the meaning of the names in it.
const g = 'top';

class K {
  final Object v;
  const K(this.v);
}

void main() {
  const a = 1;
  const outer = [a];
  {
    const a = 2;
    print(const [a]);
    print([outer, const [outer]]);
    print(identical(const K(a), const K(2)));
  }
  print(const [a]);
  print([identical(const K(a), const K(1)), identical(const [a], outer)]);
  {
    const g = 'inner';
    print([g, const [g], '<$g>']);
  }
  print([g, const [g], '<$g>']);

  const s = 'constant';
  print('$s');
  {
    var s = 'variable';
    s += '!';
    print(['$s', '<$s>']);
  }
  for (final s in ['x', 'y']) print(['$s', '<$s>']);
  void f(String s) => print(['$s', '<$s>']);
  f('argument');
  final h = (String s) => ['$s', '<$s>'];
  print(h('argument'));
  switch ('subject') {
    case final s:
      print(['$s', '<$s>']);
  }
  try {
    throw 'thrown';
  } catch (s) {
    print(['$s', '<$s>']);
  }
  {
    String s() => 'called';
    print([s(), '$s' == 'constant']);
  }
  print(['$s', '<$s>']);

  const base = [a, 'b'];
  for (var i = 0; i < 2; i++) {
    const a = 10, b = [a, ...base];
    print([b, const {a: base}, const [...base]]);
  }
  void inner() {
    const a = 3;
    const k = K([a, base]);
    print((k.v as List).map((x) => '$x').toList());
    print(identical(k, const K([3, [1, 'b']])));
  }

  inner();
}
