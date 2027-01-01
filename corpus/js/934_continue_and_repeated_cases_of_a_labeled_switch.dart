// ddc-wrong: dartdevc 3.6.2 starts a switch that has a case label again at a `continue` of the loop around it (UP128), and goes to an earlier case with the same constant as the labeled one (UP129); the VM is right.
// switch statements with case labels: continue, break, finally, repeated cases
// dart2js 3.6.2 and 3.14.5 crash on the `continue lab` of `finals`, in a `finally` block (UP125); the VM is right.
int turns = 0;

/// Where the official DDC goes round without end: stops it there.
void turn() {
  if (++turns > 1000) throw 'too many turns';
}

const one = 1;
const nan = double.nan;

enum E { a, b, c }

const eb = E.b;

void unlabeled() {
  for (final x in [-2, 1, 5, 7, -2]) {
    switch (x) {
      case -2:
        print('two');
      case 0:
        continue one;
      one:
      case 1:
        print('one');
      case 5:
        turn();
        continue;
      default:
        print('default $x');
    }
    print('after $x');
  }
}

void repeated(int x) {
  switch (x) {
    case 1:
      print('first');
    case 2:
      print('two');
      continue again;
    again:
    case one:
      print('again');
      continue end;
    end:
    case 1:
      print('end');
  }
}

void repeatedString(String x) {
  switch (x) {
    case 'a':
      print('a');
    case '1':
      continue a2;
    a2:
    case 'a':
      print('a2');
  }
}

void enums(E x) {
  switch (x) {
    case E.b:
      print('b');
    case E.a:
      continue other;
    other:
    case eb:
      print('other b');
    case E.c:
      print('c');
  }
}

void doubles(double x) {
  switch (x) {
    case 1.5:
      continue n;
    n:
    case nan:
      print('nan body');
    case 0.0:
      print('zero');
    default:
      print('default');
  }
}

void finals() {
  var i = 0;
  while (i < 6) {
    i++;
    switch (i) {
      case 1:
        try {
          turn();
          continue;
        } finally {
          print('f1');
        }
      case 2:
        try {
          turn();
          continue;
        } finally {
          break;
        }
      case 3:
        try {
          turn();
          continue;
        } finally {
          continue lab;
        }
      lab:
      case 4:
        print('lab $i');
      case 5:
        try {
          try {
            turn();
            continue;
          } finally {
            throw 'x';
          }
        } catch (e) {
          print('caught');
        }
      default:
        print('default');
    }
    print('end $i');
  }
}

void nested() {
  outer:
  for (var i = 0; i < 4; i++) {
    do {
      switch (i) {
        case 0:
          switch ('k') {
            case 'k':
              continue z;
            z:
            case 'z':
              turn();
              if (i == 0) continue;
          }
          print('never');
        case 1:
          for (final y in [1, 2]) {
            if (y == 1) continue;
            print('y$y');
          }
          continue two;
        two:
        case 2:
          switch (i) {
            case 1:
              turn();
              continue;
            case 2:
              continue outer;
          }
        default:
          break;
      }
      print('after $i');
    } while (false);
    print('loop $i');
  }
}

Iterable<int> gen() sync* {
  for (var i = 0; i < 5; i++) {
    switch (i) {
      case 0:
        yield 10;
        turn();
        continue;
      case 1:
        yield 11;
        continue three;
      three:
      case 3:
        yield 33;
        turn();
        continue;
    }
    yield i;
  }
}

Future<void> later() async {
  await for (final i in Stream.fromIterable([0, 1, 2, 3])) {
    switch (i) {
      case 0:
        await null;
        turn();
        continue;
      case 1:
        await null;
        continue l;
      l:
      case 2:
        print('l $i');
        turn();
        if (i == 2) continue;
      default:
        print('d $i');
    }
    print('x $i');
  }
  var j = 0;
  while (j++ < 3) {
    switch (j) {
      case 1:
        try {
          await null;
          turn();
          continue;
        } finally {
          await null;
          print('fin');
        }
      m:
      case 2:
        turn();
        continue;
      case 3:
        continue m;
    }
    print('no');
  }
}

void patterns(Object? x) {
  for (final y in [x, 'end']) {
    switch (y) {
      case int a when a > 3:
        print('big $a');
        turn();
        continue;
      case int _:
        continue s;
      s:
      case String _:
        print('s');
      case null:
        turn();
        continue;
    }
    print('after $y');
  }
}

void main() async {
  unlabeled();
  for (final x in [1, 2, 3]) {
    repeated(x);
  }
  repeatedString('a');
  repeatedString('1');
  E.values.forEach(enums);
  for (final x in [1.5, double.nan, -0.0, 3.0]) {
    doubles(x);
  }
  finals();
  nested();
  print(gen().toList());
  await later();
  patterns(5);
  patterns(1);
  patterns(null);
}
