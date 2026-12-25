// An unlabeled `break` or `continue` inside a loop of a `case` leaves or
// continues that loop, not the `switch`, in every form of `switch`; an
// unlabeled `continue` in a `switch` inside another continues their loop.

import 'dart:async';

enum Color { red, green }

final log = <String>[];

void patterns(Object value) {
  switch (value) {
    case int():
      for (var i = 0; i < 3; i++) {
        log.add('for $i');
        break;
      }
      var w = 0;
      while (true) {
        if (++w > 2) break;
        log.add('while $w');
      }
      var d = 0;
      do {
        d++;
        if (d == 2) break;
      } while (d < 5);
      log.add('do $d');
      for (final x in [1, 2, 3]) {
        if (x == 2) break;
        log.add('in $x');
      }
      for (var i = 0; i < 3; i++) {
        if (i == 1) continue;
        log.add('continue $i');
      }
      log.add('case int');
    case String s when s.isNotEmpty:
      for (final c in s.split('')) {
        if (c == 'b') break;
        log.add('char $c');
      }
      log.add('case string');
    default:
      log.add('default');
  }
  log.add('end');
}

void nested(Object value, Object inner) {
  switch (value) {
    case int():
      switch (inner) {
        case String():
          for (var i = 0; i < 2; i++) {
            break;
          }
          log.add('inner string');
          break;
        default:
          log.add('inner default');
      }
      log.add('outer int');
    default:
      log.add('outer default');
  }
  log.add('nested end');
}

void insideLoop(List<Object> values) {
  for (final v in values) {
    switch (v) {
      case int n when n > 1:
        for (var i = 0; i < 3; i++) {
          if (i == 1) break;
          log.add('n $n i $i');
        }
        continue;
      case int():
        log.add('small');
        break;
      default:
        log.add('other');
    }
    log.add('after switch $v');
  }
}

void tryFinally(Object value) {
  switch (value) {
    case int():
      for (var i = 0; i < 3; i++) {
        try {
          if (i == 1) break;
          log.add('try $i');
        } finally {
          log.add('finally $i');
        }
      }
      log.add('after try');
    default:
      log.add('default');
  }
}

void caseLabels(Object value) {
  var jumps = 0;
  switch (value) {
    first:
    case int():
      for (var i = 0; i < 3; i++) {
        if (i == 1) break;
        log.add('labeled $i');
      }
      if (jumps++ == 0) continue second;
      log.add('first done');
    second:
    case String():
      for (var i = 0; i < 3; i++) {
        if (i == 1) break;
        log.add('second $i');
      }
      if (jumps < 2) continue first;
      log.add('second done');
  }
}

void constants(Color c) {
  switch (c) {
    case Color.red:
      for (var i = 0; i < 3; i++) {
        if (i == 1) break;
        log.add('red $i');
      }
      log.add('red done');
    case Color.green:
      log.add('green');
  }
}

void constantLabels(int c) {
  var count = 0;
  switch (c) {
    one:
    case 1:
      for (var i = 0; i < 3; i++) {
        if (i == 1) break;
        log.add('one $i');
      }
      if (count++ == 0) continue two;
      log.add('one done');
    two:
    case 2:
      while (true) {
        break;
      }
      log.add('two');
      if (count < 2) continue one;
  }
}

String expression(Object value) {
  var out = '';
  switch (value) {
    case [int a, ...]:
      for (var i = 0; i < a; i++) {
        if (i == 2) break;
        out += '$i';
      }
      out += '!';
    default:
      out = 'none';
  }
  return out;
}

Future<void> asynchronous(Object value) async {
  switch (value) {
    case int():
      for (var i = 0; i < 3; i++) {
        await null;
        if (i == 1) break;
        log.add('async $i');
      }
      await for (final x in Stream.fromIterable([1, 2, 3])) {
        if (x == 2) break;
        log.add('await for $x');
      }
      log.add('async case');
    default:
      log.add('async default');
  }
  log.add('async end');
}

Iterable<String> generator(Object value) sync* {
  switch (value) {
    case int():
      for (var i = 0; i < 3; i++) {
        if (i == 1) break;
        yield 'gen $i';
      }
      yield 'gen case';
    default:
      yield 'gen default';
  }
  yield 'gen end';
}

void closures(Object value) {
  switch (value) {
    case int():
      void f() {
        for (var i = 0; i < 3; i++) {
          if (i == 1) break;
          log.add('closure $i');
        }
      }
      f();
      log.add('closure case');
    default:
      log.add('closure default');
  }
}

// `continue` from a `switch` with case labels inside another one: it
// continues the loop around both.
void continueThroughSwitches() {
  var guard = 0;
  for (var i = 0; i < 2; i++) {
    switch (i) {
      case 0:
        if (++guard > 3) {
          log.add('looped');
          break;
        }
        switch (10) {
          case 10:
            log.add('cont $i');
            continue;
          inner:
          case 20:
            log.add('inner');
        }
        log.add('after inner');
      outer:
      case 1:
        log.add('case1 $i');
    }
  }
  for (var i = 0; i < 2; i++) {
    switch (i as Object) {
      case int() when i == 0:
        switch ('x' as Object) {
          case String():
            log.add('pattern cont $i');
            continue;
          second:
          case int():
            log.add('pattern inner');
        }
        log.add('pattern after inner');
      again:
      case int():
        log.add('pattern case $i');
    }
  }
}

Future<void> main() async {
  patterns(1);
  patterns('abc');
  nested(1, 'x');
  insideLoop([3, 1, 'x']);
  tryFinally(1);
  caseLabels(1);
  constants(Color.red);
  constantLabels(1);
  log.add(expression([3]));
  await asynchronous(1);
  log.addAll(generator(1));
  closures(1);
  continueThroughSwitches();
  log.forEach(print);
}
