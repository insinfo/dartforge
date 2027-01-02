import 'dart:async';

extension type Id(String v) {
  String twice([int times = 2]) => '$v' * times;
}

extension type Box<T>(List<T> v) {}

extension Shown on Id {
  String shown() => 'shown $v';
}

Id kept = Id('a');
List<Id> many = [Id('a')];

String f(Id x) => '${x.v}';
String g(Id x, [int b = 1]) => '${x.v} $b';
String first(List<Id> x) => '${x.first.v}';
String box(Box<int> x) => '${x.v}';
Id made() => Id('a');
String number(int x) => 'number2 $x';

String now() =>
    '${f(Id('a'))} ${g(Id('a'))} ${first([Id('a')])} ${box(Box([1]))} '
    '${made().v} ${Id('a').twice()} ${Id('a').shown()} ${kept.v} ${many.first.v}';

final saved = <String, Object? Function()>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  print('v2 ${out.join(', ')}; ${now()}');
}
