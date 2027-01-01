// The operators of bits of an `int` take an `int`: another value of type
// `dynamic`, also one that the compiler knows, fails with a `TypeError` after
// both sides are evaluated.
int calls = 0;

T noted<T>(T value) {
  calls++;
  return value;
}

void attempt(String what, Object? Function() body) {
  try {
    print('$what ${body()}');
  } on TypeError {
    print('$what TypeError');
  }
}

void main() {
  var x = 7;
  const half = 1.5;
  attempt('&', () => x & (1.5 as dynamic));
  attempt('|', () => x | (half as dynamic));
  attempt('^', () => noted(x) ^ (noted(2.5) as dynamic));
  attempt('<<', () => 1 << (2.0 as dynamic));
  attempt('>>', () => x >> (half as dynamic));
  attempt('>>>', () => x >>> (half as dynamic));
  attempt('copy', () {
    final d = calls + 0.5;
    dynamic e = d;
    return x & e;
  });
  attempt('&=', () {
    var y = 7;
    try {
      y &= (1.5 as dynamic);
    } finally {
      print('y $y');
    }
    return y;
  });
  attempt('bool', () => x | (true as dynamic));
  attempt('null', () => x & (null as dynamic));
  attempt('text', () => x ^ ('a' as dynamic));
  attempt('int', () => x ^ (2 as dynamic));
  attempt('+', () => x + (1.5 as dynamic));
  attempt('<', () => x < (1.5 as dynamic));
  print(calls);
}
