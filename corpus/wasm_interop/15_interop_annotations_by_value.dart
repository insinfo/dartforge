// `@JS`, `@staticInterop` and `@anonymous` count by the value of the annotation, as in
// `corpus/js/1350`: a constant of the library, of a class, of an extension or of the
// extension type itself, in a wider type or chosen by a condition, and a `typedef` of the
// class. The name is the text before the first comma, and the last annotation that gives a
// name wins.
import 'dart:js_interop';
import 'dart:js_interop' as js;

const floor = JS('Math.floor');
const pi = js.JS('Math.PI');
const array = JS('Array');
const isArray = JS('isArray');
const push = JS('push');
const date = JS('Date');
const getTime = JS('getTime');
const browserClass = staticInterop;
const Object literal = anonymous;
typedef Written = JS;

class OfConstants {
  static const ceil = JS('Math.ceil');
}

extension OnInt on int {
  static const round = JS('Math.round');
}

const abs = JS('Math.abs');
const Object wide = JS('Math.sign');
const again = wide;
const int? nothing = null;
const chosen = nothing == null ? JS('Math.trunc') : null;
const root = 'Math';
const size = JS('notThis');

@abs
external num constant(num x);
@floor
external num ofLibrary(num x);
@OfConstants.ceil
external num static_(num x);
@OnInt.round
external num ofExtension(num x);
@wide
external num ofObject(num x);
@again
external num copied(num x);
@chosen
external num byCondition(num x);
@Written('Math.sqrt')
external num byTypedef(num x);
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
@pi
external num get getter;
@pi
external final num variable;

@array
extension type Items._(JSObject o) implements JSObject {
  external Items(int n);
  static const size = JS('length');
  @size
  external int get count;
  @isArray
  external static bool check(JSAny? a);
  @push
  external int add(int v);
}

@date
@browserClass
class Day {
  external factory Day(int ms);
}

extension DayMembers on Day {
  @getTime
  external int time();
}

@JS()
@browserClass
@literal
class Options {
  external factory Options({int a});
}

extension OptionsMembers on Options {
  external int get a;
}

void main() {
  print(constant(-3));
  print(ofLibrary(2.5));
  print(static_(2.5));
  print(ofExtension(2.6));
  print(ofObject(-7));
  print(copied(-8));
  print(byCondition(2.5));
  print(byTypedef(16));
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
}
