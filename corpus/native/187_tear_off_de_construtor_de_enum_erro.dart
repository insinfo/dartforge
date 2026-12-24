// erro-de-compilacao
// The VM refuses the tear-off of an enum's constructor; `dart2js` accepts it.
enum E {
  a;

  const E();
}

void main() {
  final f = E.new;
  print(f);
}
