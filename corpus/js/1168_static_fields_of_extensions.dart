// JS298. Static fields of extensions, named and unnamed: read, written, updated
// and called, inside and outside the extension, beside declarations of the
// library whose names look like theirs.
int runs = 0;

T count<T>(T value) {
  runs++;
  return value;
}

extension E on int {
  static final List<int> items = [for (var i = 0; i < 8; i++) count(i * i)];
  static final List<int> literal = [3, 1, 2];
  static late final List<int> late_ = [count(7), 8];
  static const int constant = 41;
  static const List<int> constants = [5, 6];
  static int counter = 0;
  static int computed = count(100);
  static String? nothing;
  static int Function(int) twice = (x) => x * 2;
  static final int length = count(12);
  static final int name = count(13);

  int get item => items[this] + literal[this % 3] + late_[this & 1];
  int next() => counter += this;
  int call2() => twice(this) + computed++;
  static int sum() {
    var total = 0;
    for (var i = 0; i < items.length; i++) {
      total += items[i];
    }
    return total;
  }
}

// The names the fields of `E` could have in JavaScript.
int E$counter = -1;
String E$items() => 'function';

class E$literal {
  static String x = 'class';
}

extension on String {
  static final List<String> seen = [];
  static int calls = 0;
  int remember() {
    seen.add(this);
    return ++calls;
  }

  String get all => seen.join(',');
}

extension on bool {
  static final List<String> seen = ['other'];
  static int calls = 10;
  int remember() {
    seen.add('$this');
    return ++calls;
  }

  String get all => seen.join(',');
}

// A field whose initializer fails once.
bool ready = false;

extension F on double {
  static final int fails = ready ? count(1) : throw StateError('not ready');
  static List<int> replaced = [1];
}

void main() {
  print([runs, E.constant, E.constants, E.nothing, E.literal]);
  print([2.item, 7.item, runs]);
  print([E.sum(), E.items[3], E.items.length, runs]);
  print([1.next(), 2.next(), E.counter, E.counter++, ++E.counter]);
  print([3.call2(), E.computed, E.twice(21), runs]);
  E.twice = (x) => x - 1;
  E.nothing ??= 'set';
  E.nothing ??= 'again';
  E.computed *= 2;
  print([3.call2(), E.nothing, E.computed]);
  print([E.length, E.name, E.length, runs]);
  E.literal[0] = 9;
  E.literal.sort();
  print([E.literal, E.late_]);
  print([E$counter, E$items(), E$literal.x]);
  print(['a'.remember(), 'b'.remember(), true.remember(), ''.all, true.all]);
  for (var i = 0; i < 2; i++) {
    try {
      print(F.fails);
    } on StateError catch (e) {
      print(e.message);
    }
    ready = true;
  }
  F.replaced = [...F.replaced, 2];
  F.replaced[0]++;
  print(F.replaced);
}
