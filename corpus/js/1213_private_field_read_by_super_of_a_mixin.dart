// ddc-wrong: dartdevc 3.6.2 stores a private field as a plain property when nothing overrides it, and a mixin that reads it with `super` through another interface finds no accessor: `null` (UP187); the VM and dart2js print the value.
// The private field is declared by a class that the mixin does not know (JS321).
class View {
  int? get _value => 1;
  set _value(int? v) => print('view $v');
}

class Field {
  int? _value = 2;
}

class Middle extends Field implements View {}

mixin Read on View {
  int? read() => super._value;
  void write(int v) => super._value = v;
}

class Both extends Middle with Read {}

class Only extends View with Read {}

void main() {
  final both = Both();
  print(both.read());
  both.write(3);
  print([both.read(), both._value]);
  final only = Only();
  only.write(4);
  print(only.read());
}
