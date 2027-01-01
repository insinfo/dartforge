import 'dart:async';

enum Color { green, blue, red }

enum Size {
  small('s', false),
  big('B', true);

  final bool hot;
  final String label;
  final int width;
  const Size(this.label, this.hot) : width = (hot ? 9 : 8);
}

/// A value that comes back is another object.
final back = Color.blue;

/// A constant class whose default value and field initializer change.
class Mark {
  final int x;
  final String kind = 'K';
  const Mark([this.x = 1]);
  static const all = <Mark>[Mark(7), Mark()];
  @override
  String toString() => '$kind$x';
}

const names = <String>['c'];
const byName = <String, int>{'c': 3};
const mark = Mark(7);
const text = '1-$ratio';
const ratio = 3.5;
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
      'v6 $names $byName $mark $text $ratio ${Mark.all} ${const Mark()} $nested '
      '${withDefaults()} | $oldNames $oldMark ${identical(oldMark, mark)} '
      '${identical(oldFirst, const Mark(1))} ${identical(const Mark(), const Mark(1))} '
      '| $color ${color.index} ${color == Color.red} ${Color.values} '
      '${identical(Color.values[color.index], color)} $oldColors '
      '| $size ${size.index} ${size.label} ${size.width} ${sizes[Size.big]} ${sizes.length} '
      '${switch (size) {
    Size.big => 'big',
    _ => 'other'
  }} ${Size.values.byName('big').label} '
      '| $last ${last.index} ${last.name} ${size.hot} ${identical(oldColors.last, Color.values[1])} $back ${back.index}');
}
