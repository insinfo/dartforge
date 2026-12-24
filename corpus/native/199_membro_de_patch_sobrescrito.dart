// `DateTime.==` takes `Object` in its declaration and `dynamic` in the VM's patch:
// a class that overrides it with `Object` is valid.
class Day extends DateTime {
  Day(super.year, super.month, super.day);

  @override
  bool operator ==(Object other) =>
      other is Day && other.month == month && other.day == day;

  @override
  int get hashCode => month * 31 + day;
}

class Always implements DateTime {
  @override
  bool operator ==(Object other) => other is DateTime;

  @override
  int get hashCode => 0;

  @override
  dynamic noSuchMethod(Invocation i) => 'none';
}

void main() {
  print(Day(2000, 1, 2) == Day(2001, 1, 2));
  print(Day(2000, 1, 2) == DateTime(2000, 1, 2));
  print({Day(2000, 1, 2), Day(1999, 1, 2)}.length);
  print(Always() == DateTime(2000));
}
