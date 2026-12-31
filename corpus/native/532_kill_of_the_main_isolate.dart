// `Isolate.kill` on the main isolate (N128): the program ends with code 255.
import 'dart:isolate';

void main() {
  try {
    print('main immediate');
    Isolate.current.kill(priority: Isolate.immediate);
    print('after');
  } finally {
    print('finally');
  }
}
