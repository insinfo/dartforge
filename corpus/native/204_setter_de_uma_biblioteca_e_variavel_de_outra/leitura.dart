final int once = 5;
const int fixed = 21;
final double ratio = 3;
late final int computed = _compute();

final int? absent = null;
const int? constAbsent = null;
late final int? lateAbsent = _none();
final int? present = 1;

int _compute() {
  print('computed');
  return 40;
}

int? _none() {
  print('none');
  return null;
}
