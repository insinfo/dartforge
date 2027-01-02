// What each deferred part needs is in the initial file or in the parts it loads, whatever the order of the loads.
import 'a.dart' deferred as a;
import 'b.dart' deferred as b;
import 'body.dart' as body;
import 'c.dart' deferred as c;
import 'chain.dart' as chain;
import 'made.dart' as made;
import 'object.dart' as object;
import 'test.dart' as test;

void show(String part, List<(String, Object? Function())> all) {
  for (final (name, run) in all) {
    Object? value;
    try {
      value = run();
    } catch (e) {
      value = 'failed: ${'$e'.split('\n').first}';
    }
    print('$part $name $value');
  }
}

Future<void> first() async {
  await a.loadLibrary();
  show('a', a.all);
}

Future<void> second() async {
  await b.loadLibrary();
  show('b', b.all);
}

Future<void> third() async {
  await c.loadLibrary();
  print('c ${await c.run()}');
}

void main() async {
  print([made.Plain.count, made.Base.name(), made.WithMixin.started, made.Held.last]);
  print([object.things.length, object.closure()]);
  print([body.run(0), body.P().text(0), body.make(null), body.Root.zero()]);
  for (final o in <Object?>[1, 'x', null]) {
    print([test.isKind(o), test.asOther(o), test.shape(o), test.guarded(() {})]);
  }
  for (final load in [first, second, third].reversed) {
    await load();
  }
  await Future.wait([first(), second()]);
}
