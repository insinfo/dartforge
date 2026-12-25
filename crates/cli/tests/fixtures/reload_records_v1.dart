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

void tick() {
  print('v1 $point ${point.y} ${seen.contains((x: 1, y: 'two'))}');
}
