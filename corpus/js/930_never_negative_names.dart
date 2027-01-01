// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// Names that two declarations share: a getter and a local that is never negative, labels, type parameters and lists.
import 'dart:typed_data';

int get n => -5;
int get below => -3;

int labels() {
  var s = 0;
  outer:
  for (var i = 0; i < 3; i++) {
    outer:
    for (var j = 0; j < 3; j++) {
      if (j == 1) continue outer;
      if (j == 2) break outer;
      s += 1;
    }
    s += 10;
    if (i == 1) break outer;
    s += 100;
  }
  return s;
}

int labelBlock() {
  var s = 0;
  done:
  {
    done:
    {
      s += 1;
      if (s > 0) break done;
      s += 10;
    }
    s += 100;
    if (s > 0) break done;
    s += 1000;
  }
  return s;
}

int negative() {
  var s = 0;
  if (s == 0) {
    var n = 3;
    s += n % 4;
  }
  var m = n;
  s += m % 4;
  s += (m >> 1) % 8;
  for (var below = 0; below < 2; below++) {
    s += below % 4;
  }
  final k = below + 1;
  return s + k % 7;
}

double typed(Float64List xs, Float64List ys) {
  var s = 0.0;
  for (var i = 0; i < 4; i++) {
    for (var i = 0; i < 6; i++) {
      s += ys[i];
    }
    {
      final xs = ys;
      s += xs[i + 2];
    }
    s += xs[i];
  }
  return s;
}

class Box<T> {
  String show<T>(T x) => '$T';
  String both() => '$T ${show<String>('a')}';
  T? pick<U>(Object? x) => x is T ? x : null;
  String inner() {
    String f<T>(T v) {
      final g = <T>[v];
      return '${g.runtimeType}';
    }

    return '${f(1)} $T';
  }
}

int consts() {
  const c = 1;
  var s = 0;
  {
    final c = s + 5;
    s += c;
  }
  void f(int c) => s += c * 100;
  f(2);
  switch (1) {
    case c:
      s += 1000;
  }
  {
    const c = 7;
    s += c;
  }
  return s + c;
}

void main() {
  print(labels());
  print(labelBlock());
  print(negative());
  print(typed(Float64List(4), Float64List.fromList([1, 2, 3, 4, 5, 6])) + 0.5);
  final b = Box<int>();
  print('${b.both()} ${b.pick<String>(1)} ${b.pick<String>('a')} ${b.inner()}');
  print(consts());
}
