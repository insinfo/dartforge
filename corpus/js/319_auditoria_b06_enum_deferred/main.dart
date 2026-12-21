// Attacks: eager enum values (219d5614) and proven arrays (577722bb) in a
// deferred library: enum values created when the deferred part loads,
// identity across loads, a final list literal of the deferred library read
// through the prefix, and access before loadLibrary.
import 'b06_lib.dart' deferred as lib;

Future<void> main() async {
  try {
    print(lib.Planet.earth.name);
  } on Error {
    print('not loaded (Error)');
  } on Exception {
    print('not loaded (Exception)');
  }
  await lib.loadLibrary();
  print(lib.Planet.earth.name);
  print(lib.Planet.values.length);
  print(identical(lib.home.p, lib.Planet.earth));
  print(lib.tour());
  lib.visited.add('x');
  print('${lib.visited.length} ${lib.visited.isEmpty} ${lib.visited[1]}');
  await lib.loadLibrary();
  print(identical(lib.first, lib.Planet.mercury));
  final p = lib.home.p;
  if (p == lib.Planet.earth) print('e');
  print(lib.Planet.values.indexOf(p));
}
