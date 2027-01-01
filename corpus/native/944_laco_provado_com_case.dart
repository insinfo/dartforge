// A loop over a list whose body has an `if` with a `case`: the getters and operators of the pattern and the `when` change the list, the variable of the list or the counter.
import 'dart:typed_data';

List<int> shared = [];

bool shrink(int v) {
  if (v == 3) {
    shared.clear();
    shared.add(7);
  }
  return true;
}

bool grow(int v) {
  if (shared.length < 130) shared.addAll([for (var i = 0; i < 40; i++) 1000]);
  return v.isEven;
}

extension on int {
  int get drop {
    shrink(this);
    return this;
  }
}

class Limit {
  final int v;
  const Limit(this.v);
  @override
  bool operator ==(Object other) => other is int && shrink(other) && other == v;
  @override
  int get hashCode => v;
}

class Box {
  final int v;
  Box(this.v);
  int get value {
    shrink(v);
    return v;
  }
}

int guard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 0 when shrink(v)) {
      s += 1;
    }
    s += xs[i];
  }
  return s;
}

int guardInElse(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v < 0) {
      s -= v;
    } else if (v case int n when !shrink(n)) {
      s += n;
    } else {
      s += xs[i];
    }
  }
  return s;
}

int guardGrows(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 0 when grow(v)) s += 1;
    s += xs[i];
  }
  return s;
}

int getter(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case int(drop: > 0)) {
      s += 1;
    }
    s += xs[i];
  }
  return s;
}

int getterOfObject(List<int> xs) {
  var s = 0;
  final b = Box(3);
  for (var i = 0; i < xs.length; i++) {
    if (b case Box(value: final n)) {
      s += n;
    }
    s += xs[i];
  }
  return s;
}

int constant(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final Object v = xs[i];
    if (v case const Limit(50)) s += 1;
    s += xs[i];
  }
  return s;
}

int counterInGuard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 0 when (i += 2) > 0) {
      s += i;
    }
    s += v;
  }
  return s;
}

int counterPastTheEnd(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case 60 when (i = 500) > 0) {
      s += 1;
    }
    s += xs[i];
  }
  return s;
}

int listInGuard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case 5 when (xs = [1, 2, 3]).length == 3) {
      s += 10000;
    }
    s += v;
  }
  return s;
}

int listInGuardThenRead(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i case 5 when (xs = [1, 2, 3]).isNotEmpty) {
      s += 10000;
    }
    s += xs[i];
  }
  return s;
}

int typedInGuard(List<int> xs) {
  var t = Int32List.fromList(xs);
  var s = 0;
  for (var i = 0; i < t.length; i++) {
    if (i case 5 when (t = Int32List(2)).length == 2) {
      s += 10000;
    }
    s += t[i];
  }
  return s;
}

int typedCounter(List<int> xs) {
  final t = Int32List.fromList(xs);
  var s = 0;
  for (var i = 0; i < t.length; i++) {
    if (i case 5 when (i = 1000) > 0) {
      s += 1;
    }
    s += t[i];
  }
  return s;
}

// A `case` that runs no code of the program.
int plain(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 10 && < 20 when i.isEven) {
      s += v;
    } else {
      s -= xs[i];
    }
  }
  return s;
}

void run(String name, int Function(List<int>) f) {
  shared = [for (var i = 1; i <= 100; i++) i];
  try {
    print('$name ${f(shared)} ${shared.length}');
  } on RangeError {
    print('$name RangeError ${shared.length}');
  }
}

void main() {
  run('guard', guard);
  run('guardInElse', guardInElse);
  run('guardGrows', guardGrows);
  run('getter', getter);
  run('getterOfObject', getterOfObject);
  run('constant', constant);
  run('counterInGuard', counterInGuard);
  run('counterPastTheEnd', counterPastTheEnd);
  run('listInGuard', listInGuard);
  run('listInGuardThenRead', listInGuardThenRead);
  run('typedInGuard', typedInGuard);
  run('typedCounter', typedCounter);
  run('plain', plain);
}
