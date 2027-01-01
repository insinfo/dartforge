// The constructor of an error that the runtime throws is Dart code, and near the end
// of the stack it fails itself: the exception of the program is then the
// StackOverflowError. The small functions call only the runtime.
import 'dart:isolate';
import 'dart:typed_data';

@pragma('vm:never-inline')
int shl(int a, int n) => a << n;
@pragma('vm:never-inline')
int shr(int a, int n) => a >> n;
@pragma('vm:never-inline')
int ushr(int a, int n) => a >>> n;
@pragma('vm:never-inline')
List<int> filled(int n) => List<int>.filled(n, 0);
@pragma('vm:never-inline')
List<int?> shorter(List<int?> l, int n) => l..length = n;
@pragma('vm:never-inline')
String times(String s, int n) => s * n;
@pragma('vm:never-inline')
Uint8List view(ByteBuffer b, int n) => Uint8List.view(b, n);
@pragma('vm:never-inline')
Uint8List part(Uint8List b, int n) => Uint8List.sublistView(b, n);
@pragma('vm:never-inline')
List<T> cast<T>(Object o) => o as List<T>;
@pragma('vm:never-inline')
int divide(int a, int n) => a ~/ n;
@pragma('vm:never-inline')
int at(List<int?> l, int n) => l[n]!;
@pragma('vm:never-inline')
T bound<T extends num>(Object o) => o as T;

final text = 'abc';
final lists = <int?>[1, 2, 3];
final bytes = Uint8List(8);

@pragma('vm:never-inline')
void fail(int kind) {
  switch (kind) {
    case 0:
      shl(1, -1);
    case 1:
      shr(1, -1);
    case 2:
      ushr(1, -1);
    case 3:
      filled(-1);
    case 4:
      shorter(lists, -1);
    case 5:
      times('ab', 1 << 60);
    case 6:
      view(bytes.buffer, 100);
    case 7:
      part(bytes, 100);
    case 8:
      cast<String>(lists);
    case 9:
      divide(1, 0);
    case 10:
      at(lists, 9);
    case 11:
      bound<int>('a');
    case 12:
      text.substring(5);
    case 13:
      text.codeUnitAt(9);
    case 14:
      lists.sublist(9);
    case 15:
      lists.fillRange(2, 9, 1);
    case 16:
      <int>[].removeLast();
    case 17:
      String.fromCharCode(-1);
    case 18:
      int.parse('1', radix: 99);
    case 19:
      lists.insert(9, 1);
  }
}

int deepest = 0;
int inside = 0;

// Calls itself until the end of the stack; from the level `from` on, each level makes
// the runtime throw. The frame is smaller than what an error takes, so the first
// level where the stack ends does it at the deepest point, the constructor of the
// error. `inside` says that it was there and not in this function.
@pragma('vm:never-inline')
int deep(int n, int from, int kind) {
  if (n > deepest) deepest = n;
  if (n >= from) attempt(kind);
  return deep(n + 1, from, kind) + 1;
}

@pragma('vm:never-inline')
void attempt(int kind) {
  try {
    fail(kind);
  } on StackOverflowError {
    inside++;
    rethrow;
  } on OutOfMemoryError {
    // The VM does not say the length of a text that does not fit.
  } on Error {
    // What the runtime threw.
  }
}

String end(void Function() f) {
  try {
    f();
    return 'returned';
  } on StackOverflowError {
    return 'StackOverflowError';
  } catch (e) {
    return 'other: ${e.runtimeType}';
  }
}

List<String> all(String where) {
  final out = <String>[];
  void add(String name, void Function() f) => out.add('$where $name: ${end(f)}');
  final ended = <int>{};
  for (var kind = 0; kind < 20; kind++) {
    deepest = inside = 0;
    add('measure', () => deep(0, 1 << 60, kind));
    out.removeLast();
    final from = deepest - 100;
    add('error $kind', () => deep(0, from, kind));
    if (inside == 1) ended.add(kind);
  }
  // Which of the others end in the error depends on the frames of each compiler.
  out.add('$where: the stack ended in most errors: ${ended.length > 15}, in the text: ${ended.contains(5)}');
  return out;
}

void main() async {
  all('main').forEach(print);
  (await Isolate.run(() => all('isolate'))).forEach(print);
  print('end');
}
