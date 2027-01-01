// diverge-ddc: `dart:js_interop` only exists on the web; the VM does not even compile the program.
// An extension type that inherits an `external` member keeps the members of its
// representation: arrays, functions, promises and a type parameter.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

@JS('JSON.parse')
external JSObject parse(String text);
@JS('Function')
external JSFunction function(String a, String body);
@JS('Promise.resolve')
external JSPromise<JSNumber> resolved(JSAny? value);

extension type Base(JSObject base) implements JSObject {
  @JS('length')
  external int get count;
}

extension type Items(JSArray<JSNumber> raw) implements Base, JSArray<JSNumber> {
  int get first => raw.toDart.first.toDartInt;
  int get twice => count * 2;
  int get size => this.count;
}

extension type Call(JSFunction raw) implements Base, JSFunction {
  int run(int x) => (callAsFunction(null, x.toJS) as JSNumber).toDartInt;
}

extension type Later(JSPromise<JSNumber> raw)
    implements Base, JSPromise<JSNumber> {
  Future<int> get value async => (await toDart).toDartInt;
}

extension type Holder<T extends JSAny?>(JSArray<T> raw)
    implements Base, JSArray<T> {
  T at(int i) => raw.toDart[i];
  List<T> get all => toDart;
}

T keep<T>(T x) => x;
bool isItems(Object? o) => o is Items;
String kind(Object o) => switch (o) {
  String _ => 'text',
  Items(:final count) => 'items $count',
  _ => 'other',
};

Future<void> main() async {
  final items = Items(parse('[4,5,6]') as JSArray<JSNumber>);
  print('${items.count} ${items.first} ${items.twice} ${items.size}');
  print(items.toDart.map((n) => n.toDartInt).toList());
  print(items.getProperty<JSNumber>('0'.toJS).toDartInt);
  print(
    '${items == items.raw} ${identical(items, items.raw)} ${{items: 1}[items.raw]}',
  );
  print(
    '${isItems(items)} ${kind(items)} ${items is JSArray} ${items is JSObject}',
  );
  print(items.dartify());
  print('$items');
  print(items.isA<JSArray>());
  print(keep(items).count);
  print([items, items].map((i) => i.count).fold<int>(0, (a, b) => a + b));
  final Items? none = null;
  print('${none?.count} ${(none ?? items).count}');
  final f = Call(function('x', 'return x + 1'));
  print('${f.count} ${f.run(4)}');
  final l = Later(resolved(7.toJS));
  print(await l.value);
  print((await l.toDart).toDartInt);
  final h = Holder<JSString>(parse('["a","b"]') as JSArray<JSString>);
  print('${h.count} ${h.at(1).toDart} ${h.all.length}');
  for (final s in h.toDart) {
    print(s.toDart);
  }
  final list = <Base>[items, f, h];
  print(list.map((b) => b.count).toList());
  Object any = items;
  print((any as Items).count);
  print(any is Items ? any.count : -1);
  dynamic d = items;
  final Items back = d;
  print(back.count);
  try {
    print(('text' as Object) as Items);
  } on TypeError {
    print('not items');
  }
  items[0] = 9.toJS;
  print(items[0].toDartInt);
}
