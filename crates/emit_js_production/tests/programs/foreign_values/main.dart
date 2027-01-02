// An array of another window, in each way that a value of JavaScript comes into the
// program (JS370). Each one goes to a parameter that the class of the receiver narrows,
// with no conversion on the way.
@JS()
library foreign_values;

import 'dart:async';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';
import 'dart:js_util' as js_util;
import 'dart:typed_data';

import 'legacy.dart' as legacy;
import 'places.dart' as places;

class A {
  @pragma('dart2js:never-inline')
  Object? f(Object? x) => x;
  @pragma('dart2js:never-inline')
  Object? bytes(Object? x) => x;
}

class B extends A {
  @override
  @pragma('dart2js:never-inline')
  Object? f(covariant List<Object?> x) => x.last;
  @override
  @pragma('dart2js:never-inline')
  Object? bytes(covariant Uint8List x) => x.last;
}

final A a = B();

class Views extends A {
  @override
  @pragma('dart2js:never-inline')
  Object? f(covariant ByteData x) => x.lengthInBytes;
}

class Trusting extends A {
  @override
  @pragma('dart2js:never-inline')
  @pragma('dart2js:parameter:trust')
  Object? f(covariant List<Object?> x) => x.last;
}

@JS()
external JSAny? other(String s);
@JS('other')
external JSAny otherAny(String s);
@JS('other')
external JSObject otherObject(String s);
@JS('other')
external JSArray<JSAny?> otherArray(String s);
@JS('other')
external JSUint8Array otherBytes(String s);
@JS('other')
external T otherOf<T extends JSAny?>(String s);
@JS('other')
external Over otherOver(String s);
@JS('other')
external OverAny otherOverAny(String s);
@JS('made')
external JSAny? get made;
@JS('held')
external Holder get held;
@JS('held')
external StaticHolder get staticHeld;
@JS('held')
external JSObject get heldObject;
@JS('lists')
external JSArray<JSAny?> lists();
@JS('lists')
external JSArray<JSArray<JSAny?>> arrays();
@JS('callBack')
external void callBack(JSFunction f);
@JS('callBackNow')
external void callBackNow(JSFunction f);
@JS('later')
external JSPromise<JSAny?> later();
@JS('throws')
external void throws();
@JS()
external JSAny? guarded();
@JS()
external int guardedReads();
@JS()
external JSAny? mixedView();
@JS('useExport')
external JSAny? useExport(JSObject o);

extension type Over._(JSArray<JSAny?> _) implements JSObject {}
extension type OverAny._(JSAny? _) {}
extension type Holder._(JSObject _) implements JSObject {
  external JSAny? list;
  external JSAny? give();
  external JSAny? operator [](int i);
  external static JSAny? fixed;
}
extension type Cell<T extends JSAny?>._(JSObject _) implements JSObject {
  external T list;
  external T give();
}

@JS('Holder')
@staticInterop
class StaticHolder {}

extension StaticHolderMembers on StaticHolder {
  external JSAny? get list;
  external JSAny? give();
}

@JSExport()
class Exported {
  Object? taken;
  Object? written;
  void take(JSAny? x) => taken = a.f(x);
  set put(JSAny? x) => written = a.f(x);
}

void check(String name, Object? Function() f) {
  String r;
  try {
    r = '${f()}';
  } catch (e) {
    r = 'throws';
  }
  print('$name: $r');
}

const two = '[1, 2]';

Future<void> main() async {
  places.main();
  check('trusted parameter', () => (Trusting() as A).f(other(two)));
  check('JSAny?', () => a.f(other(two)));
  check('JSAny', () => a.f(otherAny(two)));
  check('JSObject', () => a.f(otherObject(two)));
  check('JSArray', () => a.f(otherArray(two)));
  check('JSUint8Array', () => a.bytes(otherBytes('new Uint8Array([1, 2])')));
  check('typed JSAny?', () => a.bytes(other('new Uint8Array([1, 2])')));
  check('T of JSAny?', () => a.f(otherOf<JSAny?>(two)));
  check('T of JSArray', () => a.f(otherOf<JSArray<JSAny?>>(two)));
  check('over JSArray', () => a.f(otherOver(two)));
  check('over JSAny', () => a.f(otherOverAny(two)));
  check('getter', () => a.f(made));
  check('field of a type', () => a.f(held.list));
  check('method of a type', () => a.f(held.give()));
  check('index of a type', () => a.f(held[0]));
  check('static of a type', () => a.f(Holder.fixed));
  check('field of T', () => a.f((held as Cell<JSAny?>).list));
  check('method of T', () => a.f((held as Cell<JSArray<JSAny?>>).give()));
  check('static interop get', () => a.f(staticHeld.list));
  check('static interop call', () => a.f(staticHeld.give()));
  check('index JSAny?', () => a.f(lists()[0]));
  check('index JSArray', () => a.f(arrays()[0]));
  check('unsafe get', () => a.f(heldObject.getProperty<JSAny?>('list'.toJS)));
  check('unsafe get array', () => a.f(heldObject.getProperty<JSArray<JSAny?>>('list'.toJS)));
  check('unsafe []', () => a.f(heldObject['list']));
  check('unsafe call', () => a.f(heldObject.callMethod<JSAny?>('give'.toJS)));
  check('unsafe call 1', () => a.f(heldObject.callMethod<JSAny?>('give'.toJS, 1.toJS)));
  check('unsafe call 2', () => a.f(heldObject.callMethod<JSAny?>('give'.toJS, 1.toJS, 2.toJS)));
  check('unsafe call 3',
      () => a.f(heldObject.callMethod<JSAny?>('give'.toJS, 1.toJS, 2.toJS, 3.toJS)));
  check('unsafe call 4',
      () => a.f(heldObject.callMethod<JSAny?>('give'.toJS, 1.toJS, 2.toJS, 3.toJS, 4.toJS)));
  check('unsafe call list',
      () => a.f(heldObject.callMethodVarArgs<JSAny?>('give'.toJS, [1.toJS, 2.toJS])));
  check('unsafe new', () {
    final array = heldObject.getProperty<JSFunction>('Array'.toJS);
    return a.f(array.callAsConstructor<JSObject>(1.toJS, 2.toJS));
  });
  check('unsafe new list', () {
    final array = heldObject.getProperty<JSFunction>('Array'.toJS);
    return a.f(array.callAsConstructorVarArgs<JSObject>([1.toJS, 2.toJS]));
  });
  check('callAsFunction', () {
    final give = heldObject.getProperty<JSFunction>('give'.toJS);
    return a.f(give.callAsFunction(null));
  });
  check('util get', () => a.f(js_util.getProperty<Object?>(held, 'list')));
  check('util call', () => a.f(js_util.callMethod<Object?>(held, 'give', [])));
  check('util call 2', () => a.f(js_util.callMethod<Object?>(held, 'give', [1, 2])));
  check('util new', () {
    final array = js_util.getProperty<Object>(held, 'Array');
    return a.f(js_util.callConstructor<Object>(array, [1, 2]));
  });
  check('util or', () => a.f(js_util.or<Object?>(null, js_util.getProperty(held, 'list'))));
  check('dynamic get', () => a.f((held as dynamic).list));
  check('dynamic call', () => a.f((held as dynamic).give()));
  check('legacy get', () => a.f(legacy.held.list));
  check('legacy dynamic get', () => a.f(legacy.held.anything));
  check('legacy call', () => a.f(legacy.held.give()));
  check('legacy function', () => a.f(legacy.other(two)));
  check('legacy dynamic function', () => a.f(legacy.otherDynamic(two)));
  check('legacy getter', () => a.f(legacy.made));
  check('legacy field of a function', () => a.f(legacy.held.giver()));
  check('legacy getter of a function', () => a.f(legacy.giver()));
  check('legacy Function', () => a.f(legacy.anyGiver()));
  Object? got;
  void Function(Object?) wrapped = (x) => got = a.f(x);
  check('callback', () {
    callBack(((JSAny? x) => got = a.f(x)?.toString().toJS).toJS);
    return got;
  });
  got = null;
  check('callback of JSArray', () {
    callBack(((JSArray<JSAny?> x) {
      got = a.f(x);
    }).toJS);
    return got;
  });
  got = null;
  check('callback optional', () {
    callBack((([JSAny? x]) {
      got = a.f(x);
    }).toJS);
    return got;
  });
  got = null;
  check('callback with this', () {
    callBackNow(((JSAny? now, JSAny? x) {
      got = a.f(now);
    }).toJSCaptureThis);
    return got;
  });
  got = null;
  check('allowInterop', () {
    callBack(js_util.allowInterop(wrapped) as JSFunction);
    return got;
  });
  final exported = Exported();
  useExport(createJSInteropWrapper(exported));
  check('export method', () => exported.taken);
  check('export setter', () => exported.written);
  // A getter of the page does not run before the program uses the list.
  check('getter of the page', () => '${guarded() != null} ${guardedReads()}');
  check('view that inherits from here', () => a.bytes(mixedView()));
  check('data view', () => (Views() as A).f(other('new DataView(new ArrayBuffer(2))')));
  got = null;
  try {
    got = a.f(await later().toDart);
  } catch (e) {
    got = 'throws';
  }
  print('promise: $got');
  try {
    got = a.f(await js_util.promiseToFuture<Object?>(later()));
  } catch (e) {
    got = 'throws';
  }
  print('util promise: $got');
  check('caught', () {
    try {
      throws();
    } catch (e) {
      return a.f(e);
    }
    return 'none';
  });
}
