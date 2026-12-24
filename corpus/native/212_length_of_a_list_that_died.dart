// What is read from an object before it dies is a number: its use after the
// collection that frees the object cannot read the object again. The same holds
// for what is computed from the number, by arithmetic, a choice or a loop.
import 'dart:math';
import 'dart:typed_data';

class Node {
  final int value;
  final Node? next;
  Node(this.value, this.next);
}

Node? sink;

/// Allocates and never throws: nothing between the read and the use but the
/// collection.
@pragma('vm:never-inline')
void allocate(int i) {
  sink = Node(i, null);
  sink = Node(-1, sink);
  sink = Node(-2, sink);
}

@pragma('vm:never-inline')
int use(int n) {
  allocate(n);
  return n;
}

@pragma('vm:never-inline')
Uint8List bytes(int n) => Uint8List(n)..fillRange(0, n, 9);

@pragma('vm:never-inline')
String text(int n) => 'ab' * n;

@pragma('vm:never-inline')
Object boxed(int n) => n.isOdd ? 'x$n' : n + .25;

@pragma('vm:never-inline')
List<int> ints(int n) => List.filled(n, 3);

@pragma('vm:never-inline')
int typed(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length;
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

@pragma('vm:never-inline')
int offset(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = Uint8List.sublistView(bytes(n + i), 2).offsetInBytes;
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

@pragma('vm:never-inline')
int inBytes(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = Float64List(n + i).lengthInBytes;
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

int lengthOf(Uint8List l) => l.length;

@pragma('vm:never-inline')
int throughACall(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = lengthOf(bytes(n + i));
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

@pragma('vm:never-inline')
int core(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = ints(n + i).length;
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

@pragma('vm:never-inline')
int ofText(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = text(n + i).length;
    allocate(i);
    if (i.isOdd) s += use(k * 3);
  }
  return s;
}

@pragma('vm:never-inline')
int ofClass(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = boxed(i) is String;
    allocate(i);
    if (i % 3 == 1) s += use(k ? 1 : 100);
  }
  return s;
}

@pragma('vm:never-inline')
double ofBox(int n) {
  var s = 0.0;
  for (var i = 0; i < n; i += 2) {
    final k = boxed(i) as double;
    allocate(i);
    if (i % 4 == 0) s += use((k * 4).toInt());
  }
  return s;
}

@pragma('vm:never-inline')
int divided(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length ~/ 3;
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int remainder(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length % 7;
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int shifted(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length >> 1;
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int shiftedBy(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length << (i & 3);
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int least(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = min(bytes(n + i).length, 7);
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int greatest(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = max(bytes(n + i).length, 7);
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int distance(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = (bytes(n + i).length - 1000).abs();
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
double asDouble(int n) {
  var s = 0.0;
  for (var i = 0; i < n; i++) {
    final k = bytes(n + i).length.toDouble();
    allocate(i);
    if (i.isOdd) s += use(i) * k;
  }
  return s;
}

@pragma('vm:never-inline')
int throughADouble(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = (bytes(n + i).length.toDouble() * 1.5).toInt();
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int emptiness(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(i % 4 == 1 ? 0 : n).isEmpty;
    allocate(i);
    s += use(k ? 1 : 100);
  }
  return s;
}

@pragma('vm:never-inline')
int within(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final l = bytes(n + i);
    final k = l.length > 3 && l.length < n + 5;
    allocate(i);
    if (i.isOdd) s += use(k ? 1 : 100);
  }
  return s;
}

@pragma('vm:never-inline')
int chosen(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = bytes(i % 4 == 1 ? 0 : n).length == 0 ? 7 : 11;
    allocate(i);
    s += use(k);
  }
  return s;
}

int kind(Uint8List l) {
  if (l.length == 0) return 1;
  return 2;
}

@pragma('vm:never-inline')
int returned(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final k = kind(bytes(i % 4 == 1 ? 0 : n));
    allocate(i);
    s += use(k);
  }
  return s;
}

@pragma('vm:never-inline')
int counted(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final l = bytes(n + i);
    var k = 0;
    while (k < l.length) {
      k++;
    }
    allocate(i);
    s += use(k);
  }
  return s;
}

/// The two arms do the same before they differ.
@pragma('vm:never-inline')
int common(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final int k;
    if (bytes(i % 4 == 1 ? 0 : n).length == 0) {
      allocate(i);
      k = 7;
    } else {
      allocate(i);
      k = 11;
    }
    s += k * (i + 1);
  }
  return s;
}

@pragma('vm:never-inline')
int commonReturn(int n) {
  if (bytes(n).length == 9) {
    allocate(n);
    return 1;
  }
  allocate(n);
  return 2;
}

void main() {
  for (final n in [4, 9, 20]) {
    print([typed(n), offset(n), inBytes(n), throughACall(n), core(n)]);
    print([ofText(n), ofClass(n), ofBox(n)]);
    print([divided(n), remainder(n), shifted(n), shiftedBy(n)]);
    print([least(n), greatest(n), distance(n)]);
    print([asDouble(n), throughADouble(n)]);
    print([emptiness(n), within(n), chosen(n), returned(n), counted(n)]);
    print([common(n), commonReturn(n)]);
  }
}
