// `FutureOr` and `Null` written through the prefix of an import, in the types of
// declarations: aliases, fields, parameters, returns, bounds and extensions.
import 'dart:async' as a;
import 'dart:core';
import 'dart:core' as c;

typedef Result = a.FutureOr<int>;
typedef Nothing = c.Null;
typedef Function1 = c.Null Function(a.FutureOr<c.int>);

class A {
  c.Null none(c.Null x) => x;
  a.FutureOr<String> text = 'a';
  static a.FutureOr<int>? last;
}

class B<T extends a.FutureOr<num>> {
  T v;
  B(this.v);
}

class D implements B<a.FutureOr<int>> {
  @override
  a.FutureOr<int> v = 1;
}

extension on a.FutureOr<int> {
  String get extended => 'extended';
}

c.Null top(c.Null x) => x;
a.FutureOr<T> id<T>(a.FutureOr<T> x) => x;
a.FutureOr raw(a.FutureOr x) => x;
a.FutureOr<int> later(bool b) => b ? 1 : Future<int>.value(2);
(a.FutureOr<int>, {c.Null n}) record() => (1, n: null);

bool accepts(Object? x) => x is Result;

Future<String> user() async {
  final x = await later(true),
      y = await later(false),
      z = await id<String>('z');
  return '$x $y $z ${await raw(4)}';
}

Future<void> main() async {
  for (final x in [
    null,
    1,
    'a',
    1.5,
    Future<int>.value(2),
    Future<String>.value('b')
  ]) {
    print(
        '${accepts(x)} ${x is Nothing} ${x is a.FutureOr<String>} ${x is a.FutureOr}');
  }
  final Object n = A().none, t = top, l = later;
  print(
      '${n is Function1} ${t is Nothing Function(Nothing)} ${t is Nothing Function(int)}');
  print(
      '${l is Object Function(bool)} ${l is int Function(bool)} ${l is Result Function(bool)}');
  print(
      '${n.runtimeType} ${t.runtimeType} ${l.runtimeType} ${record.runtimeType}');
  final b = A()..text = 'b';
  print(b.text);
  A.last = 1;
  A.last = null;
  print(A.last);
  print(
      '${B<int>(1).runtimeType} ${B<a.FutureOr<num>>(1).runtimeType} ${D().v}');
  print(1.extended);
  print(record());
  print(await user());
}
