import 'main.dart' show trace;

class Remote {
  static int calls = 0;
  static final List<String> state = trace('state', ['part']);
  static int next() => ++calls;
}

enum Level {
  low(1),
  high(5);

  const Level(this.weight);
  final int weight;
}
