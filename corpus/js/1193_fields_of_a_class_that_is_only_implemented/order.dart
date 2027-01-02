// The order of the reads that are written in place.
final log = <String>[];

T say<T>(String s, T v) {
  log.add(s);
  return v;
}

class Cell {
  int y = 0;
}

class Box {
  final Cell held;
  Box(this.held);
}

class Loud implements Box {
  @override
  Cell get held => say('held', Cell());
}

class User {
  final Box b;
  User(this.b);
  set y(int v) => b.held.y = v;
  int get y => b.held.y;
  bool get same => b.held.y == b.held.y;
  int get sum => b.held.y + b.held.y;
  int pick(int a, int c) => c + a;
  int both() => pick(b.held.y, say('second', 1));
}

// The getter puts another object in the variable that the caller reads.
class Changes implements Box {
  final void Function() change;
  Changes(this.change);
  @override
  Cell get held {
    change();
    return say('changes', Cell());
  }
}

abstract class Base implements Box {
  int pick(int a, int c) => c + a;
  int both() => pick(held.y, say('second', 1));
  int twice() => held.y + held.y;
}

class Sub extends Base {
  @override
  Cell get held => say('held', Cell());
}

void run() {
  final u = User(Loud());
  u.y = say('value', 3);
  print(log);
  log.clear();
  u.sum;
  print(log);
  log.clear();
  u.both();
  print(log);
  log.clear();
  Sub().both();
  print(log);
  log.clear();
  Sub().twice();
  print(log);
  log.clear();
  var v = u;
  v = User(Changes(() => v = u));
  v.same;
  print(log);
}
