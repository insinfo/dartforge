// `insertAll` whose source is the list itself, at the start, in the middle
// and at the end, plus JavaScript array sources whose reified type is not a
// subtype of the parameter's. Compared with dart2js at the same level.
String kind(Object e) => e is RangeError
    ? 'RangeError'
    : e is TypeError
        ? 'TypeError'
        : 'other';

void show(String what, List<Object?> list, void Function() change) {
  try {
    change();
    print('$what: $list');
  } catch (e) {
    print('$what: ${kind(e)}, still $list');
  }
}

void main() {
  for (final at in [0, 1, 2, 3]) {
    final l = [1, 2, 3];
    show('itself at $at', l, () => l.insertAll(at, l));
  }
  final m = [1, 2, 3, 4, 5];
  show('itself in the middle', m, () => m.insertAll(2, m));
  final e = <int>[];
  show('empty itself', e, () => e.insertAll(0, e));
  final t = [1, 2];
  show('itself twice', t, () {
    t.insertAll(1, t);
    t.insertAll(0, t);
  });
  final g = List<int>.generate(10, (i) => i);
  show('long itself', g, () => g.insertAll(4, g));
  final o = [1, 2, 3];
  show('itself past the end', o, () => o.insertAll(4, o));
  show('itself at a negative index', o, () => o.insertAll(-1, o));
  final b = <int>[1, 2];
  final List<Object> view = b;
  show('strings', b, () => view.insertAll(1, <String>['x', 'y']));
  show('objects', b, () => view.insertAll(0, <Object>[3, 4]));
  final List<num> n = <int>[1];
  show('nums', n, () => n.insertAll(1, <num>[2, 3]));
}
