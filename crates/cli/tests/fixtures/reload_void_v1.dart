import 'dart:async';

int n = 0;

void arrow() {
  n++;
}

void block() => n++;

void result() {
  n++;
}

void later() {
  n++;
}

void sooner() async {
  n++;
}

dynamic value() => n += 100;

class A {
  void method() {
    n++;
  }

  void inherited() {
    n++;
  }

  static void of() {
    n++;
  }
}

class B extends A {}

final calls = <String, Function>{};
final gate = Completer<void>();
String waited = '-';

Future<void> waiting() async {
  await gate.future;
  arrow();
  block();
  result();
  waited = '$n';
}

void main() {
  print('main');
  waiting();
  final a = A();
  final A b = B();
  calls['arrow'] = () => arrow();
  calls['block'] = () => block();
  calls['result'] = () => result();
  calls['later'] = () => later();
  calls['sooner'] = () => sooner();
  calls['method'] = () => a.method();
  calls['inherited'] = () => b.inherited();
  calls['static'] = () => A.of();
  calls['statement'] = () {
    arrow();
    block();
    return n;
  };
  calls['tear-off'] = arrow;
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String text(Object? result) => result is Future ? 'a future' : '$result';

void tick() {
  print('v1 ${calls.length}');
}
