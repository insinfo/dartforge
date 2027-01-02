// The end of the stack inside an async function: each call gives it to the one above,
// until there is room to deliver it, and the program ends.
import 'dart:async';

var calls = 0;

Future<void> f() async {
  calls++;
  f();
}

void main() {
  var overflows = 0;
  runZonedGuarded(f, (e, _) {
    if (e is StackOverflowError) overflows++;
  });
  print(calls > 100);
  Timer.run(() => print(overflows > 0));
}
