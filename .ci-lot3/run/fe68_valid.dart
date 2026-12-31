import 'lib.dart' deferred as d;
import 'lib.dart' as p;
@p.C.k
@p.C(1)
Future<void> main() async {
  await d.loadLibrary();
  print(d.C(1).a);
  print(d.c.a);
  print(const p.C(2).a);
}
