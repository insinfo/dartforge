// A file of the `lib/` of a package that a file outside it imports by its path is a library, and the one of its
// `package:` URI is another: each has its own classes, constants, variables and parts.
import 'package:pk/src/helper.dart' as helper;
import 'package:pk/src/root.dart' as root;
import 'package:pk/state.dart' as a;
import 'package:pk/user.dart' as ua;

import 'pk/lib/src/helper.dart' as helper2 show calls;
import 'pk/lib/state.dart' as b;
import 'pk/lib/user.dart' as ub;

void check(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError {
    print('$name: TypeError');
  } catch (e) {
    print('$name: ${e is NoSuchMethodError ? 'NoSuchMethodError' : e}');
  }
}

void main() {
  a.count++;
  check('variables', () => [a.count, b.count, ua.count, ub.count]);
  check('through a library beside it', () => [ua.bumpHere(), a.count, ub.bumpHere(), b.count]);
  check('initializers', () => [a.first, a.log, b.log, b.first, b.log]);
  check('parts', () => [a.WithPart().name, a.WithPart().name, b.WithPart().name, a.partCalls, b.partCalls]);
  check('imports of the library', () => [a.helperCount(), a.helperCount(), b.helperCount(), helper.calls]);
  check('its own import', () => helper2.calls);
  check('the root of the package', () => root.sameLibrary);
  final Object x = a.C<int>(), y = b.C<int>();
  check('type tests', () => [x is a.C, x is b.C, y is a.C, y is b.C, x is b.C<int>, x is a.C<int>, x is a.C<String>]);
  check('types', () => [x.runtimeType == y.runtimeType, a.Tint == b.Tint, a.Tint == ua.Tint, b.Tint == ub.Tint]);
  check('names', () => [x.runtimeType, y.runtimeType, a.Tint.red, b.Tint.red]);
  check('static members', () => [(a.C<int>()).type, a.C.made, b.C.made]);
  check('private members', () => a.C<int>().hiddenOf(x));
  check('private members of the other', () => a.C<int>().hiddenOf(y));
  check('cast', () => (x as dynamic) as b.C);
  check('constants',
      () => [identical(a.tints, b.tints), identical(a.Tint.red, ua.Tint.red), a.Tint.red == (b.Tint.red as Object)]);
  check(
      'switch',
      () =>
          [a.nameOf(a.Tint.red), a.nameOf(b.Tint.red), a.nameOf(a.Dot()), a.nameOf(b.Dot()), b.nameOf(y), a.nameOf(y)]);
  check('lists', () => <Object>[<a.Tint>[] is List<b.Tint>, <a.Tint>[] is List<ua.Tint>]);
  check('functions', () => [a.bump == ua.bumpHere, a.starts == b.starts, identical(a.starts, a.starts)]);
}
