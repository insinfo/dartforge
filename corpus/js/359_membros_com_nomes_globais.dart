// Dart members named like the host's globals (`self`, `window`, `global`,
// `globalThis`, `process`, `console`, `document`, `navigator`, `dartPrint`)
// and like properties the runtime reads from them. The property renaming
// must leave the host's names alone: the prologue writes
// `globalThis.self = globalThis` under Node, and a renamed `self` broke the
// production file there (`ReferenceError: self is not defined`).

class Global {
  Object? self;
  Object? window;
  Object? global;
  Object? globalThis;
  Object? process;
  int console = 0;
  String document = 'doc';
  String navigator = 'nav';
  String dartPrint = 'dp';
  int stackTraceLimit = 3;

  Global() {
    self = this;
    window = 'w';
    global = 'g';
    globalThis = 'gt';
    process = 'p';
  }

  String mainRunner() => 'runner';
  String dartMainRunner() => 'dmr';
  String Error() => 'error-method';
}

class Outra {
  String self = 'outra';
  String window = 'ow';
}

// Static accesses only: a dynamic access (`dsend`) would keep the names as
// strings and hide the defect.
String descreve(Global o) => '${o.window} ${o.self is Global}';

void main() {
  final g = Global();
  print(identical(g.self, g));
  print('${g.window} ${g.global} ${g.globalThis} ${g.process}');
  print('${g.console} ${g.document} ${g.navigator} ${g.dartPrint}');
  print('${g.stackTraceLimit} ${g.mainRunner()} ${g.dartMainRunner()} ${g.Error()}');
  final o = Outra();
  print('${o.self} ${o.window}');
  print(descreve(g));
  try {
    throw StateError('stack');
  } on StateError catch (e) {
    print(e.message);
  }
}
