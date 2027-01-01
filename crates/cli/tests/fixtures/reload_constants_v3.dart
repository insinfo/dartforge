import 'dart:async';

enum Color { blue, red }

enum Size {
  big('B', true),
  last('L', false),
  small('S', true),
  tiny('T', false);

  final bool hot;
  final String label;
  final int width;
  const Size(this.label, this.hot) : width = (hot ? 5 : 6);
}

/// A constant class whose default value and field initializer change.
class Mark {
  final int x;
  final String kind = 'k';
  const Mark([this.x = 3]);
  static const all = <Mark>[];
  @override
  String toString() => '$kind$x';
}

const names = <String>[];
const byName = <String, int>{};
const mark = Mark(7);
const text = '3-$ratio';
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
      'v3 $names $byName $mark $text $ratio ${Mark.all} ${const Mark()} $nested '
      '${withDefaults()} | $oldNames $oldMark ${identical(oldMark, mark)} '
      '${identical(oldFirst, const Mark(1))} ${identical(const Mark(), const Mark(3))} '
      '| $color ${color.index} ${color == Color.red} ${Color.values} '
      '${identical(Color.values[color.index], color)} $oldColors '
      '| $size ${size.index} ${size.label} ${size.width} ${sizes[Size.big]} ${sizes.length} '
      '${switch (size) {
    Size.big => 'big',
    _ => 'other'
  }} ${Size.values.byName('big').label} '
      '| $last ${last.index} ${last.name} ${size.hot}');
}
