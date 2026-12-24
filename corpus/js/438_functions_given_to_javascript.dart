// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// A Dart function that JavaScript calls through `.toJS` or `allowInterop`
// checks its arguments, as in `dart2js`: a wrong one throws `TypeError` and the
// body does not run. From `-O3` up, as in `dart2js`, it is not checked. A
// function given without either is not called by `dart2js` ("is not a
// function"), so no line here does that (JS25 in `docs/PENDENCIAS.md`).
import 'dart:js_interop';
import 'dart:js_interop_unsafe';
import 'dart:js_util' as js_util;

@JS('eval')
external JSAny? eval(String code);

String seen = 'nothing';

void top(String s) {
  seen = 'top $s';
}

class C {
  C(String s) {
    seen = 'C $s';
  }

  static void fixed(int i) {
    seen = 'fixed $i';
  }

  void method(String s) {
    seen = 'method $s';
  }
}

void attempt(String code) {
  seen = 'nothing';
  try {
    eval('globalThis.$code');
    print('$code: called, $seen');
  } on TypeError {
    print('$code: TypeError, $seen');
  } catch (e) {
    print('$code: another error, $seen');
  }
}

void main() {
  void closure(String? s, [bool b = false]) {
    seen = 'closure $s $b';
  }

  final c = C('');
  globalContext['jsTop'] = top.toJS;
  globalContext['jsStatic'] = C.fixed.toJS;
  globalContext['jsMethod'] = c.method.toJS;
  globalContext['jsClosure'] = closure.toJS;
  globalContext['allowTop'] = js_util.allowInterop(top) as JSAny;
  globalContext['allowStatic'] = js_util.allowInterop(C.fixed) as JSAny;
  globalContext['allowMethod'] = js_util.allowInterop(c.method) as JSAny;
  globalContext['allowClosure'] = js_util.allowInterop(closure) as JSAny;
  globalContext['allowConstructor'] = js_util.allowInterop(C.new) as JSAny;
  for (final way in ['js', 'allow']) {
    attempt("${way}Top('a')");
    attempt('${way}Top(42)');
    attempt('${way}Top(null)');
    attempt('${way}Static(1)');
    attempt('${way}Static(1.5)');
    attempt("${way}Static('a')");
    attempt("${way}Method('a')");
    attempt('${way}Method(42)');
    attempt("${way}Closure('a')");
    attempt('${way}Closure(null, true)');
    attempt('${way}Closure(42)');
    attempt("${way}Closure('a', 'b')");
  }
  attempt("allowConstructor('a')");
  attempt('allowConstructor(42)');
}
