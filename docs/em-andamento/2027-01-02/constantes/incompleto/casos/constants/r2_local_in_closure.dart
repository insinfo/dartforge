void main() {
  const a = <int>[1, 2];
  f() => const <int>[...a];
  g() {
    const b = a;
    return const <int>[...b];
  }
  print(identical(f(), g()));
}
