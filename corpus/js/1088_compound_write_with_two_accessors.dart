// A compound write has two accessors, and each one has its own declaration.
class Box {
  int value = 1;
  List<int> cells = [1, 2, 3];
  int operator [](int i) => cells[i];
  void operator []=(int i, int v) => cells[i] = v;
}

extension type OwnGet(Box box) implements Box {
  int get value => box.value + 50;
  int operator [](int i) => box[i] + 50;
  void bump() {
    value += 1;
    this.value++;
    this[0] += 1;
  }
}

extension type OwnSet(Box box) implements Box {
  set value(int v) => box.value = v + 100;
  void operator []=(int i, int v) => box[i] = v + 100;
  void bump() {
    value += 1;
    this.value++;
    this[0] += 1;
  }
}

extension type Short(List<int> list) implements List<int> {
  int get length => list.length - 1;
}

// Each accessor in another extension type.
extension type Low(Box box) {
  int get value => box.value + 1;
  int operator [](int i) => box[i] + 1;
}

extension type High(Low low) implements Low {
  set value(int v) => low.box.value = v + 1000;
  void operator []=(int i, int v) => low.box[i] = v + 1000;
}

// A generic type, and a value written only when the one read is null.
class Cells<T> {
  T first;
  List<T> list;
  Cells(this.first, this.list);
  T operator [](int i) => list[i];
  void operator []=(int i, T v) => list[i] = v;
}

extension type Reads<T>(Cells<T> cells) implements Cells<T> {
  T get first => cells.list[0];
  T operator [](int i) => cells.list[cells.list.length - 1 - i];
}

extension type Writes<T>(Cells<T> cells) implements Cells<T> {
  set first(T v) {
    cells.first = v;
    cells.list.add(v);
  }

  void operator []=(int i, T v) {
    cells.list[i] = v;
    cells.first = v;
  }
}

// The setter has the name of the representation.
extension type Joined(List<int> all) {
  set all(List<int> v) => all.addAll(v);
}

void others() {
  final a = Reads(Cells<num>(1, [2, 3.5]));
  a.first += 1.5;
  print('${a.cells.first} ${a.cells.list}');
  print(a[0] += 1.25);
  print(a.cells.list);
  final b = Writes(Cells<String>('a', ['b', 'c']));
  b.first += 'x';
  print('${b.cells.first} ${b.cells.list}');
  dynamic index = 1;
  print('${b[index] += 'y'} ${b.cells.first} ${b.cells.list}');
  final c = Reads(Cells<int?>(null, [null]));
  print('${c.first ??= 5} ${c.cells.first} ${c[0] ??= 6} ${c.cells.list}');
  print('${c.first ??= 7} ${c.cells.first} ${c[0] ??= 8} ${c.cells.list}');
  final d = Writes(Cells<int?>(null, [null]));
  print('${d.first ??= 5} ${d.cells.first} ${d[0] ??= 6} ${d.cells.list}');
  print('${d.first ??= 7} ${d.cells.first} ${d[0] ??= 8} ${d.cells.list}');
  final j = Joined([1]);
  j.all += [2];
  print(j.all);
}

// The name alone, in a type that only declares the getter: the setter is that of
// the class, or of another extension type.
extension type Names(Box box) implements Box {
  int get value => box.value + 50;
  void put() {
    value = 7;
    print(box.value);
    value += 1;
    print('${value++} ${++value} ${box.value}');
    for (value in [3, 4]) {
      print(value);
    }
  }
}

extension type Over(OwnSet set) implements OwnSet {
  int get value => set.box.value * 2;
  void put() {
    value = 1;
    value += 1;
    print('${set.box.value} ${value--} ${set.box.value}');
    for (value in [3, 4]) {
      print(value);
    }
  }
}

extension type Appends<T>(Cells<List<T>> cells) implements Cells<List<T>> {
  set first(List<T> v) => cells.first = [...cells.first, ...v];
}

extension type Backwards<T>(Appends<T> all) implements Appends<T> {
  List<T> get first => all.cells.first.reversed.toList();
  void put(T v) {
    first = [v];
    first += [v];
    print('$first ${first is List<int>}');
  }
}

// A list whose writes change its length, in a loop that reads it.
extension type Shrink(List<int> list) implements List<int> {
  void operator []=(int i, int v) {
    list.removeLast();
  }
}

extension type Grow(List<int> list) implements List<int> {
  void operator []=(int i, int v) {
    list[i] = v;
    if (list.length < 40) list.add(v);
  }
}

extension type Cut(List<int> list) implements List<int> {
  int get length => list.length - 1;
  void operator []=(int i, int v) {
    list[i] = v;
    if (v == 11) list.length = 3;
  }
}

void loops() {
  final x = Shrink([1, 2, 3, 4]);
  for (var i = 0; i < x.length; i++) {
    x[0] += 1;
  }
  print(x.list);
  final y = Shrink([1, 2, 3, 4]);
  for (var i = 0; i < y.length; i++) {
    y[i]++;
  }
  print(y.list);
  final g = Grow([1, 2]);
  for (var i = 0; i < g.length; i++) {
    g[i] += 1;
  }
  print(g.list);
  final c = Cut([1, 10, 5, 6, 7, 8]);
  for (var i = 0; i < c.length; i++) {
    c[i] += 1;
  }
  print(c.list);
  for (var i = 0; i < c.list.length; i++) {
    c[i] = c[i] + 1;
  }
  print(c.list);
}

void cascades() {
  final g = OwnGet(Box()), s = OwnSet(Box());
  once(g)
    ..value += 1
    ..value += 1
    ..[0] += 1
    ..[1] += 1;
  once(s)
    ..value += 1
    ..value += 1
    ..[0] += 1
    ..[1] += 1;
  print('${g.box.value} ${g.box.cells} ${s.box.value} ${s.box.cells} $calls');
  OwnGet? n = calls > 2 ? g : null;
  OwnSet? m = calls > 2 ? s : null;
  n
    ?..value += 1
    ..[0] += 1;
  m
    ?..value += 1
    ..[0] += 1;
  print('$n $m');
  n = g;
  m = s;
  n
    ?..value += 1
    ..[0] += 1
    ..value -= 1;
  m
    ?..value += 1
    ..[0] += 1
    ..value -= 1;
  print('${g.box.value} ${g.box.cells} ${s.box.value} ${s.box.cells}');
}

int calls = 0;
T once<T>(T v) {
  calls++;
  return v;
}

void main() {
  cascades();
  others();
  loops();
  final box = Box();
  Names(box).put();
  Over(OwnSet(box)).put();
  Backwards(Appends(Cells([1, 2], []))).put(3);
  for (var round = 0; round < 2; round++) {
    final g = OwnGet(Box()), s = OwnSet(Box());
    g.value += 1;
    s.value += 1;
    print('${g.box.value} ${s.box.value}');
    print(
      '${g.value++} ${s.value++} ${++g.value} ${++s.value} ${g.box.value} ${s.box.value}',
    );
    once(g)[once(0)] += 1;
    once(s)[once(0)] += 1;
    print(
      '${g[1]++} ${s[1]++} ${--g[2]} ${--s[2]} ${g.box.cells} ${s.box.cells} $calls',
    );
    g.bump();
    s.bump();
    print('${g.box.value} ${g.box.cells} ${s.box.value} ${s.box.cells}');
    OwnGet? n = round == 0 ? null : g;
    n?.value += 1;
    n?[0] += 1;
    print('${n?.value} ${g.box.cells}');
    final l = Short([1, 2, 3, 4]);
    l.length -= 1;
    print('${l.list}');
    final h = High(Low(Box()));
    h.value += 1;
    h[0] += 1;
    h[1]++;
    print('${h.low.box.value} ${h.low.box.cells}');
  }
}
