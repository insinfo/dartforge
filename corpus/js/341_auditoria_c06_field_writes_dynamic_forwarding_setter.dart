// field_writes: a dynamic write `d.items = v` records the name `items`, but
// the forwarding setter `items` stores into a field with ANOTHER name
// (`_store`). `fresh_list_field` only checks `dynamic_names` against the
// field's own name, and the forwarding chain is only spoiled by statically
// resolved non-fresh writes.

class View {
  List<int> _store = [];
  set items(List<int> v) => _store = v;

  List<num> _nums = [];
  set nums(List<num> v) => _nums = v;

  List<int>? _maybe;
  set maybe(List<int>? v) {
    _maybe = v;
  }

  void add(int x) => _store.add(x);
  int get len => _store.length;
  int at(int i) => _store[i];
  void addNum(num x) => _nums.add(x);
  int maybeLen() {
    final m = _maybe;
    if (m == null) return -1;
    m.add(1);
    return m.length;
  }
}

String attempt(void Function() f) {
  try {
    f();
    return 'ok';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  } on RangeError {
    return 'RangeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  final v = View();
  v.items = [];
  v.add(1);
  print([v.len, v.at(0)]);

  dynamic d = v;
  d.items = const [1, 2];
  print(['const', attempt(() => v.add(3)), v.len]);
  d.items = List<int>.filled(2, 0);
  print(['fixed', attempt(() => v.add(3)), v.len]);
  d.items = List<int>.unmodifiable([5]);
  print(['unmodifiable', attempt(() => v.add(3)), v.len]);

  d.nums = <int>[1];
  print(['covariant', attempt(() => v.addNum(2.5)), attempt(() => v.addNum(3))]);

  d.maybe = const <int>[];
  print(['maybe', attempt(() => v.maybeLen())]);
}
