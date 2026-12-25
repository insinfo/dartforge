// gen.dart FIRST COUNT DIR [--no-fp] [--flat] [--ffi] [--web]: the DartFuzz programs of the seeds FIRST..FIRST+COUNT-1, as DIR/SEED.dart.
// gen.dart --one SEED FILE SMASK EMASK [flags]: minimization mode; prints smask, statements, emask, expressions.
import 'dart:io';
import 'dartfuzz.dart';

void main(List<String> a) {
  final fp = !a.contains('--no-fp'), flat = a.contains('--flat'), ffi = a.contains('--ffi'), web = a.contains('--web');
  final r = [for (final x in a) if (!x.startsWith('--')) x];
  if (a.contains('--one')) {
    final f = File(r[1]).openSync(mode: FileMode.write);
    final d = DartFuzz(int.parse(r[0]), fp, ffi, flat, f, minimize: true, smask: BigInt.parse(r[2]), emask: BigInt.parse(r[3]), web: web)..run();
    f.closeSync();
    print('${d.smask}\n${d.stmtCntr}\n${d.emask}\n${d.exprCntr}');
    return;
  }
  final first = int.parse(r[0]);
  for (var s = first; s < first + int.parse(r[1]); s++) {
    final f = File('${r[2]}/$s.dart').openSync(mode: FileMode.write);
    DartFuzz(s, fp, ffi, flat, f, web: web).run();
    f.closeSync();
  }
}
