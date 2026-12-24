// The last use of a list is the loop that reads it: the list has to live up to
// the last access, whatever the body allocates, throws or awaits.
import 'dart:typed_data';

Object? sink;

@pragma('vm:never-inline')
void allocate(int i) => sink = [i, '$i', i + 0.5];

double doubles(int n) {
  final l = Float64List(n);
  for (var i = 0; i < n; i++) {
    l[i] = i + 1.0;
  }
  var s = 0.0;
  for (var i = 0; i < n; i++) {
    allocate(i);
    s += l[i];
  }
  return s;
}

int bytes(int n) {
  final l = Uint8List(n);
  for (var i = 0; i < l.length; i++) {
    allocate(i);
    l[i] = i;
  }
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    final v = l[i];
    allocate(v);
    s += v;
  }
  return s;
}

double view(int n) {
  final l = Float32List.sublistView(Float32List(n)..fillRange(0, n, 2), 1);
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    allocate(i);
    s += l[i];
  }
  return s;
}

int writes(int n) {
  final from = Int32List(n), to = Int64List(n);
  for (var i = 0; i < n; i++) {
    from[i] = i;
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    to[i] += from[i] * 2;
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    s += to[i];
  }
  return s;
}

String vectors(int n) {
  final a = Float32x4List(n), b = Int32x4List(n), c = Float64x2List(n);
  for (var i = 0; i < n; i++) {
    a[i] = Float32x4.splat(i + 1.0);
    b[i] = Int32x4(i, 1, 2, 3);
    c[i] = Float64x2.splat(i + 1.0);
  }
  var x = Float32x4.zero(), y = Int32x4(0, 0, 0, 0), z = Float64x2.zero();
  for (var i = 0; i < n; i++) {
    allocate(i);
    x += a[i];
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    y += b[i];
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    z += c[i];
  }
  return '$x $y $z';
}

void printed() {
  final l = Float64List(4);
  for (var i = 0; i < 4; i++) {
    l[i] = i + 1.0;
  }
  for (var i = 0; i < 4; i++) {
    final v = l[i];
    print(v);
  }
}

double coreList(int n) {
  final l = <double>[for (var i = 0; i < n; i++) i + 1.0];
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

int coreInts(int n) {
  final l = [for (var i = 0; i < n; i++) i];
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    allocate(i);
    s += l[i];
  }
  return s;
}

int texts(int n) {
  final l = [for (var i = 0; i < n; i++) '<$i>'];
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    allocate(i);
    s += l[i].length;
  }
  return s;
}

int codeUnits(int n) {
  final t = 'abc$n' * n;
  var s = 0;
  for (var i = 0; i < t.length; i++) {
    allocate(i);
    s += t.codeUnitAt(i);
  }
  final units = ('xyz$n' * n).codeUnits;
  for (var i = 0; i < units.length; i++) {
    allocate(i);
    s += units[i];
  }
  return s;
}

int byteData(int n) {
  final d = ByteData(n * 4);
  for (var i = 0; i < n; i++) {
    allocate(i);
    d.setInt32(i * 4, i - 5);
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    allocate(i);
    s += d.getInt32(i * 4);
  }
  return s;
}

int everySize(int n) {
  final a = Int8List(n), b = Int16List(n), c = Uint16List(n), d = Uint32List(n);
  final e = Uint64List(n), f = Uint8ClampedList(n);
  for (var i = 0; i < n; i++) {
    a[i] = b[i] = c[i] = d[i] = e[i] = f[i] = i;
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    allocate(i);
    s += a[i] + b[i];
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    s += c[i] + d[i];
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    s += e[i] + f[i];
  }
  return s;
}

@pragma('vm:never-inline')
void complain(int i) {
  allocate(i);
  if (i % 3 == 0) throw StateError('$i');
}

/// The body throws and the loop goes on, or ends by the exception.
int throwing(int n) {
  final l = Int64List(n);
  for (var i = 0; i < n; i++) {
    l[i] = i;
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    try {
      complain(i);
      s += l[i];
    } on StateError catch (e) {
      s += l[i] * 2 + e.message.length;
    }
  }
  final m = Float64List(n)..fillRange(0, n, 1.5);
  var t = 0.0;
  try {
    for (var i = 1; i < n; i++) {
      complain(i);
      t += m[i];
    }
  } on StateError {
    t += 100;
  }
  return s + t.toInt();
}

Future<int> awaiting(int n) async {
  final l = Int32List(n);
  for (var i = 0; i < n; i++) {
    l[i] = i;
  }
  var s = 0;
  for (var i = 0; i < n; i++) {
    await null;
    allocate(i);
    s += l[i];
  }
  return s;
}

Iterable<int> yielding(int n) sync* {
  final l = Int32List(n);
  for (var i = 0; i < n; i++) {
    l[i] = i;
  }
  for (var i = 0; i < n; i++) {
    allocate(i);
    yield l[i];
  }
}

Future<void> main() async {
  for (final n in [7, 3000]) {
    print('${doubles(n)} ${bytes(n)} ${view(n)} ${writes(n)} ${coreList(n)}');
    print(vectors(n));
    print('${coreInts(n)} ${texts(n)} ${byteData(n)} ${everySize(n)}');
    print('${throwing(n)} ${await awaiting(n)} ${yielding(n).fold(0, (a, b) => a + b)}');
  }
  print(codeUnits(7));
  printed();
}
