// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `@JSExport` counts by the value of the annotation, not by how it is written: it
// may be a constant of the library, of another class, of an extension or of the class
// itself, in a wider type or chosen by a condition, and a class may be written by the
// name of a `typedef`. The name is the text before the first comma, and the last annotation
// of a member wins. An annotation of another class that says the same exports nothing.
import 'dart:js_interop';
import 'dart:js_interop' as js;
import 'dart:js_util' as util;

@JS()
external void eval(String code);

/// The names and the values of the properties of `wrapper`.
@JS()
external String names(JSObject wrapper);

const exported = JSExport();
const named = JSExport('fromConstant');
const Object wide = JSExport('fromObject');
const copied = js.JSExport('fromCopy');
const Object again = copied;
const int? nothing = null;
const chosen = nothing == null ? JSExport('chosen') : null;
const notChosen = nothing != null ? JSExport('notChosen') : null;
const inside = JSExport('fromLibrary');
typedef Exported = JSExport;

class Lookalike {
  final String name;
  const Lookalike(this.name);
}

const lookalike = Lookalike('lookalike');

class Base {
  static const inherited = JSExport('fromBase');
}

typedef OfBase = Base;

extension Marks on int {
  static const ofExtension = JSExport('fromExtension');
  static const whole = JSExport();
  static const name = 'byArgument';
}

@Marks.whole
class WholeByExtension {
  int byExtension = 1;
  @JSExport(Marks.name)
  int b = 2;
}

@exported
class Whole {
  int whole = 1;
  @named
  int renamed = 2;
}

@Exported()
class WholeByTypedef {
  int byTypedef = 1;
}

class Single extends Base {
  static const inside = JSExport('fromClass');
  @exported
  int plain = 1;
  @named
  int a = 2;
  @wide
  int b = 3;
  @again
  int c() => 4;
  @chosen
  int d = 5;
  @notChosen
  int e = 6;
  @inside
  int get f => 7;
  @Base.inherited
  int g = 8;
  @Exported('fromTypedef')
  int h = 9;
  @JSExport('before,after')
  int i = 10;
  @JSExport(',after')
  int emptyBefore = 11;
  @named
  @JSExport()
  int lastPlain = 12;
  @JSExport()
  @JSExport('lastNamed')
  int j = 13;
  @lookalike
  int k = 14;
  @override
  int get hashCode => 15;
  @Marks.ofExtension
  int l = 16;
}

// The only annotation is one that the check of the exports has to see.
class OnlyWide {
  @wide
  int value = 1;
}

class OnlyByTypedef {
  @OfBase.inherited
  int value = 1;
}

class OnlyByExtension {
  @Marks.ofExtension
  int value = 1;
}

class OnlyInside {
  static const mark = JSExport('onlyInside');
  @mark
  int value = 1;
}

void main() {
  eval(r'''
    globalThis.names = (wrapper) =>
        Object.getOwnPropertyNames(wrapper).sort().map((name) =>
            name + '=' + (typeof wrapper[name] == 'function' ? wrapper[name]() : wrapper[name])).join(' ');
  ''');
  print(names(createJSInteropWrapper(Whole())));
  print(names(createJSInteropWrapper(WholeByTypedef())));
  print(names(createJSInteropWrapper(Single())));
  print(names(util.createDartExport(Single()) as JSObject));
  print(names(createJSInteropWrapper(OnlyWide())));
  print(names(createJSInteropWrapper(OnlyByTypedef())));
  print(names(createJSInteropWrapper(OnlyInside())));
  print(names(createJSInteropWrapper(WholeByExtension())));
  print(names(createJSInteropWrapper(OnlyByExtension())));
}
