// A deferred library keeps its private symbols, loaded twice (JS62).
import 'later.dart' deferred as later;

Future<void> main() async {
  await later.loadLibrary();
  final first = later.key;
  print('private: ${first == #_x} ${later.matches(#_x)}');
  print('public: ${identical(later.shared, #x)}');
  print('list: ${identical(later.nested, const [#_x])} ${identical(later.nested.single, first)}');
  await later.loadLibrary();
  print('reload: ${identical(first, later.again())} ${later.matches(first)}');
}
