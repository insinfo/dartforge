// A mixin from ANOTHER library, without an `on` clause, overrides with
// getters only the fields of the class it is applied to (setters stay the
// class's). `non_virtual_field`'s descendant map adds each class's OWN
// instance members to its ancestors, so a member that only the applied
// mixin declares may be missed: the field would then be a plain property
// (`plain_field`), read in place, treated as pure in inlined/guarded calls
// (read twice by `a === b || f(a, b)`), proven a JS array (`items`), or read
// through the late store (`lateCount`).

import 'c12_lib.dart';

class Base {
  int plain = 1;
  late int lateCount;
  List<int> items = [];
  List<int>? maybe;

  Base() {
    lateCount = 5;
  }

  int readPlain() => plain;
  int readLate() => lateCount;
  int itemsLen() => items.length;
  int itemAt(int i) => items[i];
  String addItem() {
    try {
      items.add(9);
      return 'ok';
    } on UnsupportedError {
      return 'UnsupportedError';
    }
  }

  String addMaybe() {
    final m = maybe;
    if (m == null) return 'null';
    try {
      m.add(1);
      return 'ok ${m.length}';
    } on UnsupportedError {
      return 'UnsupportedError';
    }
  }

  bool guardPlain() => same(plain, plain);
  bool inlinePlain() => both(plain == 42, plain == 42);
  bool guardThisPlain() => same(this.plain, 42);
}

bool same(Object? a, Object? b) {
  if (identical(a, b)) return true;
  return false;
}

@pragma('dart2js:prefer-inline')
bool both(bool a, bool b) => a && b;

@pragma('dart2js:prefer-inline')
bool twice(int a, int b) => isSame(a, b) && isSame(a, b);

bool isSame(int a, int b) => a == b;

class Mixed extends Base with OverrideGetters {
  bool inlineTwice() => twice(plain, 42);
}

class Plain extends Base {}

void main() {
  final m = Mixed();
  print(['plain', m.readPlain(), hits]);
  print(['late', m.readLate()]);
  print(['itemsLen', m.itemsLen(), m.itemAt(2)]);
  print(['addItem', m.addItem(), m.itemsLen()]);
  print(['addMaybe', m.addMaybe()]);
  hits = 0;
  print(['guard', m.guardPlain(), hits]);
  hits = 0;
  print(['guardThis', m.guardThisPlain(), hits]);
  hits = 0;
  print(['inline', m.inlinePlain(), hits]);
  hits = 0;
  print(['inlineTwice', m.inlineTwice(), hits]);

  final p = Plain();
  print(['basePlain', p.readPlain(), p.readLate(), p.itemsLen(), p.addItem(), p.addMaybe()]);
}
