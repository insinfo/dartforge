import 'dart:async';

/// A finalization that is ready when a new version of the program arrives runs the
/// new code, with its argument in the new layout (N280).
class Token {
  String? label;
  final int n;
  Token(this.n);
}

void text(int n) => print('text $n v2');
void field(Token t) => print('field ${t.n} v2 ${t.label}');

final texts = Finalizer<int>(text);
final fields = Finalizer<Token>(field);
var turns = 0;

void attach(int n) {
  texts.attach(Object(), n);
  fields.attach(Object(), Token(n));
}

/// Nearly all the time of the program is in an event that leaves finalizations ready.
void turn() {
  turns++;
  attach(turns);
  final watch = Stopwatch()..start();
  var garbage = 0;
  while (watch.elapsedMilliseconds < 20) {
    garbage += List.filled(64, turns).length;
  }
  print('event $turns v2 ${garbage > 0}');
  if (turns < 20000) Timer.run(turn);
}

void main() {
  print('main');
  Timer.run(turn);
}
