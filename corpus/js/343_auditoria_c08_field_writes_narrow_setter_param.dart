// field_writes: a forwarding setter whose parameter type is narrower than
// the field (`set ints(List<int> v) => _nums = v;` into `List<num> _nums`).
// `h.ints = []` infers `<int>[]` from the SETTER's context, so the field
// holds a List<int> while the proven-array element type is `num`:
// `_nums.add(1.5)` must throw TypeError (covariant add).

class Holder {
  List<num> _nums = [];
  set ints(List<int> v) => _nums = v;

  List<num>? _maybe;
  set maybeInts(List<int>? v) => _maybe = v;
  List<int>? get maybeInts => null;

  void addNum(num x) => _nums.add(x);
  num first() => _nums[0];
  int get len => _nums.length;

  String addMaybe(num x) {
    final m = _maybe;
    if (m == null) return 'null';
    m.add(x);
    return '${m.length}';
  }
}

class Other {
  List<Object> _objs = [];
  set strings(List<String> v) {
    _objs = v;
  }

  void addObj(Object o) => _objs.add(o);
  int get len => _objs.length;
}

String attempt(Object? Function() f) {
  try {
    return 'ok ${f()}';
  } on TypeError {
    return 'TypeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  final h = Holder();
  h.addNum(0.5);
  print(['before', h.len, h.first()]);
  h.ints = [];
  print(['double', attempt(() => h.addNum(1.5)), h.len]);
  print(['int', attempt(() => h.addNum(2)), h.len, h.first()]);

  h.maybeInts ??= [];
  print(['maybeDouble', attempt(() => h.addMaybe(1.5))]);
  print(['maybeInt', attempt(() => h.addMaybe(1))]);

  final o = Other();
  o.strings = [];
  print(['obj', attempt(() => o.addObj(1)), attempt(() => o.addObj('s')), o.len]);
}
