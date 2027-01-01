extension type const Meters(int value) {
  const Meters.twice(int value) : this(value * 2);
  static const Meters zero = Meters(0);
  static Meters last = zero;
  static set lastValue(int value) => last = Meters(value);
  Meters operator +(Meters other) => Meters(value + other.value);
}

extension type Box<T>(List<T> items) {
  Box.of(T item) : this([item]);
  static Box<S> pair<S>(S a, S b) => Box([a, b]);
  Type get type => T;
}

extension type Checked._(Object value) {
  factory Checked(Object value) {
    print('checked $value');
    return Checked._(value);
  }
}

enum Level {
  low,
  high;

  static Level parse(String name) => values.byName(name);
}

mixin Counter {
  static int count = 0;
}

typedef Distance = Meters;
typedef Far = Distance;
typedef Boxes<X> = Box<List<X>>;
typedef Texts = Boxes<String>;
typedef Checks = Checked;
typedef Levels = Level;
typedef Counters = Counter;
