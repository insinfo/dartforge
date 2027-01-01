// ddc-wrong: dartdevc 3.6.2 completes with the errors of `then` in a microtask; the VM does not.
//
// An `await` of a future written by the program, whose `then` throws, in functions
// with nullable `late` locals and with operands read before the `await` (JS85, JS116).
import 'dart:async';

class Throwing implements Future<int> {
  final String error;
  Throwing(this.error);

  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) =>
      throw error;

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

class Giving implements Future<int> {
  final int value;
  Giving(this.value);

  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) =>
      Future<int>.value(value).then(onValue, onError: onError);

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

class Box {
  int at = 1;
  int get next => at++;
  static int join(int a, int b, int c) => a * 100 + b * 10 + c;
}

int add(int a, int b) => a * 10 + b;

/// The late local stays without a value when the `await` leaves the function.
Future<String> lateLocal(Future<int> f) async {
  late int? found;
  try {
    found = await f;
    return 'found $found';
  } catch (e) {
    try {
      return 'kept $found';
    } catch (_) {
      return 'no value: $e';
    }
  }
}

/// The initializer runs at the first read, after the `await`.
Future<String> lazy(Future<int> f) async {
  var turns = 0;
  late final int? once = () {
    turns++;
    return null;
  }();
  var text = '';
  try {
    text = '${await f} $once';
  } catch (e) {
    text = '$e $once $once';
  }
  return '$text $turns';
}

/// The operands before the `await` keep their values and run once.
Future<String> operands(Future<int> f) async {
  final box = Box();
  int n = 5;
  try {
    return 'call ${Box.join(box.next, n, await f)} ${n++}';
  } catch (e) {
    return '$e ${box.at} $n';
  } finally {
    n++;
  }
}

/// No `try`: the error completes the future of the function.
Future<int> leaves(Future<int> f) async {
  late int? seen;
  int n = 1;
  seen = add(n++, await f);
  return seen;
}

void watch(String name, Future<Object?> Function() body) {
  runZonedGuarded(() {
    body().then((v) => print('$name: $v'));
    print('$name: after the call');
  }, (e, s) => print('$name: zone: $e'));
}

Future<void> main() async {
  for (final f in <Future<int> Function()>[
    () => Throwing('thrown'),
    () => Giving(3),
    () => Future.value(4),
    () => Future.error('late error'),
  ]) {
    print(await lateLocal(f()));
    print(await lazy(f()));
    print(await operands(f()));
    watch('leaves', () => leaves(f()));
    await Future<void>.delayed(Duration.zero);
  }
}
