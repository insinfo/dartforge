// diverge-ddc: `dart:js_interop` only exists on the web; on the VM the program does not compile.
// An extension type with `external` members over a type that accepts `null`:
// its values may be `null`, so a `late` variable tells it from "not written", a
// cast to `Object` and `!` refuse it, and `undefined` is identical to it.
import 'dart:js_interop';

@JS('undefined')
external JSAny? get missing;

extension type Base(JSAny? base) {
  external int get value;
}

int runs = 0;
Base make() {
  runs++;
  return Base(null);
}

Base makeMissing() {
  runs++;
  return Base(missing);
}

late Base top;
late final Base topOnce = make();

class Holder {
  late Base field;
  late final Base once = make();
  late final Base set;
  static late Base kept;
  static final Base eager = make();
}

void check(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print('$name ${e is TypeError ? 'TypeError' : 'another error'}');
  }
}

bool same(Base a, Base b) => identical(a, b);
bool equal(Base a, Base b) => a == b;
bool isNull(Base a) => a == null;
Object box(Base a) => a as Object;
T? orNull<T>(T? x) => x;

void main() {
  check('top', () {
    top = Base(null);
    return top.base == null;
  });
  check(
    'topOnce',
    () => '${topOnce.base == null} ${topOnce.base == null} $runs',
  );
  check('field', () {
    final h = Holder()..field = Base(null);
    return h.field.base == null;
  });
  check('once', () {
    runs = 0;
    final h = Holder();
    return '${h.once.base == null} ${h.once.base == null} $runs';
  });
  check('set', () {
    final h = Holder()..set = Base(null);
    return h.set.base == null;
  });
  check('set twice', () {
    final h = Holder()..set = Base(null);
    h.set = Base(null);
    return 'written';
  });
  check('kept', () {
    Holder.kept = Base(null);
    return Holder.kept.base == null;
  });
  check('local', () {
    late Base l;
    void fill() => l = Base(null);
    fill();
    return l.base == null;
  });
  check('local once', () {
    runs = 0;
    late final l = make();
    return '${l.base == null} ${l.base == null} $runs';
  });
  check('local undefined', () {
    late Base l;
    void fill() => l = Base(missing);
    fill();
    return l.base == null;
  });
  check('local once undefined', () {
    runs = 0;
    late final l = makeMissing();
    return '${l.base == null} ${l.base == null} $runs';
  });
  check('as Object', () => box(Base(null)) == null);
  check('bang', () => Base(null)! == null);
  check('bang base', () => Base(null).base! == null);
  check('is Object', () => Base(null) is Object);
  check(
    'case Object',
    () => switch (Base(null)) {
      Object _ => 'object',
      _ => 'null',
    },
  );
  check('case _!', () {
    final Base? b = Base(null);
    switch (b) {
      case final x?:
        return 'value $x';
      default:
        return 'null';
    }
  });
  check('??', () => (Base(null) as Base?) ?? 'other');
  check('?.', () => (Base(null) as Base?)?.value);
  check('same', () => same(Base(missing), Base(null)));
  check('equal', () => equal(Base(missing), Base(null)));
  check('isNull', () => '${isNull(Base(missing))} ${isNull(Base(null))}');
  check('list', () => (<Base>[Base(null)] as Object) is List<Object>);
  check('as List', () => (<Base>[Base(null)] as List<Object>).length);
  check('text', () => '${Base(null)} ${Base(missing)}');
  check('hash', () => Base(null).base.hashCode == null.hashCode);
  check('runtimeType', () => Base(null).base.runtimeType);
  check('generic', () => orNull<Base>(Base(null)) == null);
  check('record', () => (Base(null), 1));
  check('set of', () => <Base>{Base(null), Base(missing)}.length);
}
