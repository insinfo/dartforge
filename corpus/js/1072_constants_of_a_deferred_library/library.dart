enum Color { red, green }

class Box {
  final int x;
  const Box(this.x);
  static final bool enabled = true;
  static const bool fixed = true;
  static const int n = 5;
  static const String name = 'box';
  static bool get on => true;
}

extension type const Id(int value) {}

final bool enabled = true;
const bool fixed = true;
bool get on => true;
const bool fromFlag = bool.fromEnvironment('absent', defaultValue: true);
const Null nothing = null;
final int count = 3;
const int three = 3;
const double half = 0.5;
const String text = 'text';
const List<int> list = [1, 2];
const Map<String, int> map = {'a': 1};
const Box box = Box(4);
const Color color = Color.green;
const Id id = Id(6);
const (int, String) pair = (1, 'b');
const Symbol symbol = #name;
const Type type = Box;
const int Function(int) function = twice;
int twice(int x) => x * 2;
