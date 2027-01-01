// A value of type `T` may be `null` when the bound of `T` lets it: `as Object`,
// `!` and the pattern `Object _` test it, alone and inside another type.
// dart2js leaves out the cast `as Object` of such a value; the VM and DDC do not.
import 'dart:async';

void check(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print('$name ${e is TypeError ? 'TypeError' : 'another error'}');
  }
}

Object boxed<T>(T x) => x as Object;
Object sure<T>(T x) => x!;
Object sureNullable<T>(T? x) => x!;
T sameType<T>(T x) => x as T;
Object ofFuture<T>(FutureOr<T> x) => x as Object;
List<Object> ofList<T>(List<T> x) => x as List<Object>;
Object chosen<T>(bool first, T x) => (first ? x : 1) as Object;
num number<T extends num?>(T x) => x as num;
num sureNumber<T extends num?>(T x) => x!;
Object bounded<T extends Object>(T x) => x as Object;
Object fromNullable<T>(T? x) => x as Object;
Object withObject<T>(bool b, T x, Object o) => (b ? x : o) as Object;
Object withDefault<T>(T x) => (x ?? 'a') as Object;
Object withSure<T>(bool b, T x) => (b ? x! : 'a') as Object;
List<Object> listed<T>(T x, Object o) => [x, o] as List<Object>;
Object promoted<T>(T x) => x != null ? x as Object : 'none';
Object promotedSure<T>(T x) => x != null ? x! : 'none';
int asInt<T>(T x) => x is int ? x as int : -1;
String tested<T>(T x) => x is Object ? 'object' : 'null';

String pattern<T>(T x) => switch (x) {
  Object _ => 'object',
  _ => 'null',
};
String listPattern<T>(List<T> x) => switch (x) {
  List<Object> _ => 'objects',
  _ => 'maybe null',
};
String recordPattern<T>((T, int) x) => switch (x) {
  (Object _, int _) => 'object',
  _ => 'null',
};
String variablePattern<T>(T x) {
  if (x case final Object found) return 'found $found';
  return 'null';
}

class Box<T> {
  Box(this.value);
  final T value;
  Object get boxed => value as Object;
  Object get sure => value!;
  late T later;
  late final T once = make();
  int runs = 0;
  T make() {
    runs++;
    return value;
  }
}

void main() {
  check('boxed', () => boxed<int>(1));
  check('boxed null', () => boxed<int?>(null));
  check('sure', () => sure<int>(1));
  check('sure null', () => sure<int?>(null));
  check('sure nullable', () => sureNullable<int>(null));
  check('same type', () => sameType<int?>(null));
  check('future', () => ofFuture<int?>(1));
  check('future null', () => ofFuture<int?>(null));
  check('list', () => ofList<int>([1]).length);
  check('list null', () => ofList<int?>([1]).length);
  check('chosen', () => chosen<int?>(false, null));
  check('chosen null', () => chosen<int?>(true, null));
  check('from nullable', () => fromNullable<int>(4));
  check('from nullable null', () => fromNullable<int>(null));
  check('with object', () => withObject<int?>(true, null, 'a'));
  check('with object not chosen', () => withObject<int?>(false, null, 'a'));
  check('with default', () => withDefault<int?>(null));
  check('with sure', () => withSure<int?>(false, null));
  check('with sure null', () => withSure<int?>(true, null));
  check('listed', () => listed<int?>(null, 'a'));
  check('number', () => number<int>(2));
  check('number null', () => number<int?>(null));
  check('sure number null', () => sureNumber<int?>(null));
  check('bounded', () => bounded<String>('b'));
  check('promoted', () => '${promoted<int?>(3)} ${promoted<int?>(null)}');
  check(
    'promoted sure',
    () => '${promotedSure<int?>(3)} ${promotedSure<int?>(null)}',
  );
  check('as int', () => '${asInt<int?>(3)} ${asInt<int?>(null)}');
  check('tested', () => '${tested<int?>(3)} ${tested<int?>(null)}');
  check('pattern', () => '${pattern<int?>(3)} ${pattern<int?>(null)}');
  check(
    'list pattern',
    () => '${listPattern<int>([1])} ${listPattern<int?>([1])}',
  );
  check(
    'record pattern',
    () => '${recordPattern<int?>((3, 0))} ${recordPattern<int?>((null, 0))}',
  );
  check(
    'variable pattern',
    () => '${variablePattern<int?>(3)} ${variablePattern<int?>(null)}',
  );
  final box = Box<int?>(null);
  check('box', () => box.boxed);
  check('box sure', () => box.sure);
  check('box later', () {
    box.later = null;
    return box.later;
  });
  check('box once', () => '${box.once} ${box.once} ${box.runs}');
}
