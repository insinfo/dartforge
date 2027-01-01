// A final list field made by a literal, read through the `this` of an
// extension and of an extension type on its class, when another class
// implements the field with a getter that returns a list that is not an
// array, or with a list of a narrower type: the index, the `for-in`, `length`
// and `isEmpty` read the other object's list, and `add` checks the element
// (JS334).
import 'dart:collection';

class A {
  final List<Object> xs = [];
  final List<Object> _ys = [];
}

class V implements A {
  List<Object> get xs => UnmodifiableListView<Object>([1, 2]);
  List<Object> get _ys => UnmodifiableListView<Object>([3, 4]);
}

class B implements A {
  final List<int> xs = [5];
  final List<int> _ys = [6];
}

extension E on A {
  Object first() => this.xs[0];
  int walk() {
    var n = 0;
    for (final x in this.xs) {
      n += x as int;
    }
    return n;
  }
  String sizes() => '${this.xs.length} ${this.xs.isEmpty} ${this.xs.isNotEmpty}';
  Object firstPrivate() => this._ys[0];
  int walkPrivate() {
    var n = 0;
    for (final x in this._ys) {
      n += x as int;
    }
    return n;
  }
  void put() => this.xs.add('s');
  void putPrivate() => this._ys.add('s');
}

extension type T(A rep) implements A {
  int walkHere() {
    var n = 0;
    for (final x in this.xs) {
      n += x as int;
    }
    return n;
  }
  void putHere() => this.xs.add('s');
}

void attempt(String what, void Function() f) {
  try {
    f();
    print('$what: stored');
  } on TypeError {
    print('$what: TypeError');
  } on UnsupportedError {
    print('$what: UnsupportedError');
  }
}

void main() {
  final v = V();
  print('${v.first()} ${v.walk()} ${v.sizes()}');
  print('${v.firstPrivate()} ${v.walkPrivate()}');
  print(T(v).walkHere());
  final b = B();
  attempt('extension add', () => b.put());
  attempt('extension private add', () => b.putPrivate());
  attempt('extension type add', () => T(b).putHere());
  attempt('unmodifiable add', () => v.put());
  print('${b.xs} ${b._ys}');
  final a = A();
  a.put();
  print('${a.first()} ${a.sizes()}');
}
