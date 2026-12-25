import 'dart:async';

/// Global state: live records whose shapes the next generation still has.
final point = (x: 1, y: 'two');
final Set<Object> seen = {point, (0, name: 'zero')};
var ticks = 0;

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) {
    ticks += 1;
    tick();
    if (ticks > 2000) t.cancel();
  });
}

/// Two shapes that sort before the ones of the first generation.
String describe(Object? record) => switch (record) {
  (a: final a) => 'a $a',
  (b: final b, c: final c) => 'bc $b $c',
  (x: final x, y: final y) => 'xy $x $y',
  _ => 'none',
};

void tick() {
  final kinds = [point, (a: 1), (b: 2, c: 3)].map(describe).join(', ');
  print('v2 $point ${point.y} ${seen.contains((x: 1, y: 'two'))} $kinds $seen');
}
