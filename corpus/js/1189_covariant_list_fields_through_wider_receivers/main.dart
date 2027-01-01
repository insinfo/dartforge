// A final list field of a generic class, made by a list literal, read
// through a receiver with wider type arguments: through a variable, a
// forwarding getter, a cast of `this`, the `this` of an extension, a getter
// of the class that returns the list of another object of it, a local holding
// the list, a local copied from that one, a local of a wider type holding
// `this`, a cast of `this` after a read of the field, and a getter of the
// class with a wider declared type. Each store of an element (`add`, `[]=`,
// `addAll`, `insert`) checks it, for a public field and for a private one
// (JS311).
// The reads (`length`, `[]`, `for-in`) and the stores through the class's
// own `this` work as always. A field whose literal has narrower type
// arguments than its declared type (`final List<num> nums = <int>[]`) checks
// its elements even through `this`.

class Pub<T> {
  final List<T> items = [];
  List<T> get view => items;
  List<Object?> get wideView => items;
  final List<num> nums = <int>[];
  void addNum(num v) { nums.add(v); }
  late final Pub<T> inner;
  List<T> get innerItems => inner.items;
  void addInner(T v) { innerItems.add(v); }
  void addCast(Object v) { (this as Pub<Object>).items.add(v); }
  void addAlias(Object v) { final Pub<Object?> me = this; me.items.add(v); }
  void addCastAfterRead(Object v) {
    if (items.length < 0) return;
    (this as Pub<Object>).items.add(v);
  }
  void addOwn(T v) { items.add(v); this.items.add(v); }
  int sumLengths() {
    var n = items.length;
    for (final _ in items) {
      n++;
    }
    return n + (items.isEmpty ? 0 : 1);
  }
}

class Priv<T> {
  final List<T> _items = [];
  List<T> get view => _items;
  List<Object?> get _wideView => _items;
  void addWide(Object v) { _wideView.add(v); }
  final List<num> _nums = <int>[];
  void addNum(num v) { _nums.add(v); }
  late final Priv<T> _inner;
  List<T> get _innerItems => _inner._items;
  void addInner(T v) { _innerItems.add(v); }
  void addCast(Object v) { (this as Priv<Object>)._items.add(v); }
  void addAlias(Object v) { final Priv<Object?> me = this; me._items.add(v); }
  void addCastAfterRead(Object v) {
    if (_items.length < 0) return;
    (this as Priv<Object>)._items.add(v);
  }
  void addCastView(Object v) { (this as Priv<Object>).view.add(v); }
  void addOwn(T v) { _items.add(v); this._items.add(v); }
  T first() => _items[0];
}

extension OnPub on Pub<Object> {
  void addThis(Object v) { this.items.add(v); }
}

extension OnPriv on Priv<Object> {
  void addThis(Object v) { this.view.add(v); }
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
  final p = Pub<int>();
  Pub<Object> pw = p;
  attempt('pub variable', () => pw.items.add('s'));
  attempt('pub getter', () => pw.view.add('s'));
  attempt('pub cast', () => p.addCast('s'));
  attempt('pub alias of this', () => p.addAlias('s'));
  attempt('pub wide getter', () => p.wideView.add('s'));
  attempt('pub narrower literal', () => p.addNum(1.5));
  attempt('pub cast after read', () => p.addCastAfterRead('s'));
  attempt('pub extension', () => pw.addThis('s'));
  p.addOwn(1);
  attempt('pub index set', () => pw.items[0] = 's');
  attempt('pub addAll', () => pw.items.addAll(<Object>['s']));
  attempt('pub insert', () => pw.items.insert(0, 's'));
  final pl = pw.items;
  attempt('pub local', () => pl.add('s'));
  final pl2 = pl;
  attempt('pub local of local', () => pl2.add('s'));
  final pb = Pub<Object>()..inner = p;
  attempt('pub inner getter', () => pb.addInner('s'));
  print('pub: ${p.items} ${pw.items.length} ${pw.items[1]} ${p.sumLengths()}');
  var pn = 0;
  for (final x in pw.items) {
    if (x is int) pn += x;
  }
  print('pub sum: $pn');

  final q = Priv<int>();
  Priv<Object> qw = q;
  attempt('priv variable', () => qw._items.add('s'));
  attempt('priv getter', () => qw.view.add('s'));
  attempt('priv cast', () => q.addCast('s'));
  attempt('priv alias of this', () => q.addAlias('s'));
  attempt('priv wide getter', () => q.addWide('s'));
  attempt('priv narrower literal', () => q.addNum(1.5));
  attempt('priv cast after read', () => q.addCastAfterRead('s'));
  attempt('priv cast getter', () => q.addCastView('s'));
  attempt('priv extension', () => qw.addThis('s'));
  q.addOwn(2);
  attempt('priv index set', () => qw._items[0] = 's');
  attempt('priv addAll', () => qw._items.addAll(<Object>['s']));
  attempt('priv insert', () => qw._items.insert(0, 's'));
  final ql = qw._items;
  attempt('priv local', () => ql.add('s'));
  final ql2 = ql;
  attempt('priv local of local', () => ql2.add('s'));
  final qb = Priv<Object>().._inner = q;
  attempt('priv inner getter', () => qb.addInner('s'));
  print('priv: ${q.view} ${qw._items.length} ${qw._items[1]} ${q.first()}');
  var qn = 0;
  for (final x in qw._items) {
    if (x is int) qn += x;
  }
  print('priv sum: $qn');
}
