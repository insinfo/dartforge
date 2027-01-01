// What `package:js` names: `JS$` escapes a name, a private name is the name of
// the property, `@JS('a.b')` is a path from the receiver, and a dynamic access
// finds the same properties, from any library.
@JS()
library names;

import 'package:js/js.dart';
import 'other.dart' as other;

@JS()
external void eval(String code);
@JS()
external int JS$total;
@JS('counter.plus')
external int JS$sum([int? value]);

@JS()
@anonymous
class Options {
  external factory Options({int? JS$class, int? JS$_hidden, int? JS$JS$twice});
  external int? get JS$class;
  external set JS$class(int? value);
  external int? get JS$_hidden;
  external int? get JS$JS$twice;
}

@JS()
class JS$Widget {
  external JS$Widget();
  external static int JS$literal();
  @JS('count')
  external static int amount([int? arg]);
}

@JS('K')
class K {
  external K();
  external int _secret;
  external int _add(int a);
  external Object? get constructor;
  external int prototype;
  external Object? get __proto__;
  @JS('a.b.c')
  external int get path;
}

@JS('object')
external Named get named;

@JS()
class Named {
  external int JS$delete;
  external int JS$for(int a);
}

class D {
  int _secret = 100;
  int prototype = 200;
  int constructor = 300;
  int _add(int a) => _secret + a;
}

String log = '';
dynamic receiver(Object o) {
  log += 'r';
  return o;
}

int value(int x) {
  log += 'v';
  return x;
}

void show(String name, Object? Function() f) {
  log = '';
  Object? result;
  try {
    result = f();
  } on NoSuchMethodError {
    result = 'NoSuchMethodError';
  }
  print('$name: $result${log.isEmpty ? '' : ' $log'}');
}

void main() {
  eval(r'''globalThis.total = 10; globalThis.object = {delete: 1, for: (a) => a + 50};
    globalThis.counter = {n: 30, plus: function () { return this.n + arguments.length; }};
    globalThis.Widget = function () {}; Widget.JS$literal = () => 8;
    Widget.n = 20; Widget.count = function () { return this.n + arguments.length; };
    globalThis.K = function () {
      this._secret = 1; this.prototype = 2; this._add = function (a) { return this._secret + a; };
      this.a = {b: {c: "path".length}}; this["a.b.c"] = 0; this.c = 0;
    };''');
  final o = Options(JS$class: 1, JS$_hidden: 2, JS$JS$twice: 3);
  print('literal ${o.JS$class} ${o.JS$_hidden} ${o.JS$JS$twice} ${o.JS$class = 4} ${o.JS$class}');
  final create = Options.new;
  print('tear-off ${create(JS$class: 7).JS$class}');
  final plus = JS$sum;
  print('top ${JS$total++} ${JS$total} ${plus()} ${plus(1)}');
  final amount = JS$Widget.amount;
  print('static ${JS$Widget.JS$literal()} ${amount()} ${amount(null)} ${identical(amount, JS$Widget.amount)}');
  print('members ${named.JS$delete} ${named.JS$delete = 5} ${named.JS$delete} ${named.JS$for(1)}');
  final k = K(), d = D();
  print('private ${k._secret} ${k._secret = 5} ${k._add(1)} ${k.path}');
  print('inherited ${k.constructor != null} ${k.__proto__ != null}');
  show('read', () => receiver(k)._secret);
  show('write', () => receiver(k)._secret = value(9));
  show('compound', () => receiver(k)._secret += value(1));
  show('increment', () => receiver(k)._secret++);
  show('if null', () => receiver(k)._secret ??= value(1));
  show('call', () => receiver(k)._add(value(2)));
  show('nested', () => receiver(k)._add(receiver(k)._add(value(2))));
  show('prototype', () => receiver(k).prototype + value(1));
  show('null aware', () => receiver(k)?._secret);
  show('dart read', () => receiver(d)._secret);
  show('dart write', () => receiver(d)._secret = value(9));
  show('dart call', () => receiver(d)._add(value(2)));
  show('dart names', () => receiver(d).prototype + receiver(d).constructor);
  show('number', () => receiver(5)._secret);
  show('another library', () => other.secretOf(k));
  show('another library, Dart object', () => other.secretOf(d));
  show('another library, prototype', () => '${other.prototypeOf(k)} ${other.prototypeOf(d)}');
}
