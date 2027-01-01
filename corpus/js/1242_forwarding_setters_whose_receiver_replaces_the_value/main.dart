// A setter whose whole body stores its parameter in a field, but whose
// receiver is evaluated first and replaces the parameter: the field holds
// what the receiver put there, here a list that is not a growable array, so
// its reads (`length`, `[]`, `for`-in) must not take the array forms; and a
// list of a narrower type, so its `add` keeps the element check (JS337).

import 'dart:collection';

class Box {
  List<int> stash = [];
  List<Object> wide = [];

  Box pick(Object? ignored) => this;

  set relayStash(List<int> v) =>
      pick(v = UnmodifiableListView<int>([7, 8, 9])).stash = v;

  set relayWide(List<Object> v) => pick(v = <int>[]).wide = v;

  int count() => stash.length;
  int first() => stash[0];
}

void main() {
  final b = Box();
  b.relayStash = [];
  print('${b.count()} ${b.first()}');
  var sum = 0;
  for (final x in b.stash) {
    sum += x;
  }
  print(sum);
  try {
    b.stash.add(1);
    print('stored');
  } on UnsupportedError {
    print('UnsupportedError');
  }
  b.relayWide = [];
  try {
    b.wide.add('s');
    print('stored ${b.wide}');
  } on TypeError {
    print('TypeError ${b.wide}');
  }
}
