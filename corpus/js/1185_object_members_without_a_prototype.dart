// diverge-ddc: `dart:js_interop` only exists on the web; on the VM the program does not compile.
// A JavaScript object without prototype has none of the members of `Object`:
// `hashCode`, `runtimeType` and `toString` answer the same through its interop
// type, an extension type or a `@staticInterop` class, as through `JSObject`.
import 'dart:js_interop';

@JS('Object.create')
external JSObject create(JSObject? prototype);

extension type Ext(JSObject raw) implements JSObject {
  external int get value;
}

@JS()
@staticInterop
class Stat {}

void check(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print('$name ${e is TypeError ? 'TypeError' : 'error'}');
  }
}

void missing(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

bool equalExt(Ext a, Ext b) => a == b;
bool equalStat(Stat a, Stat b) => a == b;
int hashOf(Object o) => o.hashCode;

void main() {
  final raw = create(null);
  final e = Ext(raw);
  final s = raw as Stat;
  check('ext hashCode', () => e.hashCode == raw.hashCode);
  check('ext hashOf', () => hashOf(e) == raw.hashCode);
  check('ext runtimeType', () => e.runtimeType == raw.runtimeType);
  check('ext toString', () => e.toString() == raw.toString());
  check('ext text', () => '$e' == '$raw');
  check('ext toString tear-off', () {
    final f = e.toString;
    return f() == raw.toString();
  });
  check(
    'ext ==',
    () => '${e == raw} ${equalExt(e, e)} ${equalExt(e, Ext(create(null)))}',
  );
  check('ext cascade', () => (e..hashCode) == raw);
  check(
    'ext pattern',
    () => switch (e) {
      Ext(:final hashCode) => hashCode == raw.hashCode,
    },
  );
  check('ext object pattern', () {
    final Ext(runtimeType: t) = e;
    return t == raw.runtimeType;
  });
  check('ext nullable', () {
    final Ext? n = e;
    return n?.hashCode == raw.hashCode;
  });
  missing('ext noSuchMethod', () => e.noSuchMethod(Invocation.getter(#x)));
  missing('ext noSuchMethod tear-off', () {
    final f = e.noSuchMethod;
    return f(Invocation.getter(#x));
  });
  check('stat hashCode', () => s.hashCode == raw.hashCode);
  check('stat runtimeType', () => s.runtimeType == raw.runtimeType);
  check('stat toString', () => s.toString() == raw.toString());
  check('stat text', () => '$s' == '$raw');
  check('stat toString tear-off', () {
    final f = s.toString;
    return f() == raw.toString();
  });
  missing('stat noSuchMethod', () => s.noSuchMethod(Invocation.getter(#x)));
  missing('stat noSuchMethod tear-off', () {
    final f = s.noSuchMethod;
    return f(Invocation.getter(#x));
  });
  check('stat ==', () => '${s == raw} ${equalStat(s, s)}');
  check(
    'stat pattern',
    () => switch (s) {
      Stat(:final hashCode) => hashCode == raw.hashCode,
    },
  );
}
