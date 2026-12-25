// ddc-wrong: dartdevc 3.6.2 drops the cast of a function with a `required` named parameter to a type where it is optional (UP57); the VM and dart2js refuse it.
//
// JS124. A static type with `dynamic` inside, as `List<dynamic>`, says nothing
// of the type argument of the value: a cast, a type test in a pattern and the
// test of an object, list, map or record pattern have to run. `dynamic` is a
// top type, never a subtype of `int`, at any depth, also in a supertype, in
// the bound of a type parameter and in the parameters of a function.
import 'dart:async';
import 'dart:collection';

void t(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError {
    print('$name: TypeError');
  }
}

typedef IntToInt = int Function(int);
typedef Anything = Object? Function(dynamic);

final List<dynamic> list = <Object>[1];
final Map<String, dynamic> map = <String, Object>{'a': 1};
dynamic untyped(dynamic x) => x;
int positive(int x) => x;
T generic<T>(T x) => x;
int required({required int a}) => a;
int optional({int a = 1}) => a;

String inCase(List<dynamic> v) => switch (v) {
      List<int> _ => 'List<int>',
      List<Object> _ => 'List<Object>',
      _ => 'other',
    };

String bound(List<dynamic> v) {
  if (v case List<int> x) return 'yes ${x.length}';
  return 'no';
}

String object(Iterable<dynamic> v) {
  if (v case List<int>(length: 1)) return 'yes';
  return 'no';
}

String sequence(List<dynamic> v) {
  if (v case <int>[final a]) return 'yes $a';
  return 'no';
}

String keyed(Map<String, dynamic> v) {
  if (v case <String, int>{'a': final a}) return 'yes $a';
  return 'no';
}

String record((List<dynamic>, int) v) {
  if (v case (List<int> _, 1)) return 'yes';
  return 'no';
}

extension Ints on List<int> {
  String get kind => 'ints';
}

extension Any on List<Object?> {
  String get kind => 'any';
}

extension Calls on int Function(int) {
  String get shape => 'int Function(int)';
}

extension AnyCall on Function {
  String get shape => 'Function';
}

final List<int> ints = <int>[1];
T pick<T>(T a, T b) => a;
void takesInts(List<int> x) => print('ints $x');

class Box<T> {
  final T value;
  Box(this.value);
}

class Holder<T> {
  T cast(List<dynamic> x) => x as T;
}

FutureOr<dynamic> later() => 1;

class Own extends ListBase<dynamic> {
  int length = 0;
  Object? operator [](int i) => null;
  void operator []=(int i, Object? value) {}
  String toString() => 'Own';
}

List<int> bounded<T extends List<dynamic>>(T x) => x as List<int>;
String boundedCase<T extends List<dynamic>>(T x) =>
    switch (x) { List<int> _ => 'List<int>', _ => 'other' };

void main(List<String> args) {
  t('list', () => list as List<int>);
  t('nullable list', () => (list as List<dynamic>?) as List<int>);
  t('map', () => map as Map<String, int>);
  t('nested', () => (<List<dynamic>>[list]) as List<List<int>>);
  t('result', () => untyped as IntToInt);
  t('parameter', () => positive as Anything);
  t('type parameters', () => (generic as Function) is IntToInt);
  t('optional for required', () => required as int Function({int a}));
  t('required for optional',
      () => (optional as int Function({required int a}))(a: 2));
  t('missing required', () => (required as Function) as int Function());
  t('record', () => (list, 1) as (List<int>, int));
  t('to dynamic', () => list as List<dynamic>);
  t('to Object?', () => list as List<Object?>);
  t('to void', () => (list as List<void>).length);
  t('is', () => list is List<int>);
  t('case type', () => inCase(list));
  t('case type, right', () => inCase(<int>[1]));
  t('case variable', () => bound(list));
  t('case variable, right', () => bound(<int>[1]));
  t('case object', () => object(list));
  t('case list', () => sequence(list));
  t('case map', () => keyed(map));
  t('case record', () => record((list, 1)));
  final bool first = args.isEmpty;
  t('extension', () => list.kind);
  t('extension, right', () => ints.kind);
  t('extension on a function', () => untyped.shape);
  t('conditional', () => (first ? list : ints) as List<int>);
  t('conditional, swapped', () => (first ? ints : list) as List<int>);
  t('conditional type',
      () => ([first ? list : ints] as Object) is List<List<int>>);
  t('null aware', () => ((first ? null : ints) ?? list) as List<int>);
  t('switch',
      () => (switch (first) { true => list, false => ints }) as List<int>);
  t('literal', () => [list, ints].first as List<int>);
  t('inferred argument', () => pick(list, ints) as List<int>);
  t('box', () => Box<dynamic>(1) as Box<int>);
  t(
      'box in a case',
      () => switch (Box<dynamic>(1) as Box<dynamic>) {
            Box<int> _ => 'int',
            _ => 'other'
          });
  t(
      'object pattern',
      () => switch (Box<dynamic>(1)) {
            Box<int>(value: final v) => 'int $v',
            _ => 'other'
          });
  t('type variable', () => Holder<List<int>>().cast(list));
  t('future', () => Future<dynamic>.value(1) as Future<int>);
  t('future or', () => later() as int);
  t('record field', () => (a: list) as ({List<int> a}));
  t('statement', () {
    switch (list) {
      case List<int> x:
        return 'int $x';
      case List<Object> x:
        return 'Object $x';
    }
    return 'none';
  });
  t('destructuring', () {
    final (List<dynamic> a, int b) = (list, 1);
    final (x as List<int>, y) = (a, b);
    return '$x $y';
  });
  t(
      'for in',
      () => [
            for (final x in <List<dynamic>>[list]) x as List<int>
          ]);
  t('promotion', () {
    List<dynamic> l = list;
    if (l is List<int>) return 'int';
    return 'dynamic';
  });
  t('argument', () {
    takesInts(list as List<int>);
    return 'passed';
  });
  t('supertype', () => Own() as List<int>);
  t('supertype in a case',
      () => switch (Own()) { List<int> _ => 'List<int>', _ => 'other' });
  t('bound', () => bounded(list));
  t('bound, right', () => bounded(ints));
  t('bound in a case', () => boundedCase(list));
  t('required, kept', () => (required as int Function({required int a}))(a: 3));
}
