// A number read from a list, or what is computed from it, that goes to a
// variable which stays in memory: a SIMD value, or a variable around a `try`.
// The list dies, or is another one in the next turn, and the variable is used
// after the collection.
import 'dart:typed_data';

class Node {
  final int value;
  final Node? next;
  Node(this.value, this.next);
}

Node? sink;

@pragma('vm:never-inline')
void allocate(int i) {
  sink = Node(i, null);
  sink = Node(-1, sink);
  sink = Node(-2, sink);
}

@pragma('vm:never-inline')
Float32x4List lanes(int n) {
  final l = Float32x4List(n);
  for (var i = 0; i < n; i++) {
    l[i] = Float32x4(i + 1.0, i + 2.0, 0.5, -1.0);
  }
  return l;
}

@pragma('vm:never-inline')
Uint8List bytes(int n) => Uint8List(n)..fillRange(0, n, 3);

int sum(Float32x4 v) => ((v.x + v.y + v.z + v.w) * 4).toInt();

/// The bounds are not proved before the loop: `b` is shorter.
@pragma('vm:never-inline')
int shorter(Float32x4List a, Float32x4List b) {
  var s = Float32x4.zero();
  for (var i = 0; i < a.length; i++) {
    if (i == b.length) break;
    s += a[i] * b[i];
  }
  allocate(1);
  return sum(s);
}

/// The same, and each turn allocates.
@pragma('vm:never-inline')
int shorterAllocating(int n) {
  final a = lanes(n), b = lanes(n ~/ 2);
  var s = Float32x4.zero();
  for (var i = 0; i < a.length; i++) {
    if (i >= b.length) break;
    s += a[i] * b[i];
    allocate(i);
  }
  allocate(n);
  allocate(n);
  return sum(s);
}

/// The length itself goes to the variable, and the list is dead.
@pragma('vm:never-inline')
int lengthInLanes(int n) {
  var total = 0;
  for (var i = 0; i < n; i++) {
    var s = Float32x4.splat(bytes(n + i).length.toDouble());
    allocate(i);
    if (i.isOdd) s = s + Float32x4.splat(bytes(i).length * 2.0);
    allocate(i);
    total += sum(s);
  }
  return total;
}

/// The length chooses the value of the variable.
@pragma('vm:never-inline')
int chosen(int n) {
  var total = 0;
  for (var i = 0; i < n; i++) {
    var s = Int32x4(1, 2, 3, 4);
    if (bytes(i).length % 3 == 0) s = Int32x4(5, 6, 7, 8);
    allocate(i);
    total += s.x * 10 + s.w;
  }
  return total;
}

/// The list changes in the middle: the variable has the length of the last one.
@pragma('vm:never-inline')
int changed(int n) {
  var l = bytes(n);
  var before = Float32x4.zero();
  var total = 0;
  for (var i = 0; i < l.length && i < 3 * n; i++) {
    total += sum(before) + l[i];
    before = Float32x4.splat(l.length.toDouble());
    if (i % 5 == 2) l = bytes(l.length + 1);
    allocate(i);
  }
  return total + sum(before);
}

@pragma('vm:never-inline')
int risky(int i) {
  allocate(i);
  if (i % 4 == 1) throw StateError('$i');
  return i;
}

/// `try` in the loop: what was written before the exception is read after it.
@pragma('vm:never-inline')
int caught(int n) {
  var l = bytes(n);
  var last = 0, total = 0;
  var s = Float32x4.zero();
  for (var i = 0; i < l.length; i++) {
    try {
      last = l.length;
      s = s + Float32x4.splat(last * 1.0);
      total += risky(i);
      last = l[i] * 7;
      if (i % 8 == 3 && l.length < 2 * n) l = bytes(l.length + 2);
    } on StateError {
      allocate(i);
      total += last * 1000;
      l = bytes(l.length);
      if (i == n) continue;
      last = l.length ~/ 2;
    } finally {
      allocate(i);
      total += last;
    }
  }
  allocate(n);
  return total + last + sum(s);
}

/// The loop is left by the exception, with the bounds not proved.
@pragma('vm:never-inline')
int outOfRange(int n) {
  final a = lanes(n), b = lanes(n - 3);
  var s = Float32x4.zero();
  var at = -1;
  try {
    for (var i = 0; i < a.length; i++) {
      at = b.length - i;
      s += a[i] * b[i];
    }
  } on RangeError {
    allocate(n);
    allocate(n);
    return at * 100000 + sum(s);
  }
  return -1;
}

/// The same with a list of another class in the variable.
@pragma('vm:never-inline')
int doubles(int n) {
  var l = Float64List(n);
  var s = Float64x2.zero();
  for (var i = 0; i < l.length; i++) {
    s = s + Float64x2(l[i] + l.length, 1.0);
    if (i.isEven) l = Float64List(l.length)..[i] = 2.0;
  }
  allocate(n);
  return (s.x * 2 + s.y).toInt();
}

void main() {
  for (final n in [8, 33, 200]) {
    print(shorter(lanes(n), lanes(n ~/ 3)));
    print(shorterAllocating(n));
    print(lengthInLanes(n));
    print(chosen(n));
    print(changed(n));
    print(caught(n));
    print(outOfRange(n));
    print(doubles(n));
  }
}
