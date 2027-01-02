// The extensions without a name of the files of one library are different ones, also when each
// is the first declaration of its file and the members have the same names.
part 'other.dart';

extension on String {
  static int count = 0;
  static late final String first = 'first of String';
  static const word = 'a word of String';

  String show() => 'String $this ${++count}';
  String get what => 'String $first $word';
  String operator %(int n) => 'String % $n';
  set value(int v) => print('String = $v');
  String call(int n) => 'String($n)';
  Object Function() get closure => () => 'closure of String $this';
}

extension Named on bool {
  String show() => 'bool $this';
}

void main() {
  for (var i = 0; i < 2; i++) {
    print(['a'.show(), 1.5.show(), true.show(), [1].show()]);
  }
  print(['a'.what, 1.5.what, [1].what]);
  print(['a' % 1, [1] % 2]);
  'a'.value = 1;
  1.5.value = 2;
  print(['a'(1), 1.5(2)]);
  print(['a'.closure(), 1.5.closure()]);
  final tearOffs = ['a'.show, 1.5.show, [1].show];
  print([for (final f in tearOffs) f()]);
}
