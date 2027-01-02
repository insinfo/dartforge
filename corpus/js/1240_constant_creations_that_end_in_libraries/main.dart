// The order of the libraries decides which constant that comes back to itself is refused
// (FE109): `cell.dart` comes first, by its `export`, so what the others create with `Cell` is
// already known.
export 'cell.dart';
import 'use.dart';
import 'later.dart' deferred as later;

part 'part.dart';

Future<void> main() async {
  use();
  fromPart();
  await later.loadLibrary();
  later.again();
}
