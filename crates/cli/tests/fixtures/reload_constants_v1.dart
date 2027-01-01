import 'dart:async';

enum Color { red, blue }

enum Size {
  small('s', 1),
  big('b', 2),
  last('l', 3);

  final String label;
  final num width;
  const Size(this.label, this.width);
}

/// A constant class whose default value and field initializer change.
class Mark {
  final int x;
  final String kind = 'k';
  const Mark([this.x = 1]);
  static const all = <Mark>[mark, Mark(1)];
  @override
  String toString() => '$kind$x';
}

const names = <String>['a'];
const byName = <String, int>{'a': 1};
const mark = Mark(7);
const text = '1-$ratio';
const ratio = 1.5;
const nested = [mark, Size.big];

/// What the program keeps from the first generation.
final kept = [Color.red, Size.big, Size.values.last];
final oldNames = names, oldMark = mark, oldFirst = const Mark(1);
final oldColors = Color.values;
final sizes = {Size.small: 's', Size.big: 'b'};

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String withDefaults([List<String> a = names, Mark b = mark]) => '$a $b';

void tick() {
  final color = kept.first as Color, size = kept[1] as Size;
  final last = kept.last as Enum;
  print(
      'v1 $names $byName $mark $text $ratio ${Mark.all} ${const Mark()} $nested '
      '${withDefaults()} | $oldNames $oldMark ${identical(oldMark, mark)} '
      '${identical(oldFirst, const Mark(1))} ${identical(const Mark(), const Mark(1))} '
      '| $color ${color.index} ${color == Color.red} ${Color.values} '
      '${identical(Color.values[color.index], color)} $oldColors '
      '| $size ${size.index} ${size.label} ${size.width} ${sizes[Size.big]} ${sizes.length} '
      '${switch (size) {
    Size.big => 'big',
    _ => 'other'
  }} ${Size.values.byName('big').label} '
      '| $last ${last.index} ${last.name}');
}
