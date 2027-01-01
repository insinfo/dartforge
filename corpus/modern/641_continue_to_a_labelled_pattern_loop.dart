// requer-dart: 3.13
// sdk-3.14: vm-right
// sdk-wrong: UP104, language specification, "Continue": a `continue` may name the label of any loop around it, whatever declares the variables of the loop. The front end refuses the four loops below (VM, dart2js and dartdevc, 3.6.2 and 3.13.4); 3.14.5 accepts them and prints the expected output.
// `continue` to the label of a `for`, a `for-in` and an `await for` whose variables a pattern
// declares, and of a `for-in` that assigns an existing variable.
Future<void> main() async {
  final out = <Object?>[];
  final f = <Object? Function()>[];
  a:
  for (var (i, [j]) = (0, [5]); i < 3; i++, j--) {
    for (var (z,) = (i,); z < 3; z++) {
      if (z == 2) continue a;
      f.add(() => (i, j, z));
    }
  }
  int z;
  a:
  for (z in [1, 2, 3]) {
    do {
      if (z == 3) break a;
      out.add(z);
      continue a;
    } while (true);
  }
  a:
  for (final (x, _) in [(1, 2), (3, 4)]) {
    while (true) {
      out.add(x);
      continue a;
    }
  }
  a:
  await for (final (x, _) in Stream.fromIterable([(1, 2), (3, 4)])) {
    for (;;) {
      await null;
      out.add(('stream', x));
      continue a;
    }
  }
  print([for (final x in f) x()]);
  print(out);
}
