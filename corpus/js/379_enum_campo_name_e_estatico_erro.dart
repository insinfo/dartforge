// erro-de-compilacao
// An enum field `name` is an instance member (the enum `name` is otherwise
// the `EnumName` extension): a static `name` in the same enum conflicts with
// it (`conflicting_static_and_instance`). DartForge took the field's
// implicit getter for the model's synthetic `name` and accepted the program.
enum E {
  a('x');

  const E(this.name);
  final String name;
  static set name(String v) {}
}

void main() {
  print(E.a.name);
}
