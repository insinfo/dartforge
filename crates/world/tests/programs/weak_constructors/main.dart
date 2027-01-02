// Weak references to constructors, which dart2js takes and the VM refuses:
// the class and its superclass come with the constructor.
import 'shared.dart';
import 'a.dart' deferred as a;
import 'b.dart' deferred as b;

Future<void> main() async {
  print(weak(OfMain.new)!());
  await a.loadLibrary();
  a.run();
  await b.loadLibrary();
  b.run();
}
