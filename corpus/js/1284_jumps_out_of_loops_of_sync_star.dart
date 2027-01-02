// Jumps with a label out of a loop that computes, in a `sync*`: to the loop around it
// that yields in every turn, to a block, to a loop further out, and through a `finally`
// that still writes the variables.
Iterable<int> leaves(int n) sync* {
  var h = 7;
  turn:
  while (true) {
    for (var k = 0; k < 9; k++) {
      h += k;
      if (h > n) break turn;
    }
    yield h;
  }
  yield -h;
}

Iterable<int> leavesThroughFinally(int n) sync* {
  var h = 7, turns = 0;
  turn:
  while (true) {
    for (var k = 0; k < 9; k++) {
      try {
        h += k;
        if (h > n) break turn;
      } finally {
        h += 1;
        turns++;
      }
    }
    yield h;
  }
  yield -h;
  yield turns;
}

Iterable<Object> block(int n) sync* {
  var h = 7;
  for (var i = 0; i < 3; i++) {
    part:
    {
      for (var k = 0; k < 9; k++) {
        h += k * i;
        if (h > n) break part;
      }
      yield h;
    }
    h -= 3;
  }
  part:
  {
    for (var k = 0; k < 9; k++) {
      h += k;
      if (h > n) break part;
    }
    yield 'end $h';
  }
  yield h;
}

Iterable<Object> blockThroughFinally(int n) sync* {
  var h = 7;
  part:
  {
    for (var k = 0; k < 9; k++) {
      try {
        if (h + k > n) break part;
      } finally {
        h += k;
      }
    }
    yield 'end $h';
  }
  yield h;
}

Iterable<Object> outer(int n) sync* {
  var h = 1, steps = 0;
  first:
  for (var i = 0; i < 4; i++) {
    second:
    do {
      for (var k = 0; k < 5; k++) {
        steps++;
        h = h * 3 + k;
        if (h % 7 == n) continue first;
        if (h % 11 == n) break first;
        if (h % 5 == n) continue second;
        if (h % 13 == n) break second;
        try {
          if (h % 17 == n) break first;
          if (h % 19 == n) continue first;
        } finally {
          h += i;
        }
      }
      yield 'second $h';
    } while ((h %= 1000) < 600);
    yield 'first $h $i';
  }
  yield steps;
}

Iterable<int> returns(int n) sync* {
  var h = 0;
  try {
    while (true) {
      for (var k = 0; k < 9; k++) {
        h += k;
        if (h > n) return;
      }
      yield h;
    }
  } finally {
    print('returned $h');
  }
}

void main() {
  for (final n in [0, 50, 200]) {
    print(leaves(n).toList());
    print(leavesThroughFinally(n).toList());
    print(block(n).toList());
    print(blockThroughFinally(n).toList());
    print(returns(n).toList());
  }
  for (var n = 0; n < 7; n++) {
    print(outer(n).toList());
  }
  final twice = leavesThroughFinally(100);
  print([twice.first, twice.length, twice.last]);
}
