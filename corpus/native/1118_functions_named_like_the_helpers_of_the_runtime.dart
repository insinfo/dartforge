// The functions of a program may have the names of the SDK functions that the runtime calls
// (to make an error, or the tables of a copied map).
import 'dart:isolate';

Object _dartforgeTypeError(String message) => 'mine';
Object _dartforgeRangeError(Object? a, Object? b, Object? c) => 'mine';
Object _dartforgeUnsupportedError(String message) => 'mine';
Object _dartforgeStackOverflowError() => 'mine';
int _dartforgeRebuildCopiedIndex(Object table) => throw 'mine';
void _rehashObjects(List objects) => throw 'mine';

class Key {
  const Key();
}

String caught(void Function() f) {
  try {
    f();
  } on TypeError {
    return 'TypeError';
  } on RangeError {
    return 'RangeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on StackOverflowError {
    return 'StackOverflowError';
  } catch (e) {
    return 'other: $e';
  }
  return 'nothing';
}

int deep(int n) => n + deep(n + 1) + 1;

Future<void> main(List<String> args) async {
  final Object text = args.isEmpty ? 'text' : 1;
  final list = [1, 2, if (args.isNotEmpty) 3];
  print(caught(() => print(text as int)));
  print(caught(() => print(list[args.length + 5])));
  print(caught(() => List<int>.unmodifiable(list).add(1)));
  print(caught(() => print(deep(0))));

  final key = Key();
  final port = ReceivePort();
  port.sendPort.send([key, {key: 1}, Expando<int>()..[key] = 2]);
  final [k as Key, map as Map, expando as Expando] = await port.first as List;
  print('${map[k]} ${expando[k]}');

  print([
    _dartforgeTypeError(''),
    _dartforgeRangeError(1, 2, 3),
    _dartforgeUnsupportedError(''),
    _dartforgeStackOverflowError(),
    caught(() => _dartforgeRebuildCopiedIndex(map)),
    caught(() => _rehashObjects([])),
  ]);
}
