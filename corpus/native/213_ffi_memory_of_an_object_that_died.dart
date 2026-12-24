// The native side sees the bytes of a struct passed by value and of a list over
// native memory: the Dart object that owns them lives up to the last access.
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

final class Three extends Struct {
  @Int64()
  external int a;
  @Int64()
  external int b;
  @Int64()
  external int c;
}

final class Pair extends Struct {
  @Double()
  external double x;
  @Double()
  external double y;
}

final DynamicLibrary process =
    Platform.isWindows ? DynamicLibrary.open('ucrtbase.dll') : DynamicLibrary.process();
final malloc = process.lookupFunction<Pointer<Void> Function(IntPtr), Pointer<Void> Function(int)>('malloc');
final free = process.lookup<NativeFunction<Void Function(Pointer<Void>)>>('free');
final freeNow = free.asFunction<void Function(Pointer<Void>)>();

Object? sink;

@pragma('vm:never-inline')
void allocate(int i) {
  sink = [i, '$i', i + 0.5];
  sink = Uint8List(24)..fillRange(0, 24, 255);
}

Three three(int i) => Struct.create<Three>()
  ..a = i
  ..b = i + 1
  ..c = i + 2;

Pair pair(int i) => Struct.create<Pair>()
  ..x = i + 0.5
  ..y = i + 0.25;

/// Called from the native side, with the structs of the caller already dead.
Three joined(Three t, Pair p, int k) {
  allocate(k);
  final r = three(t.a + t.b + t.c);
  allocate(k);
  r.b = (p.x * 4).toInt() + (p.y * 4).toInt();
  return r;
}

double summed(Pair p, Three t) {
  allocate(1);
  return p.x + p.y + t.a + t.b + t.c;
}

int structs(int n) {
  final j = Pointer.fromFunction<Three Function(Three, Pair, Int64)>(joined)
      .asFunction<Three Function(Three, Pair, int)>();
  final s = Pointer.fromFunction<Double Function(Pair, Three)>(summed, 0.0)
      .asFunction<double Function(Pair, Three)>();
  var total = 0;
  for (var i = 0; i < n; i++) {
    final r = j(three(i), pair(i), i);
    allocate(i);
    total += r.a + r.b + r.c;
    total += (s(pair(i), three(i)) * 4).toInt();
  }
  return total;
}

int external(int n) {
  final l = malloc(n * 4).cast<Int32>().asTypedList(n, finalizer: free.cast());
  for (var i = 0; i < n; i++) {
    l[i] = i;
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    allocate(i);
    final p = malloc(n * 4).cast<Int32>();
    for (var k = 0; k < n; k++) {
      p[k] = -1;
    }
    freeNow(p.cast());
    s += l[i];
  }
  return s;
}

void main() {
  for (final n in [3, 40]) {
    print('${structs(n)} ${external(n)}');
  }
}
