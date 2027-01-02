import 'keys.dart' as self;

int calls = 0;

class Key {
  const Key([this.v = 0]);
  const Key.one() : this(1);
  const Key.named({this.v = 0});
  static const zero = Key();
  final int v;
  @override
  bool operator ==(Object other) {
    calls++;
    return false;
  }

  @override
  int get hashCode => 0;
}

class KeyList {
  const KeyList(this.v);
  final Object? v;
  @override
  bool operator ==(Object other) {
    calls++;
    return false;
  }

  @override
  int get hashCode => 0;
}

class KeyOf<T> {
  const KeyOf(this.v);
  final T v;
  @override
  bool operator ==(Object other) {
    calls++;
    return false;
  }

  @override
  int get hashCode => 0;
}

class KeyField {
  const KeyField(this.a) : b = a * 2;
  const KeyField.twice(this.a) : b = a + a;
  final int a, b;
  @override
  bool operator ==(Object other) {
    calls++;
    return false;
  }

  @override
  int get hashCode => 0;
}

enum E { a, b }

class Holder {
  final Object v, w;
  Holder(this.v, this.w);
}

extension Ext on int {
  static const held = Key();
}

typedef Int = int;
const global = Key();
const globalToo = global;
const one = Key(1);
bool skip() => false;

void global_alias() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case global when skip():
      print('first');
    case globalToo:
      print('second');
    default:
      break;
  }
  print('global_alias: $calls');
}

void local_alias() {
  calls = 0;
  const local = global;
  final Object value = 1;
  switch (value) {
    case local when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('local_alias: $calls');
}

void local_of_local() {
  calls = 0;
  const a = global;
  const b = a;
  final Object value = 1;
  switch (value) {
    case b when skip():
      print('first');
    case a:
      print('second');
    default:
      break;
  }
  print('local_of_local: $calls');
}

void two_locals() {
  calls = 0;
  const a = global;
  const b = global;
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case b:
      print('second');
    default:
      break;
  }
  print('two_locals: $calls');
}

void local_creation() {
  calls = 0;
  const a = Key(1);
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case const Key(1):
      print('second');
    default:
      break;
  }
  print('local_creation: $calls');
}

void same_creation() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key(1) when skip():
      print('first');
    case const Key(1):
      print('second');
    default:
      break;
  }
  print('same_creation: $calls');
}

void default_written() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key(0) when skip():
      print('first');
    case const Key():
      print('second');
    default:
      break;
  }
  print('default_written: $calls');
}

void redirecting() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key.one() when skip():
      print('first');
    case const Key(1):
      print('second');
    default:
      break;
  }
  print('redirecting: $calls');
}

void named_argument() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key.named(v: 1) when skip():
      print('first');
    case const Key(1):
      print('second');
    default:
      break;
  }
  print('named_argument: $calls');
}

void sum() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key(1 + 1) when skip():
      print('first');
    case const Key(2):
      print('second');
    default:
      break;
  }
  print('sum: $calls');
}

void conditional() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const Key(1 == 1 ? 3 : 4) when skip():
      print('first');
    case const Key(3):
      print('second');
    default:
      break;
  }
  print('conditional: $calls');
}

void conditional_whole() {
  calls = 0;
  const a = 1 == 1 ? global : one;
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('conditional_whole: $calls');
}

void cast() {
  calls = 0;
  const a = global as Object;
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('cast: $calls');
}

void parenthesized() {
  calls = 0;
  const a = (global);
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('parenthesized: $calls');
}

void static_member() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case Key.zero when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('static_member: $calls');
}

void static_of_extension() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case Ext.held when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('static_of_extension: $calls');
}

void prefixed() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case self.global when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('prefixed: $calls');
}

void list() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyList([1, 2]) when skip():
      print('first');
    case const KeyList([
        ...[1],
        2
      ]):
      print('second');
    default:
      break;
  }
  print('list: $calls');
}

void list_if() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyList([1, 2]) when skip():
      print('first');
    case const KeyList([if (1 == 1) 1, 2]):
      print('second');
    default:
      break;
  }
  print('list_if: $calls');
}

void list_alias() {
  calls = 0;
  const l = [1, 2];
  final Object value = 1;
  switch (value) {
    case const KeyList([1, 2]) when skip():
      print('first');
    case const KeyList(l):
      print('second');
    default:
      break;
  }
  print('list_alias: $calls');
}

void text() {
  calls = 0;
  const t = 'b';
  final Object value = 1;
  switch (value) {
    case const KeyList('ab') when skip():
      print('first');
    case const KeyList('a$t'):
      print('second');
    default:
      break;
  }
  print('text: $calls');
}

void record() {
  calls = 0;
  const r = (1, x: 2);
  final Object value = 1;
  switch (value) {
    case const KeyList((1, x: 2)) when skip():
      print('first');
    case const KeyList(r):
      print('second');
    default:
      break;
  }
  print('record: $calls');
}

void tear_off() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyList(skip) when skip():
      print('first');
    case const KeyList(self.skip):
      print('second');
    default:
      break;
  }
  print('tear_off: $calls');
}

void type_literal() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyList(int) when skip():
      print('first');
    case const KeyList(Int):
      print('second');
    default:
      break;
  }
  print('type_literal: $calls');
}

void generic_written() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyOf<int>(1) when skip():
      print('first');
    case const KeyOf(1):
      print('second');
    default:
      break;
  }
  print('generic_written: $calls');
}

void generic_other() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyOf<int>(1) when skip():
      print('first');
    case const KeyOf<num>(1):
      print('second');
    default:
      break;
  }
  print('generic_other: $calls');
}

void field_initializer() {
  calls = 0;

  final Object value = 1;
  switch (value) {
    case const KeyField(1) when skip():
      print('first');
    case const KeyField.twice(1):
      print('second');
    default:
      break;
  }
  print('field_initializer: $calls');
}

void enum_value() {
  calls = 0;
  const e = E.a;
  final Object value = 1;
  switch (value) {
    case e when skip():
      print('first');
    case E.a:
      print('second');
    default:
      break;
  }
  print('enum_value: $calls');
}

void different() {
  calls = 0;
  const a = Key(5);
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('different: $calls');
}

void shadow() {
  calls = 0;
  const a = Key(5);
  const one = a;
  final Object value = 1;
  switch (value) {
    case one when skip():
      print('first');
    case self.one:
      print('second');
    default:
      break;
  }
  print('shadow: $calls');
}

void list_pattern_element() {
  calls = 0;
  const a = global;
  final Object value = [1, 2];
  switch (value) {
    case [a, 1] when skip():
      print('first');
    case [global, 2]:
      print('second');
    default:
      break;
  }
  print('list_pattern_element: $calls');
}

void field_pattern() {
  calls = 0;
  const a = global;
  final Object value = Holder(1, 2);
  switch (value) {
    case Holder(v: a, w: 1) when skip():
      print('first');
    case Holder(v: global, w: 2):
      print('second');
    default:
      break;
  }
  print('field_pattern: $calls');
}

void or() {
  calls = 0;
  const a = global;
  final Object value = 1;
  switch (value) {
    case (a || global) && != 1 when skip():
      print('first');
    case const Key(7):
      print('second');
    default:
      break;
  }
  print('or: $calls');
}

void closure() {
  calls = 0;
  const a = global;
  String f(Object value) {
    switch (value) {
      case a when skip():
        return 'x';
      case global:
        return 'y';
    }
    return 'z';
  }

  print(f(1));
  final Object value = 1;
  switch (value) {
    case a when skip():
      print('first');
    case global:
      print('second');
    default:
      break;
  }
  print('closure: $calls');
}

void main() {
  global_alias();
  local_alias();
  local_of_local();
  two_locals();
  local_creation();
  same_creation();
  default_written();
  redirecting();
  named_argument();
  sum();
  conditional();
  conditional_whole();
  cast();
  parenthesized();
  static_member();
  static_of_extension();
  prefixed();
  list();
  list_if();
  list_alias();
  text();
  record();
  tear_off();
  type_literal();
  generic_written();
  generic_other();
  field_initializer();
  enum_value();
  different();
  shadow();
  list_pattern_element();
  field_pattern();
  or();
  closure();
}
