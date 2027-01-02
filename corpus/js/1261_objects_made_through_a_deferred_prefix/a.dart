import 'x.dart' deferred as n;

Future<void> go() async {
  await n.loadLibrary();
  print('a ${n.Nested().v}');
}
