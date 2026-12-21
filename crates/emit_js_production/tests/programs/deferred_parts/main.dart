// Deferred imports become part files (`docs/JS-PRODUCAO-TAMANHO.md` §24):
// two prefixes share a library (a part both load), each has its own code,
// a part's class extends a class of the shared part, a part's top-level
// variable is assigned, a canonical constant created by a part is the
// initial file's, and a failed load completes with `DeferredLoadException`.
import 'dart:async';

import 'first.dart' deferred as first;
import 'second.dart' deferred as second;

const List<int> shared = [1, 2, 3];

Future<void> main() async {
  try {
    first.greet('early');
    print('accessed before loading');
  } catch (e) {
    print('before loading: not loaded');
  }
  await first.loadLibrary();
  print(first.greet('world'));
  print(identical(first.constant(), shared));
  print('${first.count()} ${first.count()}');
  print(first.Child(3).describe());
  try {
    await second.loadLibrary();
    print(second.farewell());
    print(second.Other(4).describe());
  } on DeferredLoadException {
    print('second: DeferredLoadException');
  }
  await first.loadLibrary();
  print('again ${first.count()}');
}
