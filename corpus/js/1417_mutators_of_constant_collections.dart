// ddc-wrong: dartdevc 3.6.2 and 3.14.5 run the code of a collection that can change for seven of these members (UP263); the VM and dart2js throw.
// Each mutator of a constant set or map throws, also when it would change nothing, and
// before it calls a callback.
final log = StringBuffer();

Iterable<T> listed<T>(List<T> elements) sync* {
  log.write('read ');
  yield* elements;
}

bool never(Object? element) {
  log.write('test ');
  return false;
}

int same(int value) {
  log.write('update ');
  return value;
}

int absent() {
  log.write('absent ');
  return 0;
}

void run(String name, void Function() body) {
  log.clear();
  String result;
  try {
    body();
    result = 'nothing';
  } on UnsupportedError {
    result = 'UnsupportedError';
  } on ArgumentError {
    result = 'ArgumentError';
  }
  print('$name: $log$result');
}

void sets(String name, Set<int> set) {
  run('$name add', () => set.add(1));
  run('$name addAll', () => set.addAll(listed([])));
  run('$name remove', () => set.remove(9));
  run('$name removeAll', () => set.removeAll(listed([])));
  run('$name removeAll of others', () => set.removeAll([9]));
  run('$name retainAll', () => set.retainAll(listed([1, 2])));
  run('$name removeWhere', () => set.removeWhere(never));
  run('$name retainWhere', () => set.retainWhere((e) => !never(e)));
  run('$name clear', () => set.clear());
  print('$name $set');
}

void maps(String name, Map<String, int> map) {
  run('$name []=', () => map['a'] = 1);
  run('$name addAll', () => map.addAll({}));
  run('$name addEntries', () => map.addEntries([const MapEntry('a', 1)]));
  run('$name putIfAbsent', () => map.putIfAbsent('a', absent));
  run('$name update', () => map.update('a', same));
  run('$name update of no key', () => map.update('z', same));
  run('$name update or add', () => map.update('z', same, ifAbsent: absent));
  run('$name updateAll', () => map.updateAll((k, v) => same(v)));
  run('$name remove', () => map.remove('z'));
  run('$name removeWhere', () => map.removeWhere((k, v) => never(v)));
  run('$name clear', () => map.clear());
  print('$name $map');
}

void main() {
  sets('empty', const {});
  sets('const', const {1, 2});
  sets('cast', const <num>{1, 2}.cast<int>());
  sets('unmodifiable', Set.unmodifiable({1, 2}));
  maps('empty', const {});
  maps('const', const {'a': 1});
  maps('cast', const <String, num>{'a': 1}.cast<String, int>());
  maps('unmodifiable', Map.unmodifiable({'a': 1}));
  sets('plain', {1, 2});
  maps('plain', {'a': 1});
  Iterable<int> none = const {3};
  if (none is Set<int>) run('promoted', () => none.removeWhere((e) => e == 4));
}
