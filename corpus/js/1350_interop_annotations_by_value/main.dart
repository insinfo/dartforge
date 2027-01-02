// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `@JS`, `@staticInterop` and `@anonymous` count by the value of the annotation, not by
// how it is written: it may be a constant of any library, of a class, of an extension or
// of the class itself, in a wider type or chosen by a condition, and the class may be
// written by the name of a `typedef`. The name is the text before the first comma, and the
// last annotation that gives a name wins. A class of the program called `JS` is none of them.
import 'dart:js_interop';
import 'marks.dart' as m;
import 'marks.dart' show OfConstants, Written;
import 'math.dart';
import 'own.dart' show own;

const abs = JS('Math.abs');
const Object wide = JS('Math.sign');
const again = wide;
const int? nothing = null;
const chosen = nothing == null ? JS('Math.trunc') : null;
const root = 'Math';
const size = JS('notThis');

@abs
external num constant(num x);
@m.floor
external num prefixed(num x);
@OfConstants.ceil
external num static_(num x);
@m.OnInt.round
external num ofExtension(num x);
@wide
external num ofObject(num x);
@again
external num copied(num x);
@chosen
external num byCondition(num x);
@Written('Math.sqrt')
external num byTypedef(num x);
@m.Written('Math.cbrt')
external num byPrefixedTypedef(num x);
@JS.new('Math.log10')
external num byConstructor(num x);
@JS('$root.log2')
external num byText(num x);
@JS('Math.cosh,Math.sinh')
external num untilComma(num x);
@JS('wrong')
@JS('Math.exp')
external num last(num x);
@JS('Math.atan')
@JS()
external num lastWithName(num x);
@m.pi
external num get getter;
@m.pi
external final num variable;

@m.array
extension type Items._(JSObject o) implements JSObject {
  external Items(int n);
  static const size = JS('length');
  @size
  external int get count;
  @m.isArray
  external static bool check(JSAny? a);
  @m.push
  external int add(int v);
}

@m.date
@m.browserClass
class Day {
  external factory Day(int ms);
}

extension DayMembers on Day {
  @m.getTime
  external int time();
}

@JS()
@m.browserClass
@m.literal
class Options {
  external factory Options({int a});
}

extension OptionsMembers on Options {
  external int get a;
}

void main() {
  print(constant(-3));
  print(prefixed(2.5));
  print(static_(2.5));
  print(ofExtension(2.6));
  print(ofObject(-7));
  print(copied(-8));
  print(byCondition(2.5));
  print(byTypedef(16));
  print(byPrefixedTypedef(27));
  print(byConstructor(1000));
  print(byText(8));
  print(untilComma(0));
  print(last(0));
  print(lastWithName(0));
  print(getter.toStringAsFixed(2));
  print(variable.toStringAsFixed(2));
  print('${Items(4).count} ${Items.check(Items(1))} ${Items(2).add(7)}');
  print(Day(12).time());
  print(Options(a: 5).a);
  print('${max(3, 9)} ${min(3, 9)}');
  own();
}
