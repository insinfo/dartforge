// diverge-ddc: the text of a failed cast is another one, and so is that of a list in dart2js.
// prod-follows-dart2js: the class of a list is `JSArray` there, which is not `List`.
// The runtime type of a list: its text, its equality and the message of a
// failed cast, for each way of making one.
import 'dart:collection';
import 'dart:typed_data';

class Box<T> {
  final items = <T>[];
  Type get type => items.runtimeType;
}

Type typeOf<T>() => T;

String text(Object? Function() body) {
  try {
    return '${body()}';
  } catch (e) {
    // From the class of the value: the text before it changes in later versions.
    return '$e'.substring('$e'.indexOf("type '"));
  }
}

void main() {
  final lists = <String, List<Object?>>{
    'literal': <int>[1],
    'empty': <int>[],
    'const': const <String>['a'],
    'const empty': const <num>[],
    'filled': List<double>.filled(2, 0.5),
    'growable': List<int>.filled(2, 1, growable: true),
    'generate': List<String>.generate(2, (i) => '$i'),
    'of': List<num>.of([1, 2]),
    'unmodifiable': List<int>.unmodifiable([1]),
    'toList': {1, 2}.map((x) => '$x').toList(growable: false),
    'split': 'a b'.split(' '),
    'nested': <List<int>>[
      [1],
    ],
    'nullable': <int?>[null],
    'records': <(int, String)>[(1, 'a')],
    'functions': <String Function(int)>[(int x) => '$x'],
    'box': Box<Map<String, int>>().items,
  };
  lists.forEach((name, list) {
    final Object value = list;
    print('$name: ${list.runtimeType} ${value.runtimeType}');
    print('  ${text(() => value as Map)}');
    print('  ${text(() => value as Comparable<Object?>)}');
    print('  ${list.runtimeType == list.toList().runtimeType}');
  });
  // The class of a value beside the type that the program writes.
  final others = <String, (List<int>, Type)>{
    'growable': (<int>[1], List<int>),
    'fixed': (List<int>.filled(1, 1), List<int>),
    'const': (const <int>[1], List<int>),
    'unmodifiable': (List<int>.unmodifiable([1]), List<int>),
    'cast': (<num>[1].cast<int>(), List<int>),
    'view': (UnmodifiableListView<int>([1]), UnmodifiableListView<int>),
    'Uint8List': (Uint8List(1), Uint8List),
    'Uint8List view': (Uint8List(2).sublist(1), Uint8List),
    'Int32List': (Int32List(1), Int32List),
  };
  others.forEach((name, pair) {
    final (list, type) = pair;
    final Object value = list;
    print('$name: ${value.runtimeType} $type ${value.runtimeType == type}');
    print(
        '  ${value.runtimeType == List<int>} ${value is List<int>} ${value is List<String>} ${value is List<num>} ${value is Uint8List}');
    print(
        '  ${text(() => (value as List<int>).length)} ${text(() => value as List<String>)}');
    print('  ${{List<int>: 'type', value.runtimeType: 'class'}} ${{
      value.runtimeType: 'class'
    }[List<int>]}');
  });
  print([1].runtimeType == List<int>);
  print(<int>[].runtimeType == <int>[1].runtimeType);
  print(<int>[].runtimeType == <num>[].runtimeType);
  print(<int>[].runtimeType == List<int>);
  print(<int>[].runtimeType == typeOf<List<int>>());
  print(List<int>);
  print(typeOf<List<int>>());
  print({
    <int>[].runtimeType,
    <int>[1].runtimeType,
    <String>[].runtimeType
  });
  print(Box<int>().type);
  print(Box<String>().type == Box<String>().items.runtimeType);
  print((<int>[1], 'a').runtimeType);
  print([1].map((x) => x).runtimeType == [2].map((x) => x).runtimeType);
  print(switch (<int>[].runtimeType) {
    const (List<int>) => 'List<int>',
    _ => 'another',
  });
}
