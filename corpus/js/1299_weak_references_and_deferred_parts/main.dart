// A function named by a weak reference in the initial file, or in a part, and
// used in the ordinary way only in another part: who reads it has it (JS357).
import 'shared.dart';
import 'a.dart' deferred as a;
import 'b.dart' deferred as b;

int fromVariable = weak(ofVariable)!() as int;

class Holder {
  final Object? value = weak(ofField)!();
}

Future<void> main() async {
  show('function', () => weak(ofMain)!());
  show('static method', () => weak(Statics.method)!());
  show('extension method', () => weak(Ext.method)!());
  show('alias', () {
    const alias = ofAlias;
    return weak(alias)!();
  });
  show('variable', () => fromVariable);
  show('field', () => Holder().value);
  show('calls others', () => weak(ofChain)!());
  show('type', () => weak(ofType) is int Function());
  show('static of a class', () => Kept.here());
  await a.loadLibrary();
  show('argument of a part', () => a.take(weak(ofArgument)));
  a.run();
  await b.loadLibrary();
  b.run();
}
