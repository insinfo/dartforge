// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `@JS('a.b')`: a path for a library, a type and a top-level member; an
// instance or static member of a type only has the last name of it (Dart 3.6).
@JS('ns.one.two')
library paths;

import 'dart:js_interop';
import 'setup.dart';

@JS('group.inner.total') external int top;
@JS('group.inner.count') external int count([int? x]);

@JS('group.inner.Box')
extension type Box._(JSObject _) implements JSObject {
  external Box();
  @JS('a.b.score') external int mine;
  @JS('a.b.score') external static int get score;
  @JS('a.b.score') external static set score(int value);
  @JS('a.b.count') external static int amount([int? x]);
}

extension E on Box {
  @JS('a.b.score') external int view;
}

void main() {
  setup();
  print('top ${top++} ${count()} ${count(null)}');
  final b = Box();
  print('member ${b.mine} ${b.view = 9} ${b.mine}');
  print('static ${Box.score += 2} ${Box.amount()} ${Box.amount(null)}');
}
