// An object that never leaves a loop starts with every field null (or its
// initializer) in each iteration, not with the values of the previous one.
class Box {
  String? s;
  int n = 0;
  double? d;
  Box(bool set) {
    if (set) {
      s = 'hi';
      n = 7;
      d = 1.5;
    }
  }
}

class Pair {
  Object? a, b;
  late int c;
}

int lateRead(int i) {
  var r = 0;
  for (var k = 0; k < 3; k++) {
    final p = Pair();
    if (k == i) p.c = 5;
    try {
      r += p.c;
    } catch (e) {
      r += 100;
    }
  }
  return r;
}

void main() {
  for (var i = 0; i < 3; i++) {
    var b = Box(i == 0);
    print('${b.s} ${b.n} ${b.d}');
  }
  var i = 0;
  while (i < 4) {
    final p = Pair();
    if (i.isEven) {
      p.a = 'a$i';
    } else {
      p.b = [i];
    }
    print('${p.a} ${p.b}');
    i++;
  }
  print(lateRead(1));
}
