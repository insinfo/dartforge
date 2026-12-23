// The `name` an enum declares, takes from a mixin or gets from an extension of
// the program comes before `dart:core`'s `EnumName.name`, the implicit field.
enum O {
  a('A!'),
  b('B!');

  const O(this.name);
  final String name;
  String both() => '$name/${this.name}/${(this as Enum).name}';
}

enum Pl {
  x,
  y;

  String self() => '${this.name} $index';
}

mixin Nm on Enum {
  String get name => 'nm$index';
}

enum W with Nm {
  p,
  q;

  String self() => '$name ${this.name}';
}

enum Mt {
  m;

  int name(int x) => x + index;
}

enum Gt<T> {
  g<int>(3),
  h<String>('s');

  const Gt(this.name);
  final T name;
}

extension Ex on Pl {
  String get name => 'ex${this.index}';
}

String gen<T extends Enum>(T t) => t.name;
String pat(O o) => switch (o) { O(:final name) => name };
String patP(Pl o) => switch (o) { Pl(:final name) => name };
void main() {
  print(
      '${O.a.name} ${O.b.both()} ${O.a} ${gen(O.a)} ${pat(O.b)} ${O.values.byName('b')} ${O.values.asNameMap()}');
  print('${Pl.x.name} ${Pl.y.self()} ${gen(Pl.y)} ${patP(Pl.x)} ${(Pl.x as Enum).name}');
  print('${W.p.name} ${W.q.self()} ${gen(W.q)} ${W.q}');
  print('${Mt.m.name(4)} ${[1, 2].map(Mt.m.name).toList()} ${gen(Mt.m)}');
  print('${Gt.g.name + 1} ${Gt.h.name.length} ${gen(Gt.h)}');
  O? o = O.a;
  print(o?.name);
  print(o!.name.length);
  O.a
    ..name
    ..both();
  final l = [O.b, O.a]..sort((x, y) => x.name.compareTo(y.name));
  print(l);
}
