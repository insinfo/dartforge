import 'src/helper.dart' as helper;

part 'src/state_part.dart';

int count = 0;
final List<String> log = <String>[];
final int first = starts('first');

int starts(String name) {
  log.add(name);
  return log.length;
}

class C<T> {
  static int made = 0;
  final int _hidden = ++made;
  int hiddenOf(dynamic other) => other._hidden;
  Type get type => T;
}

enum Tint { red, blue }

sealed class Shape {}

class Dot extends Shape {}

const C<int>? none = null;
const List<Tint> tints = <Tint>[Tint.red];

String nameOf(Object? x) => switch (x) { Tint.red => 'red', Dot() => 'dot', C<int>() => 'C<int>', _ => 'other' };

extension on int {
  int get next => this + 1;
}

int bump() => count = count.next;
int helperCount() => ++helper.calls;
