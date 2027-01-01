// `x op= n` with an `int` `x`: the operators of arithmetic take a `num`, and what is
// written may be of another type than what was read.
class Box {
  int v = 9;
  static int s = 9;
}

int top = 9;

String run(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  }
}

void main() {
  num n = 2.5, whole = 4, zero = 0.0;
  dynamic loose = 2.5;
  double d = 2.5;
  Object? nan = double.nan;
  print(run(() {
    int x = 9;
    x ~/= n;
    return x;
  }));
  print(run(() {
    int x = 9;
    x ~/= whole;
    return x;
  }));
  print(run(() {
    int x = 9;
    x ~/= d;
    return x;
  }));
  print(run(() {
    int x = 9;
    x ~/= loose;
    return x;
  }));
  print(run(() {
    int x = 9;
    x ~/= zero;
    return x;
  }));
  print(run(() {
    int x = 9;
    x ~/= nan as num;
    return x;
  }));
  print(run(() {
    final b = Box();
    b.v ~/= n;
    return b.v;
  }));
  print(run(() {
    Box.s ~/= n;
    top ~/= n;
    return Box.s + top;
  }));
  print(run(() {
    final l = [9];
    l[0] ~/= n;
    return l;
  }));
  print(run(() {
    int x = 9;
    return [x ~/ n, x ~/ d, x ~/ whole, (x as num) ~/ n];
  }));
  print(run(() {
    num x = 9;
    x ~/= n;
    num y = 9.5;
    y ~/= whole;
    num z = 9;
    z -= n;
    return [x, y, z];
  }));
  print(run(() {
    int? x = 9;
    x ~/= n;
    return x;
  }));
  print(run(() {
    dynamic x = 9;
    x ~/= n;
    return x;
  }));
  uneven();
}

class Uneven {
  int held = 9;
  num written = 0;
  int get v => held;
  set v(num x) => written = x;
  int operator [](int i) => held;
  void operator []=(int i, num x) => written = x;
}

num generic<T extends num>(Uneven b, T t) {
  b.v += t;
  return b.written;
}

int ints<T extends int>(int x, T t) {
  x += t;
  x ~/= t;
  x <<= t;
  return x;
}

int bits(int x, dynamic d) {
  x &= d;
  x |= d;
  x ^= d;
  x <<= d;
  x >>= d;
  x >>>= d;
  return x;
}

int nullable(int x, int? n) {
  if (n != null) {
    x += n;
    x *= n;
    x ~/= n;
    x %= n;
  }
  return x;
}

void uneven() {
  num n = 2.5, i = 2, big = 9007199254740993;
  final b = Uneven();
  final out = <num>[];
  b.v += n;
  out.add(b.written);
  b.v -= n;
  out.add(b.written);
  b.v *= n;
  out.add(b.written);
  b.v %= n;
  out.add(b.written);
  b.v ~/= n;
  out.add(b.written);
  b.v /= n;
  out.add(b.written);
  b.v += i;
  out.add(b.written);
  b.v += big;
  out.add(b.written);
  b[0] += n;
  out.add(b.written);
  b[0] %= i;
  out.add(b.written);
  out.add(generic(b, 0.5));
  out.add(generic<num>(b, 7));
  print(out);
  print([ints(5, 2), bits(5, 3), nullable(7, 3), nullable(7, null)]);
  try {
    print(bits(5, 1.5));
  } on TypeError {
    print('TypeError');
  }
  num x = 9;
  if (x is int) {
    x += n;
  }
  print(x);
}
