// A member whose type has the class's type parameter in a parameter position is
// checked when it is read through a wider static type, whatever form reads it: an
// operator or the read of a compound assignment.
typedef Sink<T> = void Function(T);

class Base<T> {
  Base(this.field);
  Sink<T>? field;
  Sink<T>? get getter => field;
  set getter(Sink<T>? value) => field = value;
  Sink<T> operator [](int i) => (T x) {};
  Sink<T> operator +(Object? other) => (T x) {};
  Sink<T> operator -() => (T x) {};
  Sink<T> operator ~() => (T x) {};
  Sink<T> operator <<(int i) => (T x) {};
  Sink<T> method(int i) => (T x) {};
  R Function<R>(T, R) operator %(int i) => <R>(T a, R b) => b;

  /// Of the class itself: never checked.
  Object? own() => [this[0], this + 1, -this, ~this, this << 1];
}

class Child extends Base<int> {
  Child(super.field);
}

class Cells<T> {
  void Function(T)? last;
  void Function(T)? operator [](int i) => last;
  void operator []=(int i, void Function(T)? value) => last = value;
}

/// `c += 1` gives another counter, seen through the static type of the variable.
class Counter<T> {
  Counter(this.seen);
  final void Function(T) seen;
  void Function(T) operator +(Object? other) => seen;
  void Function(T) operator -(Object? other) => seen;
}

class Slot {
  Slot(this.value);
  dynamic value;
  Counter<num> get counter => value as Counter<num>;
  set counter(Object? v) => value = v;
}

extension On on Base<num> {
  Object? index() => this[0];
  Object? plus() => this + 1;
  Object? minus() => -this;
  Object? tilde() => ~this;
  Object? bareIfNull() => field ??= (num x) {};
  Object? thisIfNull() => this.field ??= (num x) {};
  Object? getterIfNull() => getter ??= (num x) {};
}

extension type View(Base<int> base) implements Base<num> {
  Object? index() => this[0];
  Object? bareIfNull() => field ??= (num x) {};
  Object? getterIfNull() => this.getter ??= (num x) {};
}

/// Its own operators are static functions.
extension type Own<T>(List<T> list) {
  void Function(T) operator [](int i) => list.add;
  void Function(T) operator +(Object? other) => list.add;
}

void step(String name, Object? Function() f) {
  try {
    f();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

Object? bounded<B extends Base<num>>(B b) => b[0];

Object? promoted(Object b) => b is Base<num> ? b + 1 : null;

void reads(String name, Base<num> b) {
  final Base<num>? n = b;
  step('$name []', () => b[0]);
  step('$name ?[]', () => n?[0]);
  step('$name ..[]', () => b..[0]);
  step('$name [] called', () {
    b[0](1);
    return null;
  });
  step('$name +', () => b + 1);
  step('$name <<', () => b << 1);
  step('$name unary -', () => -b);
  step('$name ~', () => ~b);
  step('$name bound', () => bounded(b));
  step('$name promoted', () => promoted(b));
  step('$name own', b.own);
  step('$name dynamic', () => (b as dynamic)[0]);
  step('$name instantiated', () {
    final String Function(num, String) f = b % 1;
    return f;
  });
  step('$name extension []', b.index);
  step('$name extension +', b.plus);
  step('$name extension unary -', b.minus);
  step('$name extension ~', b.tilde);
}

void writes(String name, Base<num> Function() make) {
  step('$name field ??=', () => make().field ??= (num x) {});
  step('$name statement ??=', () {
    make().field ??= (num x) {};
    return null;
  });
  step('$name getter ??=', () => make().getter ??= (num x) {});
  step('$name ?. ??=', () {
    final Base<num>? b = make();
    return b?.field ??= (num x) {};
  });
  step('$name cascade ??=', () => make()..field ??= (num x) {});
  step('$name extension ??=', () => make().bareIfNull());
  step('$name extension this ??=', () => make().thisIfNull());
  step('$name extension getter ??=', () => make().getterIfNull());
}

void main() {
  reads('right', Base<num>((num x) {}));
  reads('int', Base<int>((int x) {}));
  reads('child', Child((int x) {}));
  writes('right', () => Base<num>((num x) {}));
  writes('int', () => Base<int>((int x) {}));
  writes('empty', () => Base<num>(null));
  writes('empty int', () => Base<int>(null));

  final Cells<num> cells = Cells<int>()..last = (int x) {};
  step('[] ??=', () => cells[0] ??= (num x) {});
  step('[] statement ??=', () {
    cells[0] ??= (num x) {};
    return null;
  });

  final view = View(Base<int>((int x) {}));
  step('view []', () => view[0]);
  step('view +', () => view + 1);
  step('view unary -', () => -view);
  step('view this []', view.index);
  step('view ??=', () => view.field ??= (num x) {});
  step('view bare ??=', view.bareIfNull);
  step('view getter ??=', view.getterIfNull);

  final Own<num> own = Own<int>(<int>[]);
  step('own []', () => own[0]);
  step('own +', () => own + 1);

  for (final Counter<num> c in <Counter<num>>[
    Counter<num>((num x) {}),
    Counter<int>((int x) {}),
  ]) {
    step('${c is Counter<int>} operator of +=', () {
      final s = Slot(c);
      return s.counter += 1;
    });
    step('${c is Counter<int>} operator of ++', () {
      final s = Slot(c);
      s.counter++;
      return s.value;
    });
    step('${c is Counter<int>} operator of read --', () => Slot(c).counter--);
    step('${c is Counter<int>} operator of a local', () {
      dynamic seen;
      Object? o = c;
      if (o is Counter<num>) o += 1;
      seen = o;
      return seen;
    });
  }
  splitAccessors();
  shownTypes();
  otherReceivers('right', Cells<num>()..last = (num x) {});
  otherReceivers('int', Cells<int>()..last = (int x) {});
  otherReceivers('empty', Cells<int>());
}

/// The getter is the one of a field, and the setter is overridden.
class OwnSetter<T> extends Base<T> {
  OwnSetter(super.field);
  set field(Sink<T>? value) => super.field = value;
}

mixin SetsField<T> on Base<T> {
  set field(Sink<T>? value) => super.field = value;
}

class MixedSetter<T> = Base<T> with SetsField<T>;

void splitAccessors() {
  final makers = <String, Base<num> Function()>{
    'right own setter': () => OwnSetter<num>((num x) {}),
    'own setter': () => OwnSetter<int>((int x) {}),
    'mixed setter': () => MixedSetter<int>((int x) {}),
  };
  makers.forEach((name, make) {
    step('$name statement ??=', () {
      make().field ??= (num x) {};
      return null;
    });
    step('$name ??=', () => make().field ??= (num x) {});
    step('$name extension ??=', () => make().bareIfNull());
  });
}

class Holder<T> {
  Holder(this.made);
  final Counter<T> made;
  Counter<T> get counter => made;
  set counter(Object? value) => print('written');
  Counter<T> operator [](int i) => made;
  void operator []=(int i, Object? value) => print('written');
  Sink<T>? get sink => made.seen;
  set sink(Object? value) => print('written');
}

/// An extension type shows `Counter<num>` where its object has a `Counter<int>`.
extension type Shown(Holder<int> holder) implements Holder<num> {}

void shownTypes() {
  final shown = Shown(Holder<int>(Counter<int>((int x) {})));
  step('shown +=', () => shown.counter += 1);
  step('shown [] +=', () => shown[0] += 1);
  step('shown statement ++', () {
    shown.counter++;
    return null;
  });
  step('shown ??=', () => shown.sink ??= 1);
}

class Table<T> extends Cells<T> {
  Cells<T> operator +(int i) => this;
  Object? inside() => [super[0], this[0]];
}

/// The operator is one of a superclass of the representation, by a generic
/// `implements`.
extension type Shows<T>(Table<T> table) implements Cells<T> {
  Object? inside() => this[0];
}

extension Chain on void Function(num) {
  void Function(num) operator +(int i) => this;
}

extension First on Cells<num> {
  void Function(num) get first => last!;
  set first(void Function(num) value) => print('written');
}

void otherReceivers(String name, Cells<num> cells) {
  final all = <Cells<num>>[cells];
  step('$name chain', () => all[0][0]);
  step('$name statement', () {
    cells[0];
    return null;
  });
  step('$name ?? of an index', () => cells[0] ?? 1);
  if (name != 'empty') {
    step('$name !', () => cells[0]!);
    step('$name extension operator', () => cells.last! + 1);
    step('$name += of an extension', () => Full.of(cells)[0] += 1);
    step('$name += of an extension member', () => cells.first += 1);
  }
  final Shows<num> shows = switch (cells) {
    Cells<int> c => Shows<int>(Table<int>()..last = c.last),
    _ => Shows<num>(Table<num>()..last = cells.last),
  };
  step('$name shows []', () => shows[0]);
  step('$name shows inside', shows.inside);
  step('$name table inside', shows.table.inside);
}

class Full<T> {
  Full(this.value);
  static Full<num> of(Cells<num> c) =>
      c is Cells<int> ? Full<int>(c.last!) : Full<num>(c.last!);
  final void Function(T) value;
  void Function(T) operator [](int i) => value;
  void operator []=(int i, Object? value) => print('written');
}
