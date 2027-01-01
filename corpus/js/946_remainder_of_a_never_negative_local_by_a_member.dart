// The remainder of a local that is never negative by a value that is not a local, as the operand of a shift and of another remainder.
int top = -7;
int calls = 0;

int get next {
  calls++;
  return calls.isEven ? -5 : 5;
}

class Table {
  int size;
  num scale = 2.5;
  Table(this.size);

  int slot(List<int> keys) {
    var s = 0;
    for (var i = 0; i < keys.length; i++) {
      s += (i % size) >> 1;
      s += (i % size) % 4;
      s += ((i * 3 + 1) % keys[i]) % 8;
    }
    return s;
  }

  num scaled() {
    num s = 0;
    for (var i = 0; i < 9; i++) {
      s += (i % scale) % 2;
    }
    return s;
  }
}

int byTop() {
  var s = 0;
  for (var i = 0; i < 20; i++) {
    s = s * 3 % 1000 + ((i % top) >> 1) + (i % top) % 4;
  }
  return s;
}

int byGetter() {
  var s = 0;
  for (var i = 0; i < 20; i++) {
    s = s * 3 % 1000 + ((i % next) >> 1) + (i % next) % 3;
  }
  return s;
}

// The value of the remainder is never negative, and neither is its zero.
String zero() {
  var i = 0;
  return '${(i % top) % 4} ${(i % top) >> 1} ${((i % top) % 4).isNegative}';
}

// A local that can be negative keeps the correction.
int negative() {
  var s = 0;
  for (var i = -9; i < 9; i++) {
    s = s * 3 % 1000 + ((i % top) >> 1) + ((i - top) % 4) + i % 4;
  }
  return s;
}

void main() {
  print(Table(5).slot([3, -4, 5, -6, 7, 8]));
  print(Table(-6).slot([-3, 4, -5, 6, -7, 9]));
  print(Table(1).scaled());
  print(byTop());
  print('${byGetter()} $calls');
  print(zero());
  print(negative());
}
