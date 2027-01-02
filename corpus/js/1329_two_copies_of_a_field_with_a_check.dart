// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep one storage for the fields of a mixin that is twice in the chain of superclasses (UP69); the VM is right.
// prod-follows-vm: dart2js keeps one storage for the fields of a mixin that is twice in the chain of superclasses (UP69).
// The second copy of a mixin has its own field, and the class of the application also
// checks what the `super` of a later mixin writes there. JS365.

class AnyCount {
  covariant Object? count = 'AnyCount';
  void add(covariant Object? x) => print('AnyCount $x');
}

mixin IntCount {
  int count = 0;
  int calls = 0;
  void add(int x) {
    calls += 1;
    count += x;
  }
}

mixin Writes on AnyCount {
  void writes(int x) {
    super.count = x;
    super.add(x);
    print('$count ${super.count}');
  }
}

class Once extends AnyCount with IntCount {
  List<int> get below => [super.count, super.calls];
  void low(int x) {
    super.count = x;
    super.add(1);
  }
}

class Twice extends Once with IntCount, Writes {
  List<int> get above => [super.count as int, super.calls];
}

// The word comes with the second application only.
abstract class Any {
  abstract covariant Object? count;
  void add(covariant Object? x);
}

mixin Adds implements Any {}

mixin WritesAny on Any {
  void writes(int x) {
    super.count = x;
    super.add(x);
    print('$count ${super.count}');
  }
}

class First with IntCount {
  List<int> get below => [super.count, super.calls];
  void low(int x) => super.count = x;
}

class Second extends First with IntCount, Adds, WritesAny {}

void main() {
  final a = Twice();
  a.writes(5);
  print([a.below, a.above, a.count, a.calls]);
  a.low(7);
  print([a.below, a.above, a.count, a.calls]);
  a.writes(9);
  print([a.below, a.above, a.count, a.calls]);
  final b = Once()..low(3);
  print([b.below, b.count, b.calls]);

  final c = Second();
  c.writes(5);
  c.low(7);
  c.writes(9);
  print([c.below, c.count, c.calls]);
}
