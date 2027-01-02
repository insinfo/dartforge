import 'late.dart' deferred as later;
import 'shared.dart';

Future<void> main() async {
  await later.loadLibrary();
  later.run();
}
