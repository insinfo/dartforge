// A class implements an interface of the SDK with members that it inherits from a
// class that does not.
import 'dart:collection';

class Order<T> {
  int compareTo(T other) => other == null ? 0 : 1;
}

class Ranked<T> extends Order<T> implements Comparable<T> {}
class Another extends Ranked<String> {}

class Find {
  Iterable<Match> allMatches(String s, [int start = 0]) =>
      'a'.allMatches(s, start);
  Match? matchAsPrefix(String s, [int start = 0]) =>
      'a'.matchAsPrefix(s, start);
}

class Letter extends Find implements Pattern {}

abstract interface class Text implements Pattern, Comparable<String> {
  int get length;
  String operator [](int index);
}

class WordBase extends Find {
  final length = 3;
  String operator [](int index) => 'abc'[index];
  int compareTo(String other) => 'abc'.compareTo(other);
}

class Word extends WordBase implements Text {}

class IterBase {
  final iterator = [4, 6].iterator;
}

abstract class ArrayBase extends IterBase implements Iterable<int> {
  @override
  dynamic noSuchMethod(Invocation i) => throw StateError('unexpected');
}

class Array extends ArrayBase {}

abstract class Local {
  int get length;
  void clear();
}

class Ordinary {
  int get length => 11;
  void clear() {}
}

mixin LocalMixin implements Local {}
class Plain extends Ordinary with LocalMixin {}

class NativeBase extends IterableBase<int> {
  Iterator<int> get iterator => [2].iterator;
}
class NativeChild extends NativeBase {}

void main() {
  Comparable<int> rank = Ranked<int>();
  print('comparable ${rank.compareTo(5)}');
  Comparable<String> child = Another();
  print('child ${child.compareTo('x')}');
  Pattern p = Letter();
  print('pattern ${p.allMatches('abac', 1).single.start} ${p.matchAsPrefix('ba', 1)?.end}');
  Text text = Word();
  Pattern pattern = text;
  Comparable<String> order = text;
  print('text ${text.length} ${text[1]} ${pattern.allMatches('aa').length} ${order.compareTo('abc')}');
  Iterable<int> a = Array();
  final it = a.iterator;
  print('field ${it.moveNext()} ${it.current}');
  Local local = Plain();
  local.clear();
  print('local ${local.length}');
  Iterable<int> base = NativeChild();
  print('existing ${base.toList()}');
}
