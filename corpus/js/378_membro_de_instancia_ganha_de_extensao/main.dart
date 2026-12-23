// An instance member always wins over an extension member with the same name.
// The enum `name` is `dart:core`'s `EnumName` extension, so an enum that
// declares its own `name` (field, getter or method) must use its own member
// when the static type is the enum, and the extension when it is `Enum`.

import 'l378_lib.dart' hide ObjectName;

enum FieldName {
  x('field x'),
  y('field y');

  const FieldName(this.name);
  @override
  final String name;
}

enum GetterName {
  a;

  @override
  String get name => 'getter a';
}

enum MethodName {
  m;

  String name([String s = '']) => 'method m$s';
}

mixin Named on Enum {
  String get name => 'mixin $index';
}

enum WithNamed with Named { p, q }

abstract interface class HasName {
  String get name;
}

enum Implements implements HasName {
  i('impl i');

  const Implements(this.name);
  @override
  final String name;
}

enum Plain { plain }

extension OnFieldName on FieldName {
  String get name => 'extension on FieldName';
}

extension OnObject on Object {
  String get foo => 'ext foo';
  String bar() => 'ext bar';
  int operator -(int o) => -1;
}

class C {
  String get foo => 'inst foo';
  String bar() => 'inst bar';
  int operator -(int o) => 42;
}

mixin M {
  String get foo => 'mixin foo';
}

class WithM with M {}

extension type ET(C c) implements C {}

extension type EnumView(Enum e) {
  String get name => 'view of ${e.index}';
}

extension type FieldView(FieldName f) implements FieldName {}

String bounded<T extends FieldName>(T t) => t.name;
String boundedMixin<T extends Named>(T t) => t.name;
String boundedC<T extends C>(T t) =>
    '${t.foo} ${t.bar()} ${t - 1} ${(t.bar)()}';

String fromEnum(Enum e) => e.name;

void main() {
  // Enum field `name`.
  print(FieldName.x.name);
  print(FieldName.y.name);
  print([for (final v in FieldName.values) v.name].join(','));
  print(fromEnum(FieldName.x));
  print(bounded(FieldName.y));
  print(FieldView(FieldName.x).name);
  FieldName? maybe = FieldName.y;
  print(maybe?.name);
  Enum? maybeEnum = FieldName.y;
  print(maybeEnum?.name);
  dynamic d = FieldName.x;
  print(d.name);
  print(FieldName.x.toString());

  // Enum getter `name`.
  print(GetterName.a.name);
  print(fromEnum(GetterName.a));
  dynamic dg = GetterName.a;
  print(dg.name);

  // Enum method `name`.
  print(MethodName.m.name());
  print(MethodName.m.name('!'));
  final tear = MethodName.m.name;
  print(tear('?'));
  print(fromEnum(MethodName.m));
  dynamic dm = MethodName.m;
  print(dm.name('#'));

  // Mixin on `Enum` declaring `name`.
  print(WithNamed.q.name);
  print(boundedMixin(WithNamed.p));
  print(fromEnum(WithNamed.q));
  Named n = WithNamed.p;
  print(n.name);

  // Field implementing an interface getter.
  print(Implements.i.name);
  HasName h = Implements.i;
  print(h.name);
  print(fromEnum(Implements.i));

  // Extension type over `Enum` declaring `name`.
  print(EnumView(Plain.plain).name);
  print(EnumView(FieldName.y).name);

  // A plain enum has no `name` instance member: the extension applies
  // statically, and a dynamic get does not see extensions.
  print(Plain.plain.name);
  dynamic dp = Plain.plain;
  try {
    print(dp.name);
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }

  // `Object` extension members against instance members.
  final c = C();
  print('${c.foo} ${c.bar()} ${c - 1} ${(c.bar)()}');
  final M m = WithM();
  print(m.foo);
  final et = ET(C());
  print('${et.foo} ${et.bar()} ${et - 1}');
  print(boundedC(C()));
  print(enumNameHere(FieldName.x));
  print(enumNameHere(Plain.plain));
  print(fieldNameHere(FieldName.y));
  print(plainNameHere(Plain.plain));
  print(objectNameHere(GetterName.a));
  print(FieldName.x.foo);
}
