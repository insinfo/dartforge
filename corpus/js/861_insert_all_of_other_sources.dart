// `insertAll` of a growable list from sources of every kind: a JavaScript
// array in production (growable, fixed, constant, unmodifiable), a typed list,
// lazy and reversed iterables, a cast and a source whose elements are of the
// wrong type through a covariant view. Each result is the list's contents.
import 'dart:typed_data';

String kind(Object e) => e is RangeError
    ? 'RangeError'
    : e is UnsupportedError
        ? 'UnsupportedError'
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
  for (var i = 0; i <= 3; i++) {
    final l = [1, 2, 3];
    show('growable at $i', l, () => l.insertAll(i, [7, 8]));
  }
  final a = [1, 2];
  show('fixed', a, () => a.insertAll(1, List<int>.filled(2, 4)));
  final b = [1, 2];
  show('constant', b, () => b.insertAll(1, const [5, 6, 7]));
  final c = [1, 2];
  show('unmodifiable', c, () => c.insertAll(2, List<int>.unmodifiable([8, 9])));
  final d = [1, 2];
  show('typed', d, () => d.insertAll(1, Int32List.fromList([3, 4])));
  final e = [1, 2];
  show('range of another list', e, () => e.insertAll(1, [5, 6, 7, 8].getRange(1, 3)));
  final f = [1, 2];
  show('reversed', f, () => f.insertAll(0, [5, 6, 7].reversed));
  final g = <int>[1];
  show('cast', g, () => g.insertAll(1, <dynamic>[2, 3].cast<int>()));
  final h = <int>[1, 2];
  show('empty', h, () => h.insertAll(1, <int>[]));
  final k = <int>[];
  show('into empty', k, () => k.insertAll(0, [5, 6]));
  final m = <int?>[1, null];
  show('nullable', m, () => m.insertAll(1, [null, 2]));
  final n = <num>[1.5];
  show('ints into nums', n, () => n.insertAll(0, <int>[1, 2]));
  final o = [1, 2, 3];
  show('index past the end', o, () => o.insertAll(4, [9]));
  show('negative index', o, () => o.insertAll(-1, [9]));
  final p = List<int>.generate(20, (i) => i);
  show('long', p, () => p.insertAll(5, List<int>.generate(30, (i) => 100 + i)));
  final q = <int>[1, 2];
  final List<Object> view = q;
  show('elements of the wrong type', q, () => view.insertAll(1, <Object>[3, 'x']));
}
