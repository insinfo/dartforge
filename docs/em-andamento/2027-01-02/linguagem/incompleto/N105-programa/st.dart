void a(dynamic c) {
  if (c) {}
}
void b(dynamic c) {
  while (!c) {}
}
void d(dynamic c) {
  final x = c ? 1 : 2;
  print(x);
}
void e(dynamic c) {
  do {} while (c);
}
void f(dynamic c) {
  for (; c;) {}
}
void g(dynamic c) {
  assert(c);
  print(true && c);
}
bool h(dynamic c) => c;
void i(dynamic c) {
  print([if (c) 1]);
}
void j(dynamic c) {
  int x = c;
  print(x);
}
void k(dynamic c) {
  print('a' + c);
}
void l(dynamic c) {
  final x = <int>[];
  x.add(c);
  x[0] = c;
}
void t(void Function(dynamic) f, [dynamic v = 's']) {
  try {
    f(v);
  } catch (e, s) {
    print('${s.toString().split('\n').first.replaceAll(RegExp(r'file.*/'), '')} $e');
  }
}
void main() {
  for (final x in [a, b, d, e, f, g, h, i, j, k, l]) {
    t(x);
  }
}
