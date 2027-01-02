class C {
  const C([this.v = 0]);
  final int v;
}

const dynamic d = 'a';
const String? n = null;
Object? f([
  Object? x = n ?? 'left' ?? C(d),
  Object? y = false && C(d) == C(),
  Object? z = true || C(d) == C(),
  Object? w = true ? 'then' : C(d),
]) =>
    '$x $y $z $w';

void main() {
  print(f());
}
