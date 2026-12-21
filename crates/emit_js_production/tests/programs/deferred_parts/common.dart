class Base {
  final int value;
  Base(this.value);
  String describe() => '${name()}(${value * factor()})';
  String name() => 'Base';
  int factor() => 1;
}

String tag(String s) => '<only-in-the-shared-part:$s>';
