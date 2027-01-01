import 'b.dart' deferred as later show x, f;
import 'a.dart' hide main;

Future<void> readLater() async {
  await later.loadLibrary();
  print(later.x);
  later.x = 23;
  print(later.f());
}
