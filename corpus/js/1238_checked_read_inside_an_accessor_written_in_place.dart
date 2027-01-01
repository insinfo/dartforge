// The private generic field of an object is read in an accessor of another
// class. Seen through a wider type, the value has to be checked there, and it
// has to be checked too when the accessor is written in place of its call.
// The check is of the compiler: dart2js leaves it out in -O3 and -O4.

class Cell<F> {
  int mark = 7;
  F? f;
}

class Box<T> {
  final Cell<T Function(T)> _cell;
  Box(this._cell);
  int get inner => _cell.mark;
  set inner(int v) => _cell.mark = v;
  // The object reads its own field: nothing to check.
  Cell<T Function(T)> get own => this._cell;
  int get enclosed => (this)._cell.mark;
  set enclosed(int v) => ((this))._cell.mark = v;
}

class Plain<T> {
  final Cell<T> _cell;
  Plain(this._cell);
}

class Relay {
  final Box<Object> box;
  final Plain<Object> plain;
  Relay(this.box, this.plain);
  set mark(int v) => box._cell.mark = v;
  int get mark => box._cell.mark;
  Cell<Object Function(Object)> get cell => box._cell;
  bool get same => box._cell.mark == 7;
  set enclosed(int v) => (this.box._cell).mark = v;
  int get enclosed => (this.box._cell).mark;
  set through(int v) => box.inner = v;
  int get through => box.inner;
  set throughEnclosed(int v) => box.enclosed = v;
  int get throughEnclosed => box.enclosed;
  set covariant(int v) => plain._cell.mark = v;
  int get covariant => plain._cell.mark;
  int direct() => box._cell.mark;
}

// The check of a generic object is against its own type arguments: it does not
// fail because the object is seen through a wider type.
class Linked<T> {
  final Box<T> box;
  Linked(this.box);
  int get mark => box._cell.mark;
  set mark(int v) => box._cell.mark = v;
}

extension type Narrow(Box<int> box) implements Box<Object> {}

class Shown {
  final Narrow narrow;
  Shown(this.narrow);
  set mark(int v) => narrow._cell.mark = v;
  int get mark => narrow._cell.mark;
}

void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } on TypeError {
    print('$n TypeError');
  }
}

void run(Relay r) {
  t('set', () => r.mark = 1);
  t('get', () => r.mark);
  t('cell', () => r.cell.mark);
  t('same', () => r.same);
  t('set enclosed', () => r.enclosed = 2);
  t('get enclosed', () => r.enclosed);
  t('set through', () => r.through = 3);
  t('get through', () => r.through);
  t('set through enclosed', () => r.throughEnclosed = 6);
  t('get through enclosed', () => r.throughEnclosed);
  t('set covariant', () => r.covariant = 4);
  t('get covariant', () => r.covariant);
  t('direct', r.direct);
  t('add', () => r.mark += 1);
}

void main() {
  final cell = Cell<int Function(int)>();
  run(Relay(Box<int>(cell), Plain<int>(Cell<int>())));
  print(cell.mark);
  final exact = Cell<Object Function(Object)>();
  run(Relay(Box<Object>(exact), Plain<Object>(Cell<Object>())));
  print(exact.mark);
  final Box<Object> wide = Box<int>(cell);
  t('own', () => wide.own);
  final Linked<Object> linked = Linked<int>(Box<int>(cell));
  t('set linked', () => linked.mark = 8);
  t('get linked', () => linked.mark);
  final s = Shown(Narrow(Box<int>(cell)));
  t('set shown', () => s.mark = 5);
  t('get shown', () => s.mark);
  print(cell.mark);
}
