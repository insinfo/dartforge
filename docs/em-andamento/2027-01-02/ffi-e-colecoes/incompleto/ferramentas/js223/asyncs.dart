Stream<int> n() async* { for (var i = 0; i < 3; i++) yield i; }
Future<void> main() async { final m = <String, int>{}; await for (final i in n()) m['$i'] = i; print(m.entries.map((e) => '${e.key}=${e.value}').join(' ')); print({1, 2}.union({3})); }
