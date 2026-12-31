// expect:
// 10
// 24
import 'fe58_b.dart' deferred as later show x, f;
import 'fe58_a.dart' hide main;

Future<void> main() async {
  await later.loadLibrary();
  print(later.x);
  later.x = 23;
  print(later.f());
}
