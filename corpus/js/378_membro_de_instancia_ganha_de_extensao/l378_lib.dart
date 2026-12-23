// A user extension on `Object` with a `name` getter. It is less specific than
// `dart:core`'s `EnumName` (on `Enum`), but an extension from a platform
// library loses to one from a user library, so here `Enum.name` is this one.
// An instance member still wins over both.
import 'main.dart';

extension ObjectName on Object {
  String get name => 'user extension name';
}

String enumNameHere(Enum e) => e.name;
String fieldNameHere(FieldName f) => f.name;
String plainNameHere(Plain p) => p.name;
String objectNameHere(Object o) => o.name;
