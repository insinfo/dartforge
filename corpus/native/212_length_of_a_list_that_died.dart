// What is read from an object before it dies is a number: its use after the
// collection that frees the object cannot read the object again.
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

void main() {
  for (final n in [4, 9, 20]) {
    print([typed(n), offset(n), inBytes(n), throughACall(n), core(n)]);
    print([ofText(n), ofClass(n), ofBox(n)]);
  }
}
