import 'made.dart' as made;
import 'nested.dart' deferred as nested;

// A part that loads another one.
Future<List<Object?>> run() async {
  final plain = made.Plain();
  await nested.loadLibrary();
  return [plain.method(), nested.run(plain), nested.Inner(4).text()];
}
