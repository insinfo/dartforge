import 'body.dart';
import 'x.dart';

void go() {
  print('b ${Nested().v} ${Direct().v} ${Named.other().v} ${Aliased().v} ${Made().v}');
  print('b ${Torn().v} ${Statics.make()} ${Fields().v} ${Meters(3).show()}');
  written = 11;
}
