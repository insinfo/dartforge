// The receiver of `x[i] op= v` is evaluated before `i`, also when `i` has another
// compound write that does not run, or that runs in a function.
class Box {
  List<int> cells = [10, 20, 30];
  int count = 0;
  int operator [](int i) => cells[i];
  void operator []=(int i, int v) => cells[i] = v;
  List<int> named(String name) {
    print(name);
    return cells;
  }
}

extension type View(List<int> own) {
  int operator [](int i) => own[i] * 2;
  void operator []=(int i, int v) => own[i] = v;
}

final box = Box();
int reads = 0;
Box receiver() {
  reads++;
  return box;
}

List<int> list = [1, 2, 3];
List<int> cells() {
  reads++;
  return list;
}

Map<String, int> map = {'a': 1, 'b': 2};
Map<String, int> names() {
  reads++;
  return map;
}

void round(bool flag, int? maybe) {
  var i = 0;
  cells()[flag ? i++ : 0] += 1;
  receiver()[flag ? ++i : 0] += 1;
  print('$i $list ${box.cells} $reads');
  print(cells()[flag ? cells()[0]++ % 3 : 1]++);
  print(++receiver()[flag ? (receiver()[0] += 1) % 3 : 1]);
  print('$list ${box.cells} $reads');
  names()[flag && i++ > 0 ? 'a' : 'b'] = 5;
  names().update(flag || (i += 2) > 0 ? 'a' : 'b', (v) => v + 1);
  receiver().cells[maybe ?? (i -= 1)] *= 2;
  print('$i $map ${box.cells} $reads');
  // In a function: the write belongs to it.
  final later = <int Function()>[];
  int keep(int Function() f) {
    later.add(f);
    return 0;
  }

  cells()[keep(() => i++)] += 1;
  receiver()[keep(() => i += 10)]--;
  print('$i ${later[0]()} ${later[1]()} $i $list ${box.cells} $reads');
  // Both sides, and two levels.
  cells()[flag ? cells()[flag ? i++ % 3 : 0]++ % 3 : 2] += flag ? i++ : 7;
  Box? none = flag ? box : null;
  none?[flag ? none.count++ % 3 : 0] += 1;
  none?.cells[flag ? none.count++ % 3 : 0] += 1;
  // A receiver that is there, with and without the inner write.
  final Box? some = flag && maybe == null ? null : box;
  some?[flag ? some.count++ % 3 : 0] += 1;
  some?.cells[flag ? some.count++ % 3 : 0] += 1;
  some?.named('guarded')[flag ? some.count++ % 3 : 0] += 1;
  print('$i $list ${box.cells} ${box.count} $reads');
  cells()[flag && cells()[0]++ > 0 ? 1 : 0]++;
  cells()[(() => flag ? 1 : cells()[0]++ % 3)()] += 5;
  print('$list $reads');
  i = 0;
  cells()[i++] += i++;
  cells()[i - 2] -= cells()[--i];
  print('$i $list $reads');
}

bool say(String name, bool value) {
  print(name);
  return value;
}

T saying<T>(String name, T value) {
  print(name);
  return value;
}

Never stop() {
  print('stop');
  throw StateError('stop');
}

// The order that is seen from outside.
void order(bool flag) {
  var i = 0;
  final values = [1, 2, 3];
  saying('receiver', values)[say('condition', flag) ? i++ : 0] += saying(
    'v',
    1,
  );
  try {
    saying('receiver', values)[say('condition', flag) ? i++ : stop()] += 1;
  } on StateError {
    print('stopped');
  }
  final view = View([4, 5, 6]);
  saying('view', view)[say('condition', flag) ? i++ : 0] += 1;
  saying('view', view)[say('condition', flag) ? ++i % 3 : 2]--;
  print('$i $values ${view.own}');
}

// The receiver changes at each turn.
void turns() {
  final rows = [
    [0, 0],
    [0, 0],
    [0, 0],
  ];
  var n = 0;
  var i = 0;
  List<int> next() => rows[n++];
  for (final flag in [true, false, true]) {
    next()[flag ? i++ : 0] += 1;
  }
  print('$rows $n $i');
  n = 0;
  final Map<String, int?> counts = {'a': null, 'b': 3};
  for (final flag in [true, false, true]) {
    saying('counts', counts)[flag && n++ >= 0 ? 'a' : 'b'] ??= saying('new', n);
  }
  print('$counts $n');
  // A function with a block: its writes are its own.
  final int Function(int) twice = (int by) {
    rows[by > 1 ? n++ % 3 : 0][0] += by;
    return n;
  };
  saying('rows', rows)[[1, 2].map((int by) {
            n += by;
            return twice(by);
          }).last %
          3][1] -=
      4;
  print('$rows $n');
}

Future<int> wait(int v) async => v;

Future<void> later(bool flag) async {
  var i = 0;
  cells()[flag ? await wait(i++) : 1] += flag ? 1 : await wait(i += 2);
  cells()[flag ? await wait(0) : i++ % 3]++;
  print('$i $list $reads');
}

Future<void> main() async {
  round(false, null);
  round(true, 1);
  round(false, 2);
  round(true, null);
  order(false);
  order(true);
  turns();
  await later(false);
  await later(true);
}
