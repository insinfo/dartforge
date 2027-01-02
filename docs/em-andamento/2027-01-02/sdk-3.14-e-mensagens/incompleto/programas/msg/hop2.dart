// Between two variables of a closure, each scope that holds a variable of some function counts as
// a turn in the order of a message, also when the closure uses none of it.
import 'dart:isolate';

bool armed = false;
final log = <String>[];

class Key {
  Key(this.name);
  final String name;
  @override
  int get hashCode {
    if (armed) log.add(name);
    return 1;
  }
}

void keep(Object? x) {}
bool get yes => true;

class Loops {
  Loops(this.field);
  final Object field;

  Object receiver(Object b) {
    for (final c in [0]) {
      keep(() => c);
      for (final i in [b]) {
        return () => [this, i];
      }
    }
    return 0;
  }

  Object receiverAlone() {
    for (final c in [0]) {
      keep(() => c);
      return () => this;
    }
    return 0;
  }

  Object receiverOnly() => () => this;
}

final all = <String, Object Function(Object, Object)>{
  'no captured one between': (a, b) {
    for (final c in [0]) {
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'one of a sibling between': (a, b) {
    for (final c in [0]) {
      final y = [0];
      keep(() => y);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'declared after': (a, b) {
    for (final c in [0]) {
      for (final i in [b]) {
        if (yes) return () => [a, i];
      }
      var y = [0];
      keep(() => y);
    }
    return 0;
  },
  'in a closed block': (a, b) {
    for (final c in [0]) {
      {
        final y = [0];
        keep(() => y);
      }
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'in an open block': (a, b) {
    for (final c in [0]) {
      {
        final y = [0];
        keep(() => y);
        for (final i in [b]) {
          return () => [a, i];
        }
      }
    }
    return 0;
  },
  'before the first': (a, b) {
    for (final c in [0]) {
      keep(() => c);
      return () => a;
    }
    return 0;
  },
  'before the first, in the function': (a, b) {
    for (final c in [0]) {
      keep(() => c);
      return () => [a, b];
    }
    return 0;
  },
  'two before the first': (a, b) {
    for (final c in [0]) {
      keep(() => c);
      for (final i in [0]) {
        keep(() => i);
        return () => [a, b];
      }
    }
    return 0;
  },
  'two between': (a, b) {
    for (final c in [0]) {
      keep(() => c);
      for (final d in [1]) {
        keep(() => d);
        for (final i in [b]) {
          return () => [a, i];
        }
      }
    }
    return 0;
  },
  'a closure without variables': (a, b) => (() => (() => [a, b])())(),
  'the parameter of a closure': (a, b) => ((Object p) {
        keep(() => p);
        return () => [a, b];
      })(0),
  'the closure uses it only inside': (a, b) {
    for (final c in [0]) {
      for (final i in [b]) {
        final f = () => () => [a, i];
        return f();
      }
    }
    return 0;
  },
  'between, in a closure': (a, b) {
    for (final c in [0]) {
      keep(() => c);
      for (final i in [b]) {
        final f = () => () => [a, i];
        return f();
      }
    }
    return 0;
  },
  'a local function': (a, b) {
    for (final c in [0]) {
      Object g() => c;
      keep(g);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a local function that is only called': (a, b) {
    for (final c in [0]) {
      Object g() => c;
      keep(g());
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'an async closure': (a, b) {
    for (final c in [0]) {
      keep(() async => c);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a late variable': (a, b) {
    for (final c in [0]) {
      late final y = [c];
      keep(() => y);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a late variable that nobody captures': (a, b) {
    for (final c in [0]) {
      late final y = [c];
      keep(y);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'in an assert': (a, b) {
    for (final c in [0]) {
      assert((() => c)() is Object);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a catch': (a, b) {
    for (final c in [0]) {
      try {
        throw 1;
      } catch (e) {
        keep(() => e);
        for (final i in [b]) {
          return () => [a, i];
        }
      }
    }
    return 0;
  },
  'a case': (a, b) {
    for (final c in [0]) {
      switch (c) {
        case final e:
          keep(() => e);
          for (final i in [b]) {
            return () => [a, i];
          }
      }
    }
    return 0;
  },
  'this after a loop': (a, b) => Loops(a).receiver(b),
  'this alone, in a loop': (a, b) => Loops(a).receiverAlone(),
  'this alone': (a, b) => Loops(a).receiverOnly(),
  'variable of a for': (a, b) {
    for (var n = 0; n < 1; n++) {
      keep(() => n);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a while': (a, b) {
    while (yes) {
      final y = [0];
      keep(() => y);
      for (final i in [b]) {
        return () => [a, i];
      }
    }
    return 0;
  },
  'a list': (a, b) => [
        for (final c in [0]) ...[
          () => c,
          for (final i in [b]) () => [a, i]
        ]
      ].last,
  'the initializer of a late variable': (a, b) {
    for (final c in [0]) {
      late final x = switch (b) { final i when c == 0 => () => [a, i], _ => 0 };
      return (() => x)();
    }
    return 0;
  },
  'of a generic closure': (a, b) => (<S>() {
        keep(() => S);
        return () => [a, b];
      })<int>(),
  'of a generic closure that it uses': (a, b) => (<S>() => () => [a, <S>[], b])<int>(),
  'of a generic local function': (a, b) {
    Object f<S>(Object p) {
      for (final i in [b]) {
        return () => [a, <S>[], i];
      }
      return p;
    }

    return f<int>(0);
  },
  'of a sync*': (a, b) {
    Iterable<Object> f() sync* {
      for (final c in [0]) {
        keep(() => c);
        yield () => [a, b];
      }
    }

    return f().first;
  },
  'one variable': (a, b) => () => a,
  'one variable that changes': (a, b) {
    var x = a;
    for (final c in [0]) {
      keep(() => c);
      return () => x = [x];
    }
    return 0;
  },
  'many': (a, b) {
    for (final c in [0]) {
      final d = [1], e = [2], f = [3], g = [4], h = [5];
      for (final i in [0]) {
        keep(() => i);
        for (final j in [0]) {
          keep(() => j);
          return () => [c, d, e, f, g, h, a, b];
        }
      }
    }
    return 0;
  },
};

class Box {
  Box(this.x);
  final Object? x;
}

Future<void> main() async {
  Object m(String n) => {Key(n): 1};
  Object deep(String name, int boxes) {
    Object result = m(name);
    for (var i = 0; i < boxes; i++) {
      result = Box(result);
    }
    return result;
  }

  Future<String> order(Object closure) async {
    final port = ReceivePort();
    final message = [closure, for (var i = 1; i < 7; i++) deep('$i', i)];
    log.clear();
    armed = true;
    port.sendPort.send(message);
    await port.first;
    armed = false;
    return '$log';
  }

  for (final MapEntry(:key, :value) in all.entries) {
    print('$key: ${await order(value(m('a'), m('b')))}');
  }
}
