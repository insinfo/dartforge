// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// prod-follows-dart2js: the DDC makes accessors of a `late final` field first, and its wrapper has the setter.
// A wrapper of a Dart object (`createJSInteropWrapper`, `createDartExport`,
// `createStaticInteropMock`) lets JavaScript write the fields and the setters
// that it exports, with values that no expression of the program shows. What
// the compiler knows of a field from its writes counts these too: a list that
// JavaScript replaced is not a list literal, a `late final` field that
// JavaScript wrote is written. A `final` field, `late` or not, has no setter in
// the wrapper of dart2js; the setter of a superclass with the same name stays, and
// writes the field of the subclass.
import 'dart:collection';
import 'dart:js_interop';
import 'dart:js_util' as util;

@JS()
external void eval(String code);

/// Writes `value` to the property `name`, in sloppy mode: a property without a
/// setter keeps its value and nothing is thrown.
@JS()
external void write(JSObject wrapper, String name, JSAny? value);

/// Copies the property `from` to the property `to`.
@JS()
external void copy(JSObject wrapper, String from, String to);

/// Which accessors the property has.
@JS()
external String accessors(JSObject wrapper, String name);

void attempt(String what, void Function() body) {
  try {
    body();
    print('$what: done');
  } catch (e) {
    print('$what: threw');
  }
}

// A `late final` field that the constructor sets, generic or not.
@JSExport()
class Once {
  late final int once;
  Once(int value) {
    once = value;
  }
}

@JSExport()
class OnceOf<T> {
  late final T onceOf;
  OnceOf(T value) {
    onceOf = value;
  }
}

// The same field is exported through the type of the superclass, which has a
// setter: the second write reaches the `late final` one.
@JSExport()
class Above {
  int level = 1;
}

class Below extends Above {
  @override
  late final int level;
  Below(int value) {
    level = value;
  }
}

@JSExport()
class BelowExported extends Above {
  @override
  late final int level;
  BelowExported(int value) {
    level = value;
  }
}

// The setter of an interface. No field here overrides the one of a superclass, so
// only the count of the writes shows the second write.
@JSExport()
class Contract {
  int promised = 0;
}

class Kept implements Contract {
  @override
  late final int promised;
  Kept(int value) {
    promised = value;
  }
}

// Lists that the program only writes with literals.
@JSExport()
class Bucket {
  List<int> rows = [];
  final List<int> spare;
  Bucket(this.spare);
  int first() => rows[0];
  int count() => rows.length;
  int sum() {
    var s = 0;
    for (final r in rows) {
      s += r;
    }
    return s;
  }
}

@JSExport()
class BucketOf<T> {
  List<T> rowsOf = [];
  final List<T> spare;
  BucketOf(this.spare);
  T first() => rowsOf[0];
  int count() => rowsOf.length;
}

// A private field under a public name.
class Hidden {
  @JSExport('open')
  List<int> _shut = [];
  @JSExport()
  final List<int> spare;
  Hidden(this.spare);
  int first() => _shut[0];
}

// A setter that stores what it receives in a field.
class Forward {
  List<int> _kept = [];
  @JSExport()
  set kept(List<int> v) => _kept = v;
  @JSExport()
  final List<int> spare;
  Forward(this.spare);
  int first() => _kept[0];
}

// The values of a private field of type `Object?`.
class Cell {
  @JSExport('cell')
  Object? _cell = 1;
  String get kind => _cell is int ? 'int' : 'other';
  void reset() => _cell = 2;
}

@JSExport()
class Model {
  List<int> mocked = [];
  final List<int> spare;
  Model(this.spare);
  int first() => mocked[0];
}

@JS()
@staticInterop
class View {}

void main() {
  eval('''
    globalThis.write = (w, name, value) => { w[name] = value; };
    globalThis.copy = (w, from, to) => { w[to] = w[from]; };
    globalThis.accessors = (w, name) => {
      const d = Object.getOwnPropertyDescriptor(w, name);
      return [d.get ? "get" : "-", d.set ? "set" : "-"].join(" ");
    };''');

  final once = Once(1);
  final w1 = createJSInteropWrapper(once);
  print(accessors(w1, 'once'));
  attempt('late final', () => write(w1, 'once', 2.toJS));
  print(once.once);

  final onceOf = OnceOf<int>(1);
  final w2 = createJSInteropWrapper(onceOf);
  print(accessors(w2, 'onceOf'));
  attempt('late final T', () => write(w2, 'onceOf', 2.toJS));
  print(onceOf.onceOf);

  final below = Below(1);
  final w3 = createJSInteropWrapper<Above>(below);
  print(accessors(w3, 'level'));
  attempt('late final below', () => write(w3, 'level', 2.toJS));
  print(below.level);

  final exported = BelowExported(1);
  final w4 = createJSInteropWrapper(exported);
  print(accessors(w4, 'level'));
  attempt('late final exported below', () => write(w4, 'level', 2.toJS));
  print(exported.level);

  final kept = Kept(1);
  final w0 = createJSInteropWrapper<Contract>(kept);
  attempt('late final of an interface', () => write(w0, 'promised', 2.toJS));
  print(kept.promised);

  final bucket = Bucket(UnmodifiableListView<int>([42, 1]));
  final w5 = createJSInteropWrapper(bucket);
  print(accessors(w5, 'spare'));
  copy(w5, 'spare', 'rows');
  print('${bucket.first()} ${bucket.count()} ${bucket.sum()}');

  final bucketOf = BucketOf<int>(UnmodifiableListView<int>([42, 1]));
  copy(createJSInteropWrapper(bucketOf), 'spare', 'rowsOf');
  print('${bucketOf.first()} ${bucketOf.count()}');

  final hidden = Hidden(UnmodifiableListView<int>([43]));
  copy(util.createDartExport<Hidden>(hidden) as JSObject, 'spare', 'open');
  print(hidden.first());

  final forward = Forward(UnmodifiableListView<int>([44]));
  copy(createJSInteropWrapper(forward), 'spare', 'kept');
  print(forward.first());

  final cell = Cell();
  cell.reset();
  write(createJSInteropWrapper(cell), 'cell', 'text'.toJS);
  print(cell.kind);

  final model = Model(UnmodifiableListView<int>([45]));
  final mock = util.createStaticInteropMock<View, Model>(model);
  copy(mock as JSObject, 'spare', 'mocked');
  print(model.first());
}
