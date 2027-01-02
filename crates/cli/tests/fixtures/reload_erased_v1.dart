// The extension types of the first version have another representation in the second.
import 'dart:async';

extension type Id(int v) {
  String twice([int times = 2]) => '$v' * times;
}

extension type Box<T>(T v) {}

extension type Number(int v) {}

extension Shown on Id {
  String shown() => 'shown $v';
}

Id kept = Id(1);
List<Id> many = [Id(1)];

String f(Id x) => '${x.v}';
String g(Id x, [int b = 1]) => '${x.v} $b';
String first(List<Id> x) => '${x.first.v}';
String box(Box<int> x) => '${x.v}';
Id made() => Id(1);
String number(Number x) => 'number ${x.v}';

String now() => '${f(Id(1))} ${g(Id(1))} ${first([Id(1)])} ${box(Box(1))} '
    '${made().v} ${Id(1).twice()} ${Id(1).shown()} ${kept.v} ${many.first.v}';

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
  saved['f'] = () => f(Id(1));
  saved['g'] = () => g(Id(1));
  saved['first'] = () => first([Id(1)]);
  saved['box'] = () => box(Box(1));
  saved['made'] = () => made().v;
  saved['twice'] = () => Id(1).twice();
  saved['shown'] = () => Id(1).shown();
  saved['kept'] = () => kept.v;
  saved['many'] = () => many.first.v;
  saved['number'] = () => number(Number(1));
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  print('v1 ${out.join(', ')}; ${now()}');
}
