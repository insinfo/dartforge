// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// The object that an extension type creates is the one that its constructor gets, so an
// annotation made by one of them may be an annotation of interop.
import 'dart:js_interop';
import 'marks.dart' as m;
import 'marks.dart' show Alias, Mark, Of, Two;

const constant = Mark(JS('Math.abs'));

// It is none of those of interop: its value is a text.
extension type const Plain(String name) {}

@constant
external num ofConstant(num x);
@Mark(JS('Math.floor'))
external num primary(num x);
@Mark.new(JS('Math.ceil'))
external num byNew(num x);
@Mark.second(JS('Math.sin'), JS('Math.round'))
external num named(num x);
@Mark.same(JS('Math.trunc'))
external num redirected(num x);
@Mark.whole()
external num ofConstructor(num x);
@m.Mark(JS('${m.root}.sign'))
external num prefixed(num x);
@Alias(JS('Math.sqrt'))
external num byTypedef(num x);
@m.Alias.second(1, JS('Math.cbrt'))
external num byPrefixedTypedef(num x);
@Of<JS>.of(JS('Math.log10'))
external num generic(num x);
@Of.of(JS('Math.log2'))
external num inferred(num x);
@m.AliasOf.of(JS('Math.cosh'))
external num ofTypedef(num x);
@Two(Mark(JS('Math.exp')))
external num nested(num x);

@Mark.same(JS('Array'))
extension type Items._(JSObject o) implements JSObject {
  external Items(int n);
  @Alias.size
  external int get count;
  @Mark(JS('isArray'))
  external static bool check(JSAny? a);
}

@Mark(JS('Date'))
@Of.of(staticInterop)
class Day {
  external factory Day(int ms);
}

extension DayMembers on Day {
  @Mark(JS('getTime'))
  external int time();
}

@Mark(JS())
@Of.of(staticInterop)
@Of.of(anonymous)
class Options {
  external factory Options({int a});
}

extension OptionsMembers on Options {
  external int get a;
}

@Of.of(JSExport())
class Exported {
  int one() => 1;
}

class Some {
  @Of.of(JSExport('two'))
  int second() => 2;
}

@Plain('Math.abs')
int notExternal(int x) => x + 1;

extension type Both(JSObject o) implements JSObject {
  external int one();
  external int two();
}

void main() {
  print(ofConstant(-3));
  print(primary(2.5));
  print(byNew(2.5));
  print(named(2.6));
  print(redirected(2.6));
  print(ofConstructor(0));
  print(prefixed(-7));
  print(byTypedef(16));
  print(byPrefixedTypedef(27));
  print(generic(1000));
  print(inferred(8));
  print(ofTypedef(0));
  print(nested(0));
  print('${Items(4).count} ${Items.check(Items(1))}');
  print(Day(12).time());
  print(Options(a: 5).a);
  print(Both(createJSInteropWrapper(Exported())).one());
  print(Both(createJSInteropWrapper(Some())).two());
  print(notExternal(-3));
}
