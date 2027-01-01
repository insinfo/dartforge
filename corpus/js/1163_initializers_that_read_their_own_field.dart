// ddc-wrong: UP179, dartdevc throws at the inner read of a final static; the VM and dart2js run its initializer again.
// JS297, JS299. The initializer of a static field reads the field: the read runs it
// again. A recursion that does not end is a `StackOverflowError`; one that ends
// sets the field, and a final field cannot be set again by the outer run.
int runs = 0;

int again(int Function() read) {
  if (++runs > 1) return 100 + runs;
  return read() + 1;
}

/// The inner read is caught: the outer run must still fail.
int caught(int Function() read) {
  if (++runs > 1) return 100 + runs;
  try {
    read();
  } catch (e) {
    print('caught');
  }
  return runs;
}

extension E on int {
  static final int plain = caught(() => plain);
  static late final int fixed = caught(() => fixed);
}

extension type X(int i) {
  static final int plain = caught(() => plain);
  static late final int fixed = caught(() => fixed);
}

late final int topCaught = caught(() => topCaught);

class C {
  static final int plain = caught(() => plain);
  static late final int caughtFixed = caught(() => caughtFixed);
  static final int fixed = again(() => C.fixed);
  static int open = again(() => C.open);
  static late final int lateFixed = again(() => C.lateFixed);
  static late int lateOpen = again(() => C.lateOpen);
  static late int? lateEmpty = ++runs == 1 ? throw StateError('first') : null;
  static final int? empty = _nothing();
  static int? _nothing() {
    if (++runs > 1) return null;
    return empty == null ? 5 : 6;
  }

  static late final int? hollow = _hollow();
  static int? _hollow() {
    if (++runs > 1) return null;
    try {
      return hollow ?? 7;
    } catch (_) {
      return 9;
    }
  }

  static final int left = right + 1;
  static final int right = left + 1;
  static int self = self + 1;
}

final int top = again(() => top);
int topOpen = again(() => topOpen);
late final int lateTop = again(() => lateTop);
late int lateTopLiteral = 7;
final int topLeft = topRight + 1;
final int topRight = topLeft + 1;

void read(String name, int? Function() field) {
  for (var i = 0; i < 2; i++) {
    try {
      print('$name ${field()} after $runs');
    } on StackOverflowError {
      print('$name overflows');
    } on Error catch (e) {
      print('$name ${'$e'.contains('has been assigned during initialization')} after $runs');
    }
  }
  runs = 0;
}

void main() {
  read('C.fixed', () => C.fixed);
  read('C.open', () => C.open);
  read('C.lateFixed', () => C.lateFixed);
  read('C.lateOpen', () => C.lateOpen);
  read('C.lateEmpty', () => C.lateEmpty);
  C.lateEmpty = 4;
  read('C.lateEmpty', () => C.lateEmpty);
  read('C.empty', () => C.empty);
  read('C.hollow', () => C.hollow);
  read('C.left', () => C.left);
  read('C.self', () => C.self);
  read('top', () => top);
  read('topOpen', () => topOpen);
  read('lateTop', () => lateTop);
  read('lateTopLiteral', () => lateTopLiteral++);
  read('topLeft', () => topLeft);
  read('C.plain', () => C.plain);
  read('C.caughtFixed', () => C.caughtFixed);
  read('E.plain', () => E.plain);
  read('E.fixed', () => E.fixed);
  read('X.plain', () => X.plain);
  read('X.fixed', () => X.fixed);
  read('topCaught', () => topCaught);
}
