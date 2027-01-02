// A function of an extension has the name `E.member` in what the program reads about it, and
// one of an extension without a name `_extension#<number>.member`. A constructor of an
// extension type is `T.name`, without `new`.
import 'dart:isolate';

final port = RawReceivePort();

/// The lines of the refusal of `message` that tell the way to the port.
void refused(String what, Object? message) {
  try {
    port.sendPort.send(message);
    print('$what: sent');
  } catch (e) {
    final way = '$e'.split('\n').where((line) => line.startsWith(' <- '));
    print(what);
    way.map((line) => line.split(' (from ').first).forEach(print);
  }
}

class Box {
  Object x = port;
}

extension Named on Box {
  void Function() get getter => () => x;
  void Function() operator +(int a) => () => x;
  set setter(int v) => refused('setter', () => x);
  static void Function() still(Box b) => () => b;
  void Function() local() {
    void inner() => x;
    return inner;
  }

  void method() {}
}

extension Generic<T> on List<T> {
  void Function() get getter3 => () => first;
}

extension on Box {
  void Function() get getter2 => () => x;
  set setter2(int v) => refused('setter without a name', () => x);
  void method2() {}
}

extension on String {
  void Function() still2(Box b) => () => b;
}

extension type Id._(Box b) {
  Id(this.b) {
    refused('constructor', () => b);
  }
  Id.named(this.b) {
    refused('named constructor', () => b);
  }
  factory Id.made(Box b) {
    refused('factory', () => b);
    return Id._(b);
  }
  void Function() get getter => () => b;
  void Function() type() => () => b;
}

class Made {
  final Box b;
  Made(this.b) {
    refused('constructor of a class', () => b);
  }
  Made.type(this.b) {
    refused('named constructor of a class', () => b);
  }
}

void main() {
  final b = Box();
  refused('getter', b.getter);
  refused('operator', b + 1);
  b.setter = 1;
  refused('static', Named.still(b));
  refused('local', b.local());
  refused('method', b.method);
  refused('getter without a name', b.getter2);
  b.setter2 = 1;
  refused('method without a name', b.method2);
  refused('generic', [b].getter3);
  refused('second without a name', ''.still2(b));
  Id(b);
  Id.named(b);
  refused('getter of a type', Id.made(b).getter);
  refused('method of a type', Id._(b).type());
  Made(b);
  Made.type(b);
  port.close();
}
