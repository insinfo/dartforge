import 'dart:async';
import 'dart:ffi';

// `dart:ffi`: a variable, a parameter or a receiver whose type is `Finalizable` lives to the
// end of its scope. Each line says whether the object is still there after a collection that
// comes after the last use written in the program.
class Buf implements Finalizable {
  final int v;
  const Buf.constant(this.v);
  Buf(int v) : v = v;

  @pragma('vm:prefer-inline')
  bool receiver() {
    final w = WeakReference(this);
    return lives(w);
  }

  @pragma('vm:never-inline')
  bool receiverOfLocal() {
    bool local() {
      final w = WeakReference(this);
      return lives(w) && v >= 0;
    }

    return local();
  }

  @pragma('vm:prefer-inline')
  bool get alive => lives(made.last);
}

class Holder {
  Buf b;
  bool alive = false;
  Holder(this.b) {
    b = Buf(0);
    alive = lives(made.last);
  }
}

class Sub extends Buf {
  Sub(super.v);
}

extension on Buf {
  @pragma('vm:prefer-inline')
  bool extended() {
    final w = WeakReference(this);
    return lives(w);
  }
}

List<Object?> keep = [];
// Few large objects: with `--gc-stress` each one costs a collection.
void churn() {
  for (var i = 0; i < 2000; i++) {
    keep = List.filled(2500, i);
  }
}

@pragma('vm:never-inline')
bool lives(WeakReference<Object> w) {
  churn();
  return w.target != null;
}

@pragma('vm:never-inline')
WeakReference<Object> weak(Object o) => WeakReference(o);

@pragma('vm:never-inline')
Buf make(int v) => v.isEven ? Buf(v) : Sub(v);

/// The objects of [marked], without holding them.
final made = <WeakReference<Object>>[];

@pragma('vm:never-inline')
Buf marked(int v) {
  final b = make(v);
  made.add(WeakReference(b));
  return b;
}

@pragma('vm:never-inline')
bool block() {
  var r = false;
  {
    final b = make(1);
    r = lives(weak(b));
  }
  return r;
}

@pragma('vm:never-inline')
bool returned() {
  final b = make(2);
  final w = weak(b);
  return lives(w);
}

@pragma('vm:prefer-inline')
bool parameter(Buf b) {
  final w = weak(b);
  return lives(w);
}

@pragma('vm:never-inline')
bool arrow() => parameter(make(3));

@pragma('vm:never-inline')
String jumps() {
  final out = <bool>[];
  outer:
  for (var i = 0; i < 3; i++) {
    final a = make(i);
    final wa = weak(a);
    for (var j = 0; j < 2; j++) {
      final b = make(j);
      final wb = weak(b);
      if (i == 0) {
        out.add(lives(wb) && lives(wa));
        continue outer;
      }
      out.add(lives(wb) && lives(wa));
      if (i == 1) break;
      break outer;
    }
    out.add(lives(wa));
  }
  return out.join(' ');
}

@pragma('vm:never-inline')
String thrown() {
  var r = false;
  try {
    final b = make(4);
    final w = weak(b);
    throw r = lives(w);
  } catch (e) {
    return '$e $r';
  }
}

@pragma('vm:never-inline')
String inFinally() {
  final out = <bool>[];
  String go() {
    final a = make(5);
    final w = weak(a);
    try {
      final b = make(6);
      final wb = weak(b);
      return '${out..add(lives(wb))}';
    } finally {
      out.add(w.target != null);
    }
  }

  go();
  return '${out[0]}';
}

@pragma('vm:never-inline')
String reassigned() {
  var b = make(7);
  final w = weak(b);
  var first = false;
  Buf next() {
    first = lives(w);
    return make(8);
  }

  b = next();
  final w2 = weak(b);
  return '$first ${lives(w2)}';
}

@pragma('vm:never-inline')
String lateLocal() {
  late Buf b;
  late final Buf c = make(10);
  b = make(9);
  final w = weak(b), x = weak(c);
  return '${lives(w)} ${lives(x)}';
}

@pragma('vm:never-inline')
bool captured() {
  bool Function() close() {
    final b = make(11);
    return () {
      final w = weak(b);
      return lives(w);
    };
  }

  return close()();
}

@pragma('vm:never-inline')
String patterns() {
  final out = <bool>[];
  final Object o = make(12);
  if (make(13) case final Buf b) {
    final w = weak(b);
    out.add(lives(w));
  }
  switch ((1, make(14))) {
    case (_, final Buf b):
      final w = weak(b);
      out.add(lives(w));
  }
  for (final b in Iterable.generate(2, make)) {
    final w = weak(b);
    out.add(lives(w));
  }
  final (b, _) = (make(15), 1);
  final w = weak(b);
  out.add(lives(w));
  return '${out.join(' ')} ${o is Buf}';
}

@pragma('vm:never-inline')
bool generic<T extends Buf?>(T Function() f) {
  final T b = f();
  final w = weak(b!);
  return lives(w);
}

@pragma('vm:never-inline')
String expressions() {
  final out = <bool>[];
  out.add(switch (marked(22)) {
    final Buf b when b.v == 22 && lives(made.last) => lives(made.last),
    _ => false,
  });
  if (marked(24) case final Buf b when b.v == 24 && lives(made.last)) {
    out.add(lives(made.last));
  }
  {
    final b = marked(25);
    out.addAll([if (b.v == 25) lives(made.last)]);
  }
  for (var b = marked(26); b.v == 26; b = Buf(0)) {
    out.add(lives(made.last));
  }
  return out.join(' ');
}

/// The body may run without the declaration of its variable.
@pragma('vm:never-inline')
String withoutDeclaration(Object o) {
  final out = StringBuffer();
  switch (o) {
    case 1:
      out.write('one ');
      continue again;
    again:
    // ignore: unused_local_variable
    case final Buf b:
      churn();
      out.write('again');
    default:
      churn();
      out.write('other');
  }
  return '$out';
}

@pragma('vm:never-inline')
String alternatives(Object o) {
  if (o case [final Buf b] || (final Buf b,)) {
    final w = weak(b);
    return '${b.v} ${lives(w)}';
  }
  return 'none';
}

@pragma('vm:never-inline')
bool unnamed(Buf _, [int? x]) => lives(made.last);

@pragma('vm:never-inline')
Never stop() {
  churn();
  throw 'stop';
}

@pragma('vm:never-inline')
String neverReturns() {
  final b = marked(27);
  if (b.v == 27) stop();
  return '${b.v}';
}

Future<String> suspended() async {
  final b = make(16);
  final w = weak(b);
  await Future<void>.value();
  final first = lives(w);
  await Future<void>.delayed(Duration.zero);
  return '$first ${lives(w)}';
}

Iterable<bool> yielded() sync* {
  final b = make(17);
  final w = weak(b);
  yield lives(w);
  yield lives(w);
}

Stream<bool> streamed() async* {
  final b = make(18);
  final w = weak(b);
  yield lives(w);
  yield lives(w);
}

Stream<bool> usedBefore() async* {
  final b = marked(28);
  if (b.v != 28) return;
  yield lives(made.last);
  yield lives(made.last);
}

// The body ends without a `return`.
void writtenParameter(Buf? b) {
  b = make(40);
  final w = weak(b);
  print('end of a function ${lives(w)}');
}

void Function(Buf?) closureWithParameter() => (b) {
      b = make(41);
      final w = weak(b);
      print('end of a closure ${lives(w)}');
    };

void Function() closureWithCapture() {
  final b = make(42);
  final w = weak(b);
  return () {
    keep = [b.v];
    print('end of a closure with a capture ${lives(w)}');
  };
}

class Ends {
  Ends(Buf? b) {
    b = make(43);
    final w = weak(b);
    print('end of a constructor ${lives(w)}');
  }

  set value(Buf? b) {
    b = make(44);
    final w = weak(b);
    print('end of a setter ${lives(w)}');
  }
}

void ends() {
  void local(Buf? b) {
    b = make(45);
    final w = weak(b);
    print('end of a local function ${lives(w)}');
  }

  writtenParameter(null);
  closureWithParameter()(null);
  closureWithCapture()();
  Ends(null).value = null;
  local(null);
}

void lateThatThrows() {
  try {
    final b = make(46);
    final w = weak(b);
    late final int x = throw 'late that throws ${lives(w)}';
    print(x);
  } catch (e) {
    print(e);
  }
}

@pragma('vm:never-inline')
int leave() => throw lives(made.last);

/// Only the exception of a call leaves the loop.
void endless() {
  try {
    for (final b = marked(47);;) {
      leave();
    }
  } catch (e) {
    print('for without an end $e');
  }
  // The JIT and the AOT of the VM disagree about the life of these.
  void Function() rounds(void Function(int) body) => () {
        for (var i = 0;; i++) {
          body(i);
        }
      };
  final bodies = <void Function(int)>[
    (_) {
      final b = marked(48);
      while (true) {
        leave();
      }
    },
    (_) {
      final b = marked(49);
      do {
        leave();
      } while (true);
    },
    (_) => keep = [for (final b = marked(50);;) leave()],
  ];
  for (final body in bodies) {
    try {
      rounds(body)();
    } catch (e) {
      print('without an end ${e is bool}');
    }
  }
}

// A parameter without a name.
void hidden(Buf _) => print('parameter _ ${lives(made.last)}');

Future<void> hiddenSuspended(Buf _) async {
  await Future<void>.delayed(Duration.zero);
  print('parameter _ after await ${lives(made.last)}');
}

Iterable<bool> hiddenYielded(Buf _) sync* {
  yield lives(made.last);
  yield lives(made.last);
}

/// What the VM protects is every subtype of `FutureOr<Finalizable?>?`.
class Later<T> implements Future<T> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

void futures() {
  final Future<Buf> a = Completer<Buf>().future;
  final wa = weak(a);
  final Later<Buf?> b = Later<Buf?>();
  final wb = weak(b);
  final FutureOr<Buf> c = Later<Buf>();
  final wc = weak(c);
  print('futures ${lives(wa)} ${lives(wb)} ${lives(wc)}');
}

Future<void> main() async {
  print('block ${block()}');
  print('return ${returned()}');
  print('parameter ${arrow()}');
  print('receiver ${make(19).receiver()} ${make(20).extended()}');
  print('jumps ${jumps()}');
  print('throw ${thrown()}');
  print('finally ${inFinally()}');
  print('reassigned ${reassigned()}');
  print('late ${lateLocal()}');
  print('captured ${captured()}');
  print('patterns ${patterns()}');
  print('generic ${generic(() => make(21))}');
  print('expressions ${expressions()}');
  print('without ${withoutDeclaration(1)} ${withoutDeclaration(2)}');
  print('without ${withoutDeclaration(make(3))}');
  print('alternatives ${alternatives([make(4)])} ${alternatives((make(5),))}');
  print('unnamed ${unnamed(marked(29))} ${Holder(marked(30)).alive}');
  print('local ${make(31).receiverOfLocal()} ${marked(32).alive}');
  try {
    print(neverReturns());
  } catch (e) {
    print('never $e');
  }
  print('await ${await suspended()}');
  print('sync* ${yielded().toList()}');
  print('async* ${await streamed().toList()} ${await usedBefore().toList()}');
  ends();
  lateThatThrows();
  endless();
  hidden(marked(51));
  await hiddenSuspended(marked(52));
  print('parameter _ of sync* ${hiddenYielded(marked(53)).toList()}');
  futures();
}
