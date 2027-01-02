// An extension type shows the members of its object with the type arguments of its
// `implements`. The value of a member that has the type parameter of its class in a
// parameter position is checked against that type, and not against the one in the
// representation: also where a compound assignment without a written receiver reads it,
// and where the receiver is another member of the object. JS387.
typedef Sink<T> = void Function(T);

class Base<T> {
  Base(this.field);
  Sink<T>? field;
  Sink<T>? get getter => field;
  set getter(Sink<T>? value) => field = value;
  Sink<T>? method() => field;
  Sink<T> call() => field!;
  Sink<T>? operator [](int i) => field;
  Sink<T>? operator +(int i) => field;
}

class Holder<T> {
  Holder(this.base);
  Base<T> base;
  Base<T> get same => base;
  Base<T> made() => base;
  Base<T> operator [](int i) => base;
}

class Ints extends Holder<int> {
  Ints(super.base);
  Object? own() => base.field;
}

extension type View(Base<int> base) implements Base<num> {
  Object? read() => field;
  Object? bare() => field ??= (num x) {};
  Object? bareGetter() => getter ??= (num x) {};
  Object? written() => this.field ??= (num x) {};
  Object? closure() => (() => field ??= (num x) {})();
  Object? assigned() => field = (num x) {};
}

extension type Over(View view) implements View {
  Object? over() => field ??= (num x) {};
}

/// The type arguments are those of the object.
extension type Same(Base<int> base) implements Base<int> {
  Object? bare() => field ??= (int x) {};
}

extension OnView on View {
  Object? on() => field ??= (num x) {};
}

extension type Shown(Holder<int> holder) implements Holder<num> {
  Object? field() => base.field;
  Object? getter() => same.getter;
  Object? method() => made().method();
  Object? tearOff() => base.method;
  Object? index() => this[0][0];
  Object? plus() => base + 1;
  Object? called() => base();
  Object? calledGetter() => same();
  Object? calledByName() => base.call();
  Object? compound() => base.field ??= (num x) {};
  Object? paren() => (base).field;
  Object? branch() => (holder.base == base ? base : base).field;
  Object? local() {
    final b = base;
    return b.field;
  }
}

extension type OfInts(Ints holder) implements Holder<num> {
  Object? field() => base.field;
  Object? calls() => base();
}

class Cell<X> {
  Cell(this.item);
  X item;
}

/// The type of the object is a type variable in the representation.
extension type OfVariable<S extends Base<int>>(Cell<S> cell) implements Cell<Base<num>> {
  Object? inside() => item.field;
}

void variable<S extends Base<int>>(OfVariable<S> v) {
  step('of a variable', v.inside);
  step('of a variable, field', () => v.item.field);
  step('of a variable, call', () => v.item());
  step('of a variable, compound', () => v.item.field ??= (num x) {});
}

void step(String name, Object? Function() body) {
  try {
    body();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

void views(Base<int> Function() make) {
  final view = View(make());
  step('read', view.read);
  step('bare', View(make()).bare);
  step('bare getter', View(make()).bareGetter);
  step('written', View(make()).written);
  step('closure', View(make()).closure);
  step('assigned', View(make()).assigned);
  step('over', Over(View(make())).over);
  step('same', Same(make()).bare);
  step('on', () => View(make()).on());
}

void holders(Base<int> Function() make) {
  final shown = Shown(Holder<int>(make()));
  step('field', shown.field);
  step('getter', shown.getter);
  step('method', shown.method);
  step('tear-off', shown.tearOff);
  step('index', shown.index);
  step('plus', shown.plus);
  step('called', shown.called);
  step('called getter', shown.calledGetter);
  step('called by name', shown.calledByName);
  step('compound', shown.compound);
  step('paren', shown.paren);
  step('branch', shown.branch);
  step('local', shown.local);
  step('outside field', () => shown.base.field);
  step('outside ?.', () => (shown as Shown?)?.base.field);
  step('outside method', () => shown.made().method());
  step('outside called', () => shown.base());
  step('outside index', () => shown[0][0]);
  final ints = Ints(make());
  step('own', ints.own);
  step('of a class without arguments', OfInts(ints).field);
  step('its call', OfInts(ints).calls);
  variable(OfVariable(Cell(make())));
}

void main() {
  print('a narrower function');
  views(() => Base<int>((int x) {}));
  holders(() => Base<int>((int x) {}));
  print('a wider function');
  views(() => Base<int>((num x) {}));
  holders(() => Base<int>((num x) {}));
}
