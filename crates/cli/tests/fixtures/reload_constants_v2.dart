import 'dart:async';

enum Color { alpha, red, blue }

enum Size {
  tiny('t', 0),
  small('S', 10),
  big('B', 20),
  last('L', 30);

  final String label;
  final num width;
  const Size(this.label, this.width);
}

/// A constant class whose default value and field initializer change.
class Mark {
  final int x;
  final String kind = 'k';
  const Mark([this.x = 2]);
  static const all = <Mark>[mark, Mark(1), Mark(3)];
  @override
  String toString() => '$kind$x';
}

const names = <String>['a', 'b'];
const byName = <String, int>{'a': 1, 'b': 2};
const mark = Mark(8);
const text = '2-$ratio';
const ratio = 2.5;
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
      'v2 $names $byName $mark $text $ratio ${Mark.all} ${const Mark()} $nested '
      '${withDefaults()} | $oldNames $oldMark ${identical(oldMark, mark)} '
      '${identical(oldFirst, const Mark(1))} ${identical(const Mark(), const Mark(2))} '
      '| $color ${color.index} ${color == Color.red} ${Color.values} '
      '${identical(Color.values[color.index], color)} $oldColors '
      '| $size ${size.index} ${size.label} ${size.width} ${sizes[Size.big]} ${sizes.length} '
      '${switch (size) {
    Size.big => 'big',
    _ => 'other'
  }} ${Size.values.byName('big').label} '
      '| $last ${last.index} ${last.name}');
}
