// prefer-inline / identity guard: arguments whose evaluation suspends
// (`await`) between a plain-name argument and the body, inside an async
// body lowered to a state machine; and inlined calls inside a recursive
// local function, where each activation needs its own temporaries.

@pragma('dart2js:prefer-inline')
bool both(bool a, bool b) => a && b;

@pragma('dart2js:prefer-inline')
bool firstThenCall(bool a, bool Function() f) => a && f();

bool same(Object? a, Object? b) {
  if (identical(a, b)) return true;
  return false;
}

Future<bool> flip(void Function() effect) async {
  await Future<void>.delayed(Duration.zero);
  effect();
  return true;
}

class Holder {
  bool on = true;
  Future<String> run() async {
    final r1 = both(on, await flip(() => on = false));
    on = true;
    final r2 = same(on, await flip(() => on = false));
    return '$r1 $r2 $on';
  }
}

Future<void> asyncPart() async {
  var x = true;
  final r1 = both(x, await flip(() => x = false));
  print(['await both', r1, x]);
  x = true;
  final r2 = same(x, await flip(() => x = false));
  print(['await same', r2, x]);
  var i = 0;
  var hits = 0;
  while (i < 3) {
    try {
      if (both(i.isEven, await flip(() => i += 10))) hits++;
    } finally {
      i -= 9;
    }
  }
  print(['loop', i, hits]);
  print(['holder', await Holder().run()]);
}

void main() {
  bool rec(int n) {
    final cur = n.isEven;
    if (n == 0) return cur;
    return both(cur, rec(n - 1) || true);
  }

  print(['rec', rec(5), rec(4)]);

  var depth = 0;
  bool rec2(int n) {
    depth = n;
    if (n == 0) return true;
    return same(depth, (rec2(n - 1) ? depth : -1));
  }

  print(['rec2', rec2(3), depth]);

  var y = true;
  print([
    'firstThenCall',
    firstThenCall(y, () {
      y = false;
      return true;
    }),
    y
  ]);
  asyncPart();
}
