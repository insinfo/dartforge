// `add` into a list made by a literal whose element type has no type
// parameters, where the static element type at the call is wider than the
// array's: a local of a wider type holding a field or a top-level variable, a
// getter of a wider type (which the SSA may inline), and a mutable field that
// the program also fills with a literal typed by another context (an
// interface setter of a narrower type, `dynamic`). Each `add` of a wrong
// element throws, for a public and a private field; the `add` through the
// field's own type is stored (JS311).

abstract class Sink {
  set items(List<int> value);
  set _items(List<int> value);
}

class C implements Sink {
  final List<int> xs = [];
  final List<int> _xs = [];
  List<Object> items = [];
  List<Object> _items = [];
  List<Object?> get view => xs;
  List<Object?> get _view => _xs;

  void aliasAdd() {
    final List<Object> alias = xs;
    alias.add('s');
  }

  void aliasAddPrivate() {
    final List<Object> alias = _xs;
    alias.add('s');
  }

  void viewAdd() {
    view.add('s');
  }

  void viewAddPrivate() {
    _view.add('s');
  }

  void itemsAdd() {
    items.add('s');
  }

  void itemsAddPrivate() {
    _items.add('s');
  }

  void ownAdd() {
    xs.add(1);
    _xs.add(2);
    items.add(3);
    _items.add(4);
  }
}

final List<int> top = [];

void topAlias() {
  final List<Object> alias = top;
  alias.add('s');
}

void reset(Sink sink) {
  sink.items = [1];
  sink._items = [2];
}

void attempt(String what, void Function() f) {
  try {
    f();
    print('$what: stored');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  final c = C();
  c.ownAdd();
  attempt('alias', c.aliasAdd);
  attempt('alias private', c.aliasAddPrivate);
  attempt('wider getter', c.viewAdd);
  attempt('wider getter private', c.viewAddPrivate);
  attempt('top-level alias', topAlias);
  reset(c);
  attempt('interface setter', c.itemsAdd);
  attempt('interface setter private', c.itemsAddPrivate);
  final d = C();
  dynamic dd = d;
  dd.items = [5];
  attempt('dynamic write', d.itemsAdd);
  c.ownAdd();
  print('${c.xs} ${c._xs} ${c.items} ${c._items} ${d.items} $top');
}
