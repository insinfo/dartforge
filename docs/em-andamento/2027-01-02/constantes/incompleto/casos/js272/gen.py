pairs=[ # name, local decls, first, second
("global_alias","","global","globalToo"),
("local_alias","const local = global;","local","global"),
("local_of_local","const a = global; const b = a;","b","a"),
("two_locals","const a = global; const b = global;","a","b"),
("local_creation","const a = Key(1);","a","const Key(1)"),
("same_creation","","const Key(1)","const Key(1)"),
("default_written","","const Key(0)","const Key()"),
("redirecting","","const Key.one()","const Key(1)"),
("named_argument","","const Key.named(v: 1)","const Key(1)"),
("sum","","const Key(1 + 1)","const Key(2)"),
("conditional","","const Key(1 == 1 ? 3 : 4)","const Key(3)"),
("conditional_whole","const a = 1 == 1 ? global : one;","a","global"),
("cast","const a = global as Object;","a","global"),
("parenthesized","const a = (global);","a","global"),
("static_member","","Key.zero","global"),
("static_of_extension","","Ext.held","global"),
("prefixed","","self.global","global"),
("list","","const KeyList([1, 2])","const KeyList([...[1], 2])"),
("list_if","","const KeyList([1, 2])","const KeyList([if (1 == 1) 1, 2])"),
("list_alias","const l = [1, 2];","const KeyList([1, 2])","const KeyList(l)"),
("text","const t = 'b';","const KeyList('ab')","const KeyList('a$t')"),
("record","const r = (1, x: 2);","const KeyList((1, x: 2))","const KeyList(r)"),
("tear_off","","const KeyList(skip)","const KeyList(self.skip)"),
("type_literal","","const KeyList(int)","const KeyList(Int)"),
("generic_written","","const KeyOf<int>(1)","const KeyOf(1)"),
("generic_other","","const KeyOf<int>(1)","const KeyOf<num>(1)"),
("field_initializer","","const KeyField(1)","const KeyField.twice(1)"),
("enum_value","const e = E.a;","e","E.a"),
("different","const a = Key(5);","a","global"),
("shadow","const a = Key(5); const one = a;","one","self.one"),
("list_pattern_element","const a = global;","[a, 1]","[global, 2]"),
("field_pattern","const a = global;","Holder(v: a, w: 1)","Holder(v: global, w: 2)"),
("or","const a = global;","(a || global) && != 1","const Key(7)"),
("closure","const a = global; String f(Object value) { switch (value) { case a when skip(): return 'x'; case global: return 'y'; } return 'z'; } print(f(1));","a","global"),
]
o=["import '%s' as self;","""int calls = 0;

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
"""]
for n,l,a,b in pairs:
    v="[1, 2]" if n.startswith("list_pattern") else "Holder(1, 2)" if n=="field_pattern" else "1"
    o.append(f"void {n}() {{\n  calls = 0;\n  {l}\n  final Object value = {v};\n  switch (value) {{\n    case {a} when skip():\n      print('first');\n    case {b}:\n      print('second');\n    default:\n      break;\n  }}\n  print('{n}: $calls');\n}}\n")
o.append("void main() {\n"+"\n".join(f"  {n}();" for n,*_ in pairs)+"\n}")
open("keys.dart","w").write("\n".join(o).replace("%s","keys.dart"))
