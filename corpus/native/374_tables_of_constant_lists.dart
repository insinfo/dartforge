// Lists of eight or more constants, which come out of a table: each element keeps
// the class that the front end gives its literal, whatever its neighbours are.
const double three = 3;
const num large = 9007199254740993;

void show(String name, List<Object?> list) {
  print('$name ${list.runtimeType} ${list.length}');
  for (final v in list) {
    if (v is List<Object?>) {
      show('  in $name', v);
    } else {
      final sign = v is double && v.isNegative;
      print('  $v ${v.runtimeType} ${v is int} ${v is double} $sign');
    }
  }
}

// An integer in the context of a `double` is one.
List<double> doubles() => [1, -0, 0.5, -2, 0x8000000000000000, 9007199254740992, 1e300, -1.5, 7];
List<double?> nullables() => [1, null, 0.5, -0, null, 9223372036854775808, -1, -0.0, 2];
// In that of a `num`, it stays an `int`, also one that no `double` holds.
List<num> numbers() => [1, 0.5, 9007199254740993, -0, -0.0, 0xFFFFFFFFFFFFFFFF, -9223372036854775808, 128, 40000, 1.0];
List<num?> maybeNumbers() => [null, 9007199254740993, 2.0, 2, -9007199254740993, 1e3, null, 3000000000, -1];
List<Object?> objects() => [1, 1.0, null, true, 'text', 9007199254740993, false, -0.0, -7, ''];
List<int> ints() => [1, -1, 127, 128, -32769, 2147483648, 9223372036854775807, -9223372036854775808, 0xFFFFFFFFFFFFFFFF];
List<bool> bools() => [true, false, true, true, false, false, true, false, true];

// Lists in the list, constant or not.
List<List<double>> rows() => [[1, 2.5], [], [-0], [9223372036854775808], [3], [4, -4], [0.25], [8, 9, 10]];
List<Object?> mixed() => [
  1, 0.5, null, const <double>[1, -0, 2.5], const [9007199254740993, 0.5], <double>[4, 5], [6, 7.5], 9007199254740993, //
  const <num?>[null, 1, 1.0], const <Object?>[const <double>[1], const <int>[1], null],
];
const List<List<double>> constantRows = [[1], [2, 0.5], [], [-0], [9007199254740992], [6], [7], [8, -8]];
const List<Object?> constant = [
  1, 1.0, three, large, null, <double>[1, -0, three], <num>[1, three, large], 9007199254740993, -0.0, true, //
  [1, [2.0, [3, null]]],
];
const List<double> constantDoubles = [1, three, -0, 0.5, 9223372036854775808, -1, 2, 1e-300, 5];

void main() {
  show('doubles', doubles());
  show('nullables', nullables());
  show('numbers', numbers());
  show('maybeNumbers', maybeNumbers());
  show('objects', objects());
  show('ints', ints());
  show('bools', bools());
  show('rows', rows());
  show('mixed', mixed());
  show('constantRows', constantRows);
  show('constant', constant);
  show('constantDoubles', constantDoubles);

  // Each evaluation gives a new list, and a constant one is always the same.
  final a = doubles()..[0] = 42..add(6);
  print('${a.first} ${a.last} ${doubles().first} ${identical(doubles(), doubles())}');
  final r = rows()..first[0] = 42;
  print('${r.first} ${rows().first}');
  final m = numbers()..[1] = 7;
  print('${m[1].runtimeType} ${numbers()[1].runtimeType}');
  print(identical(mixed()[3], mixed()[3]));
  print(identical(mixed()[3], const <double>[1.0, -0.0, 2.5]));
  print(identical(mixed()[5], mixed()[5]));
  print(identical(constant[5], const <double>[1.0, -0.0, 3.0]));
  print(identical(const <num>[1, 2], const <num>[1.0, 2]));
  // The storage takes what its type allows, and no more.
  final List<num> wider = doubles();
  try {
    wider[0] = 1;
    print('stored');
  } on TypeError {
    print('an int is no element of a List<double>');
  }
  var sum = 0.0;
  for (final v in constantDoubles) sum += v / 4;
  for (final v in doubles()) sum -= v / 4;
  print(sum);
}
