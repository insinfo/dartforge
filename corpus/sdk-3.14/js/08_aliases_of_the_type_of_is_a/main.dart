// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// The type of `x.isA<T>()` comes from an alias, which may also say that it takes
// null: the function of the library that checks it is that of the type, not of
// the name written. Each one is only used here.
import 'dart:js_interop';

import 'mine.dart' as mine;
import 'shapes.dart' as shapes;

typedef Items = JSArray;
typedef ObjectOrNull = JSObject?;
typedef Again = Items;
typedef Callback = JSExportedDartFunction<void Function()>;
typedef ItemsOf<T extends JSAny?> = JSArray<T>;
typedef Own = mine.JSArray;

@JS('Object.create')
external JSAny? _create(JSAny? prototype);

List<bool> checks(JSAny? x) => [
  x.isA<Items>(),
  x.isA<Items?>(),
  x.isA<ObjectOrNull>(),
  x.isA<Again>(),
  x.isA<Again?>(),
  x.isA<Callback>(),
  x.isA<Callback?>(),
  x.isA<ItemsOf<JSNumber>>(),
  x.isA<shapes.Far>(),
  x.isA<shapes.Far?>(),
  x.isA<shapes.FarOrNull>(),
  x.isA<Own>(),
  x.isA<mine.JSArray?>(),
];

void main() {
  void nothing() {}
  final values = <String, JSAny?>{
    'null': null,
    'array': <JSAny?>[].toJS,
    'object': JSObject(),
    'no prototype': _create(null),
    'function': nothing.toJS,
    'box': DateTime(2000).toJSBox,
    'map': mine.JSArray(),
    'string': 'text'.toJS,
  };
  values.forEach((name, value) {
    print('$name ${[for (final c in checks(value)) c ? 1 : 0].join()}');
  });
}
