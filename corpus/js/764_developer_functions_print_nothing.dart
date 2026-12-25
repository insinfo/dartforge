// diverge-ddc: the development runtime shows them in the console of the browser.
// prod-follows-vm: as in dart2js, they print nothing.
// The functions of `dart:developer` send their data to the tools, and nothing
// to the output of the program.
import 'dart:developer' as developer;

class Point {
  final int x = 1;
}

void main() {
  print('start');
  developer.log('a message');
  developer.log('a message', name: 'library', level: 1000, error: StateError('e'), stackTrace: StackTrace.empty);
  print(developer.inspect(5));
  print(identical(developer.inspect('text'), 'text'));
  final point = Point();
  print(identical(developer.inspect(point), point));
  print(developer.inspect(null));
  print(developer.debugger(when: false));
  print('end');
}
