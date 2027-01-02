// The stack ends inside an async function, in its body or in the code that completes its
// future: the error goes to the caller, and the program ends.
import 'dart:async';

var calls = 0;
var errors = 0;

Future<void> recursive() async {
  calls++;
  recursive();
}

Future<void> waits() async {
  calls++;
  await null;
}

void deep() {
  waits();
  deep();
}

bool overflows() {
  calls = 0;
  try {
    deep();
  } on StackOverflowError {
    return calls > 100;
  }
  return false;
}

Future<void> run() async {
  recursive();
  print(calls > 100);
  await Future<void>.delayed(Duration.zero);
  print(errors > 0);
  print(overflows());
  // The same when the event loop calls the function.
  await Future<void>.delayed(Duration.zero);
  print(overflows());
  await Future<void>.delayed(Duration.zero);
  print('end');
}

void main() {
  runZonedGuarded(run, (e, _) {
    if (e is! StackOverflowError) print(e);
    errors++;
  });
}
