part of 'main.dart';

extension on double {
  static int count = 10;
  static late final String first = 'first of double';
  static const word = 'a word of double';

  String show() => 'double $this ${++count}';
  String get what => 'double $first $word';
  set value(int v) => print('double = $v');
  String call(int n) => 'double($n)';
  Object Function() get closure => () => 'closure of double $this';
}

extension on List<int> {
  static int count = 100;

  String show() => 'list $this ${++count}';
  String get what => 'list';
  String operator %(int n) => 'list % $n';
}
