// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// The result of an `external` member of `dart:js_interop`'s kind (an extension
// type over a JS type, a `@staticInterop` class, a top-level `@JS` function or
// getter) is cast to its declared type at the boundary, as the CFE lowers it
// (a dynamic read or call, then an implicit downcast): `dart2js -O2` and the
// DDC throw when JavaScript gives `5` or `undefined` for a `String`, `5.5` for
// an `int`, `undefined` for a `JSObject`, `5` for a `JSString`. A nullable type
// accepts `undefined`, and every JS number is a `double`. The arguments of a
// Dart callback called by JavaScript are checked too. From `-O3` up, as in
// `dart2js`, the casts are omitted.
import 'dart:js_interop';

@JS('JSON.parse')
external JSAny _parse(String s);

@JS('Reflect.apply')
external JSAny? _apply(JSFunction f, JSAny? thisArg, JSArray<JSAny?> args);

@JS('JSON.parse')
external String _parseS(String s);

@JS('JSON.parse')
external int? _parseIn(String s);

@JS('dartforgeMissingGlobal')
external String get _missing;

@JS('Math')
@staticInterop
class MathJs {
  external static String random();
}

extension type Obj._(JSObject _) implements JSObject {
  external String get s;
  external String? get sn;
  external int get i;
  external double get d;
  external num get n;
  external bool get b;
  external JSObject get o;
  external JSObject? get on;
  external JSString get js;
  external String m();
}

void t(String label, Object? Function() f) {
  try {
    final v = f();
    print('$label ok ${v == null}');
  } catch (e) {
    print('$label threw');
  }
}

void main() {
  final o = _parse('{"s": 5, "i": 5.5, "d": 5, "n": "x", "b": 1, "js": 5}') as Obj;
  final u = _parse('{}') as Obj;
  t('s=5', () => o.s);
  t('s=undef', () => u.s);
  t('sn=undef', () => u.sn);
  t('i=5.5', () => o.i);
  t('i=undef', () => u.i);
  t('d=5', () => o.d);
  t('n="x"', () => o.n);
  t('b=1', () => o.b);
  t('o=undef', () => u.o);
  t('on=undef', () => u.on);
  t('js=5', () => o.js);
  t('js=undef', () => u.js);
  t('top String<-5', () => _parseS('5'));
  t('top String<-str', () => _parseS('"x"'));
  t('top int?<-null', () => _parseIn('null'));
  t('top int?<-1.5', () => _parseIn('1.5'));
  t('top getter undef', () => _missing);
  t('static interop static', () => MathJs.random());
  t('cb String<-5', () {
    String? seen;
    _apply(((String x) {
      seen = 'called';
      return x.length.toJS;
    }).toJS, null, <JSAny?>[5.toJS].toJS);
    return seen;
  });
  t('cb String<-none', () {
    String? seen;
    _apply(((String x) {
      seen = 'called';
      return null;
    }).toJS, null, <JSAny?>[].toJS);
    return seen;
  });
  t('cb int<-5.5', () {
    String? seen;
    _apply(((int x) {
      seen = 'called';
      return null;
    }).toJS, null, <JSAny?>[5.5.toJS].toJS);
    return seen;
  });
}
