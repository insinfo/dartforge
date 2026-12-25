// vm-wrong: the VM evaluates every interpolated expression before it calls the first toString()
// Each interpolated value is turned into text before the next expression runs.
class Fails {
  final String message;
  Fails(this.message);
  @override
  String toString() => throw message;
}

class Loud {
  final int id;
  Loud(this.id);
  @override
  String toString() {
    print('text of $id');
    return '<$id>';
  }
}

int number(int i) {
  print('number $i');
  return i;
}

Loud loud(int i) {
  print('loud $i');
  return Loud(i);
}

Future<int> later(int i) async {
  print('later $i');
  return i;
}

@pragma('vm:never-inline')
String mixed(double d, bool b, String s, Object? o) =>
    '$d|$b|$s|$o|${s.length}';

Future<void> main() async {
  try {
    print('${Fails('first')}${throw 'second'}');
  } catch (e) {
    print(e);
  }
  try {
    print('${number(0)}${throw 'second'}${Fails('third')}');
  } catch (e) {
    print(e);
  }
  print('${loud(1)}-${number(2)}${loud(3)}');
  print('${loud(4)}${await later(5)}${loud(6)}');
  final buffer = StringBuffer();
  try {
    buffer.write('${Fails('x')}${Fails('y')}');
  } catch (e) {
    print('$e $buffer');
  }
  // The text of the list is made before the list grows.
  final list = <int>[];
  int grow() {
    list.add(list.length);
    return list.length;
  }

  print('$list${grow()}$list${grow()}$list');
  print(mixed(1.5, true, 'abc', null) + mixed(-0.0, false, '', list));
}
