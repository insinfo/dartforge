// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// JavaScript reaches an exported member by name, and no text of the program shows
// that name there: the production JavaScript, which shortens the names of Dart
// members, keeps it. The member may be exported by its class or by its own
// annotation, in a class without one, and `@JSExport('open')` may give it the name
// of a member of another class, or one that is not in the program.
import 'dart:js_interop' as js show JSExport;
import 'dart:js_interop';
import 'dart:js_util' as util;

@JS()
external void eval(String code);

/// Every property of `wrapper`: the value of a getter, before and after
/// JavaScript writes 20 to the setter, and what a method returns for 4. The `late
/// final` ones are not written: dart2js gives them no setter, the DDC does, and
/// also exports the storage it keeps them in, as `_#Single#singleOnce`.
@JS()
external String shape(JSObject wrapper);

const constantName = 'fromConstant';

@JSExport()
class Whole {
  int wholeField = 1;
  late final int wholeOnce = 2;
  final int wholeFinal = 3;
  @JSExport('opened')
  int wholeRenamed = 4;
  int get wholeGet => 5;
  set wholeSet(int v) => wholeField = v;
  int wholeMethod(int x) => x + 1;
}

@JSExport.new()
class ByConstructor {
  int constructorField = 1;
}

class Single {
  @JSExport()
  int singleField = 1;
  @JSExport()
  late final int singleOnce = 2;
  @js.JSExport()
  final int singleFinal = 3;
  @JSExport('closed')
  int singleRenamed = 4;
  @JSExport(constantName)
  int singleConstant = 5;
  @JSExport()
  int get singleGet => 7;
  @JSExport()
  set singleSet(int v) => singleField = v + 1;
  @JSExport()
  int singleMethod(int x) => x + 1;
  @JSExport('called')
  int singleCalled(int x) => x + 2;
  @JSExport('both')
  int get singleHalf => singleField;
  @JSExport('both')
  set singleOther(int v) => singleField = v + 2;
  @JSExport()
  int _hidden = 8;
  int notExported = 9;
}

mixin Mixed {
  @JSExport()
  int mixedField = 1;
}

class Heir extends Single with Mixed {
  @override
  int get singleGet => 40;
  @JSExport()
  int heirField = 2;
}

// Dart members with the names that the annotations give.
class Other {
  int opened = 1;
  int closed = 2;
  int fromConstant = 3;
  int both = 4;
  int called(int x) => x * 2;
  @override
  String toString() => '$opened $closed $fromConstant $both ${called(5)}';
}

@JS()
@staticInterop
class Mock {}

extension on Mock {
  external int get singleField;
  external set singleSet(int v);
  external int get closed;
  external int called(int x);
}

void main() {
  eval(r'''
    globalThis.shape = (wrapper) => Object.getOwnPropertyNames(wrapper).filter((name) => !name.startsWith('_#')).sort().map((name) => {
      const property = Object.getOwnPropertyDescriptor(wrapper, name);
      let text = name;
      if (property.get) text += ' get ' + wrapper[name];
      if (property.set && !name.endsWith('Once')) {
        wrapper[name] = 20;
        text += ' set';
        if (property.get) text += ' ' + wrapper[name];
      }
      if (typeof property.value == 'function') text += ' call ' + wrapper[name](4);
      return text;
    }).join('\n');
  ''');
  void show(String name, JSObject wrapper) {
    print('--- $name');
    print(shape(wrapper));
  }

  final whole = Whole();
  show('whole', createJSInteropWrapper(whole));
  print('${whole.wholeField} ${whole.wholeRenamed}');
  show('by constructor', createJSInteropWrapper(ByConstructor()));
  final single = Single();
  show('single', createJSInteropWrapper(single));
  print('${single.singleField} ${single.singleRenamed} ${single.singleConstant}'
      ' ${single._hidden} ${single.notExported}');
  show('dart export', util.createDartExport(Single()) as JSObject);
  final heir = Heir();
  show('heir', createJSInteropWrapper(heir));
  print('${heir.singleField} ${heir.mixedField} ${heir.heirField}');
  final mock = util.createStaticInteropMock<Mock, Single>(Single());
  print('${mock.singleField} ${mock.closed} ${mock.called(1)}');
  mock.singleSet = 6;
  print(mock.singleField);
  show('mock', mock as JSObject);
  print(Other()..opened = 5);
}
