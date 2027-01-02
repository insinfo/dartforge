import 'dart:async';

final saved = <String, Function>{};
Object? held;
final gate = Completer<void>();
String waited = '-';

Object? call(Object? f) => f is Function ? f() : f;

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is String ? 'threw $e' : '${e.runtimeType}';
  }
}

int plain() => 2;
int fails() => throw 'new';
int get top => 2;
int written = 0;
set topSet(int v) => written = v * 2;
int same() => inner();
int inner() => 2;
int big() {
  var s = 0;
  for (var i = 0; i < 3; i++) {
    s += 10 * i;
  }
  return s;
}

T id<T>(T x) => (2 as dynamic) as T;

class S {
  static int of() => 2;
  final int a;
  S() : a = 2;
  factory S.made() => S();
  int method() => 2;
  int get getter => 2;
  int operator +(int o) => 2;
  int call() => 2;
  String toString() => 'S2';
  bool operator ==(Object o) => false;
  int get hashCode => 2;
}

extension E on int {
  int twice() => 2;
}

extension type X(int i) {
  int value() => 2;
}

Iterable<int> steps() => [];

final going = steps().iterator;
List<String>? rest;

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  if (!gate.isCompleted) {
    gate.complete();
    return;
  }
  rest ??= [
    t(() => going.moveNext() ? going.current : -1),
    t(() => going.moveNext() ? going.current : -1),
  ];
  print('v2 $waited | $rest ${[
    for (final e in saved.entries) '${e.key} ${t(() => call(e.value()))}',
  ]}');
}
