import 'dart:async';

int n = 0;

void arrow() => n += 10;

void block() {
  n += 10;
}

void result() {
  return value();
}

void later() async {
  n += 10;
}

void sooner() {
  n += 10;
}

dynamic value() => n += 100;

class A {
  void method() => n += 10;

  void inherited() {
    n++;
  }

  static void of() => n += 10;
}

class B extends A {}

class C extends A {
  int inherited() => n += 1000;
}

final calls = <String, Function>{};
final gate = Completer<void>();
String waited = '-';

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String text(Object? result) => result is Future ? 'a future' : '$result';

List<String>? done;

void tick() {
  if (!gate.isCompleted) {
    n = 0;
    gate.complete();
    return;
  }
  done ??= [
    for (final e in calls.entries) '${e.key} ${text(e.value())} $n',
  ];
  print('v2 $waited $done');
}
