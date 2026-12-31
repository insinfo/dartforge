// prod-follows-dart2js: the class of a list is `JSArray` in dart2js, and
// `List` in the text of DDC.
// The runtime type of a list: its text, its equality and the message of a
// failed cast, for each way of making one.
class Box<T> {
  final items = <T>[];
  Type get type => items.runtimeType;
}

Type typeOf<T>() => T;

String text(Object? Function() body) {
  try {
    return '${body()}';
  } catch (e) {
    return '$e';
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
