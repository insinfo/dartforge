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

int plain() => 1;
int fails() => 1;
int get top => 1;
int written = 0;
set topSet(int v) => written = v;
int same() => inner();
int inner() => 1;
int big() {
  var s = 0;
  for (var i = 0; i < 3; i++) {
    s += i;
  }
  return s;
}

T id<T>(T x) => x;

class S {
  static int of() => 1;
  final int a;
  S() : a = 1;
  factory S.made() => S();
  int method() => 1;
  int get getter => 1;
  int operator +(int o) => 1;
  int call() => 1;
  String toString() => 'S1';
  bool operator ==(Object o) => true;
  int get hashCode => 1;
}

extension E on int {
  int twice() => 1;
}

extension type X(int i) {
  int value() => 1;
}

Future<void> waiting() async {
  await gate.future;
  waited = '${plain()} ${t(() => fails())} ${S().method()}';
}

Iterable<int> steps() sync* {
  yield plain();
  yield plain();
  yield fails();
}

final going = steps().iterator;
List<String>? rest;

void main() {
  print('main');
  waiting();
  going.moveNext();
  held = S();
  final s = held as S;
  saved['plain'] = () => plain();
  saved['fails'] = () {
    try {
      return fails();
    } catch (e) {
      return 'caught $e';
    }
  };
  saved['finally'] = () {
    var n = 0;
    try {
      n = fails();
    } finally {
      n += 10;
      written = n;
    }
    return n;
  };
  saved['getter'] = () => top;
  saved['setter'] = () {
    topSet = 5;
    return written;
  };
  saved['two levels'] = () => same();
  saved['loop'] = () => big();
  saved['generic'] = () => id<int>(1);
  saved['static'] = () => S.of();
  saved['constructor'] = () => S().a;
  saved['factory'] = () => S.made().a;
  saved['method'] = () => s.method();
  saved['member getter'] = () => s.getter;
  saved['operator'] = () => s + 1;
  saved['call'] = () => s();
  saved['text'] = () => '$s';
  saved['equal'] = () => s == S();
  saved['hash'] = () => s.hashCode;
  saved['extension'] = () => 4.twice();
  saved['extension type'] = () => X(4).value();
  saved['tear-off'] = () => plain;
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  print('v1 ${saved.length}');
}
