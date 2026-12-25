// The list a loop reads is the one the variable holds in each iteration, also
// when a closure called in the loop puts another list there.
import 'dart:typed_data';

int bytes() {
  var a = Uint8List.fromList([10, 20, 30]);
  var b = Uint8List.fromList([99, 88, 77]);
  void swap() {
    a = b;
  }

  int sum = 0;
  for (var i = 0; i < 3; i++) {
    sum += a[i];
    if (i == 0) swap();
  }
  return sum;
}

double doubles() {
  var a = Float64List.fromList([1, 2, 3, 4]);
  final all = [
    for (var k = 0; k < 4; k++) Float64List.fromList([k * 10, k * 20, k * 30, k * 40]),
  ];
  var next = 0;
  void turn() => a = all[next++];
  double sum = 0;
  for (var i = 0; i < a.length; i++) {
    sum += a[i];
    turn();
  }
  return sum;
}

int shorter() {
  var a = Int32List(8)..fillRange(0, 8, 1);
  void cut() => a = Int32List(4);
  var sum = 0;
  try {
    for (var i = 0; i < 8; i++) {
      sum += a[i];
      if (i == 5) cut();
    }
  } on RangeError {
    sum += 1000;
  }
  return sum;
}

int plain() {
  var a = [1, 2, 3];
  int f(int i) {
    if (i == 1) a = [100, 200, 300];
    return i;
  }

  var sum = 0;
  for (var i = 0; i < a.length; i++) {
    sum += a[f(i)];
  }
  return sum;
}

int pattern() {
  var a = Uint8List.fromList([1, 2, 3]);
  final b = Uint8List.fromList([50, 60, 70]);
  var sum = 0, k = 0;
  for (var i = 0; i < 3; i++) {
    sum += a[i];
    (a, k) = (b, i);
  }
  return sum + k;
}

void main() {
  print(bytes());
  print(doubles());
  print(shorter());
  print(plain());
  print(pattern());
}
