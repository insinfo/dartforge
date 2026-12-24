// In the body of an enum, `index` and `name` are not lexical declarations: a
// top-level declaration of the same name wins over the inherited member, and an
// extension of the user on the enum gives its own `name`. `values` is declared
// by the enum itself.
final index = 'top index';
String values = 'top values';

enum Outer {
  a,
  b;

  String self() => '$index ${this.index} $name ${this.name}';
  String list() => '$values';
  static String fixed() => '$index $values';
  String closure() => (() => '$index/$name')();
}

mixin OnEnum on Enum {
  String seen() => '$index ${this.index}';
}

enum Mixed with OnEnum { a, b }

enum Extended {
  a,
  b;

  String own() => name;
  String both() => '$name ${this.name}';
}

extension Renamed on Extended {
  String get name => 'renamed $index ${this.index}';
}

enum Parameter {
  a,
  b;

  String shadow(int index) => '$index ${this.index}';
  String local() {
    var name = 'local';
    return '$name ${this.name}';
  }
}

enum Declared {
  a('x'),
  b('y');

  const Declared(this.name);
  final String name;
  String own() => name;
}

void main() {
  print(Outer.b.self());
  print(Outer.b.list());
  print(Outer.fixed());
  print(Outer.a.closure());
  print(Mixed.b.seen());
  print(Extended.b.own());
  print(Extended.b.both());
  print(Parameter.b.shadow(7));
  print(Parameter.b.local());
  print('${Declared.b.own()} ${EnumName(Declared.b).name}');
}
