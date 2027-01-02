// What a part makes through the prefix of another deferred import, or the first file
// through its own, comes with that import: the constructor and all it uses.
import 'a.dart' deferred as a;
import 'b.dart' deferred as b;
import 'body.dart';
import 'c.dart' deferred as c;
import 'x.dart' deferred as x;

Future<void> main() async {
  print(run());
  await a.loadLibrary();
  await a.go();
  await c.loadLibrary();
  c.go();
  await x.loadLibrary();
  print('${x.Direct().v} ${x.Named.other().v} ${x.Alias().v} ${x.Made().v}');
  final make = () => x.Torn();
  print('${make().v} ${x.Statics.make()} ${x.Fields().v}');
  x.written = 12;
  await b.loadLibrary();
  b.go();
}
