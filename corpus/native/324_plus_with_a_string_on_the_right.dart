// `+` calls the operator of the left operand; a `String` on the right does not
// make it a concatenation.
abstract class Adder {
  String operator +(String s);
}

class MyAdder implements Adder {
  @override
  String operator +(String s) => 'custom:$s';
}

class Log {
  final List<String> lines = [];
  Log operator +(String s) => this..lines.add(s);
  int operator *(String s) => s.length * 2;
}

extension on Set<int> {
  String operator +(String s) => '$length$s';
}

extension type Id(int n) {
  Id operator +(String s) => Id(n + s.length);
}

String addGeneric<T extends Adder>(T a) => a + 'world';
String addNullable(MyAdder? a) => a == null ? 'null' : a + 'x';

void main() {
  print(addGeneric(MyAdder()));
  dynamic d = MyAdder();
  print(d + 'world');
  print(addNullable(MyAdder()));
  Adder a = MyAdder();
  print(a + 'interface');
  var log = Log() + 'a' + 'b';
  log += 'c';
  print(log.lines);
  print(log * 'four');
  print({1, 2} + 'ext');
  print((Id(1) + 'abc').n);
  String? s = 'left';
  print(s + 'right');
  dynamic t = 'dyn';
  print(t + 'amic');
  try {
    print((1 as dynamic) + 'x');
  } on TypeError {
    print('TypeError');
  }
}
