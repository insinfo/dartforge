// A constant map or set keeps its identity hash after the first lookup, which makes its index.
import 'dart:isolate';
enum E { a, b }
class K { const K(); }
const plain = {1: 'a'};
const byEnum = {E.a: 'b'};
const byText = {'x': 'b'};
const byObject = {K(): 'b'};
const set = {1, 2};
Future<void> main() async {
  print(await Isolate.run(() { plain[1]; return identityHashCode(plain); }) == identityHashCode(plain));
  print(await Isolate.run(() { byEnum[E.a]; return identityHashCode(byEnum); }) == identityHashCode(byEnum));
  print(await Isolate.run(() { byText['x']; return identityHashCode(byText); }) == identityHashCode(byText));
  print(await Isolate.run(() { byObject[const K()]; return identityHashCode(byObject); }) == identityHashCode(byObject));
  print(await Isolate.run(() { set.contains(1); return identityHashCode(set); }) == identityHashCode(set));
  print(await Isolate.run(() { E.a.hashCode; return identityHashCode(byEnum); }) == identityHashCode(byEnum));
  print(await Isolate.run(() { identityHashCode(E.a); return identityHashCode(byEnum); }) == identityHashCode(byEnum));
}
