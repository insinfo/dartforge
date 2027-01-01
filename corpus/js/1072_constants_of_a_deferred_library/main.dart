// prod-follows-vm: after the load, dart2js takes the other branch of a condition over a final variable of the library (UP172)
// A constant of a library is read through the prefix of a deferred import: it
// throws before the library is loaded, whatever the kind of the constant.
import 'library.dart' deferred as p;

void attempt(String what, Object? Function() read) {
  String result;
  try {
    result = '${read()}';
  } on Error {
    result = 'not loaded';
  }
  print('  $what: $result');
}

String inIf() {
  if (p.enabled) return 'then';
  return 'after';
}

String inElse() {
  if (!p.fixed) {
    return 'then';
  } else {
    return 'else';
  }
}

int inLoop() {
  var n = 0;
  while (p.on && n < 3) {
    n++;
  }
  return n;
}

/// Accessors of a class, which the compiler may write in place.
class Reader {
  bool get flag => p.Box.fixed;
  int get number => p.Box.n;
  String get text => p.Box.name;
  bool get enabled => p.Box.enabled;
  int get chosen => p.Box.fixed ? 1 : 2;
  Enum get color => p.Color.red;
  bool method() => p.Box.fixed;
}

bool get topLevel => p.Box.fixed;
bool function() => p.fixed;

/// `p` is another thing here.
bool hidden(({bool enabled}) p) => p.enabled;

void all(String title) {
  print(title);
  attempt('final bool', () => p.enabled);
  attempt('const bool', () => p.fixed);
  attempt('getter', () => p.on);
  attempt('from the environment', () => p.fromFlag);
  attempt('not', () => !p.enabled);
  attempt('and', () => p.enabled && p.fixed);
  attempt('or', () => p.enabled || p.fixed);
  attempt('after a constant', () => true && p.enabled);
  attempt('never read', () => false && p.enabled);
  attempt('equal', () => p.fixed == true);
  attempt('null', () => p.nothing == null);
  attempt('conditional', () => p.on ? 1 : 2);
  attempt('if', inIf);
  attempt('else', inElse);
  attempt('loop', inLoop);
  attempt('static final', () => p.Box.enabled);
  attempt('static const bool', () => p.Box.fixed);
  attempt('static const int', () => p.Box.n);
  attempt('static getter', () => p.Box.on);
  attempt('final int', () => p.count);
  attempt('const int', () => p.three);
  attempt('const double', () => p.half);
  attempt('const String', () => p.text);
  attempt('const list', () => p.list);
  attempt('const map', () => p.map);
  attempt('const object', () => p.box.x);
  attempt('enum', () => p.color.index);
  attempt('enum value', () => p.Color.red.index);
  attempt('extension type', () => p.id);
  attempt('record', () => p.pair.$1);
  attempt('symbol', () => p.symbol == #name);
  attempt('type', () => p.type == int);
  attempt('function', () => p.function(4));
  final reader = Reader();
  attempt('getter of a bool', () => reader.flag);
  attempt('getter of an int', () => reader.number);
  attempt('getter of a String', () => reader.text);
  attempt('getter of a final', () => reader.enabled);
  attempt('getter of a choice', () => reader.chosen);
  attempt('getter of an enum value', () => reader.color.index);
  attempt('method', () => reader.method());
  attempt('getter of the library', () => topLevel);
  attempt('function of the library', () => function());
  attempt('hidden', () => hidden((enabled: true)));
}

Future<void> main() async {
  all('before');
  await p.loadLibrary();
  all('after');
}
