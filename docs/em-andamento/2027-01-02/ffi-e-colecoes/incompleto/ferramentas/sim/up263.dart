String t(void Function() f) { try { f(); return 'ok'; } on UnsupportedError { return 'Unsupported'; } catch (e) { return '${e.runtimeType}'; } }
void main() {
  print(t(() => const {1, 2}.removeWhere((e) => false)));
  print(t(() => const {1, 2}.removeAll([])));
  print(t(() => const {'a': 1}.updateAll((k, v) { print('called'); return v; })));
  print(t(() => const {'a': 1}.update('b', (v) => v, ifAbsent: () { print('called'); return 0; })));
  print(t(() => const {'a': 1}.update('b', (v) => v)));
  print(t(() => <int>[].first = 1));
}
