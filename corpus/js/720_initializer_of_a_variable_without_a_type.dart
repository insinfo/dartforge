// The context of the initializer of a top-level variable or of a field without
// a written type: until 3.14 it is inferred again against the type it gave
// (`[1]` in `[[1], ['a']]` is a `List<Object>`); from 3.14 on it is inferred
// once, as the one of a local always was.
var map = {
  [1]: 0,
  ['a']: 1,
};
final list = [
  [1],
  ['a'],
];
const constant = [
  [1],
  [true],
];
late var lazy = [
  [1],
  ['a'],
];
late final lazyFinal = [
  [1],
  ['a'],
];
var functions = [
  (int x) => [x],
  (int x) => ['a']
];
var nested = {
  0: {
    1: [1],
  },
  1: {},
};

class K {
  static var map = {
    [1]: 0,
    ['a']: 1,
  };
  final list = [
    [1],
    ['a'],
  ];
  late var lazy = [
    {1},
    {'a'},
  ];
  late final lazyFinal = [
    {1},
    {'a'},
  ];
  static const constant = [
    [1],
    [true],
  ];
  static final once = [
    [1],
    ['a'],
  ];
  static late final lazyStatic = [
    [1],
    ['a'],
  ];
}

extension OnInt on int {
  static var list = [
    [1],
    ['a'],
  ];
}

/// The types that `x` has.
String kinds(Object? x) => [
      if (x is List<int>) 'List<int>',
      if (x is List<String>) 'List<String>',
      if (x is List<bool>) 'List<bool>',
      if (x is Set<int>) 'Set<int>',
      if (x is Set<String>) 'Set<String>',
      if (x is Map<int, List<int>>) 'Map<int, List<int>>',
      if (x is List<int> Function(int)) 'List<int> Function(int)',
      if (x is List<String> Function(int)) 'List<String> Function(int)',
    ].join(' ');

void show(String name, Iterable<Object?> values) {
  print('$name: ${values.map((v) => '(${kinds(v)})').join(' ')}');
}

void main() {
  show('map', map.keys);
  show('list', list);
  show('constant', constant);
  show('top late', lazy);
  show('top late final', lazyFinal);
  show('functions', functions);
  show('nested', nested.values);
  show('static', K.map.keys);
  show('field', K().list);
  show('late', K().lazy);
  show('late final', K().lazyFinal);
  show('static const', K.constant);
  show('static final', K.once);
  show('static late final', K.lazyStatic);
  show('extension', OnInt.list);
  final local = [
    [1],
    ['a'],
  ];
  show('local', local);
  var localVar = [
    [1],
    ['a'],
  ];
  show('local var', localVar);
  const localConst = [
    [1],
    [true],
  ];
  show('local const', localConst);
  late var localLate = [
    [1],
    ['a'],
  ];
  show('local late', localLate);
  late final localLateFinal = [
    [1],
    ['a'],
  ];
  show('local late final', localLateFinal);
  var localMap = {
    [1]: 0,
    ['a']: 1,
  };
  show('local map', localMap.keys);
  try {
    (list.first as dynamic).add('text');
    print('added: ${list.first.length}');
  } on TypeError {
    print('refused: ${list.first.length}');
  }
}
