// The variable of a `for`-`in` may be a setter without a getter, in any scope:
// it is only written. A `dynamic` element is converted to its type.
final log = <String>[];
set top(int v) => log.add('top $v');

int get both => 1;
set both(int v) => log.add('both $v');

class Base {
  set inherited(num v) => log.add('inherited $v');
}

class C extends Base {
  static set fixed(int v) => log.add('fixed $v');
  set own(String v) => log.add('own $v');

  void run() {
    for (fixed in [1]) {}
    for (own in ['a']) {}
    for (inherited in [2.5]) {}
  }

  static void still() {
    for (fixed in [7]) {}
  }
}

void main() async {
  for (top in [1, 2]) {}
  for (both in [3]) {}
  C().run();
  C.still();
  await for (top in Stream.fromIterable([4])) {}
  final dynamic wrong = <dynamic>[5, 'x'];
  try {
    for (top in wrong) {}
  } on TypeError {
    log.add('type error');
  }
  log.forEach(print);
}
