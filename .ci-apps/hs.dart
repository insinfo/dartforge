import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:math';

int sink = 0;
const n = 1000;

void time(String name, int Function() f) {
  for (var i = 0; i < 3; i++) {
    sink ^= f();
  }
  var best = 1 << 30;
  for (var i = 0; i < 7; i++) {
    final w = Stopwatch()..start();
    sink ^= f();
    best = min(best, w.elapsedMicroseconds);
  }
  print('$name $best');
}

void maps<K>(String name, Map<K, int> Function() make, List<K> keys, List<K> others) {
  time('insert $name', () {
    var s = 0;
    for (var r = 0; r < 300; r++) {
      final m = make();
      for (var i = 0; i < keys.length; i++) {
        m[keys[i]] = i;
      }
      s += m.length;
    }
    return s;
  });
  final m = make();
  for (var i = 0; i < keys.length; i++) {
    m[keys[i]] = i;
  }
  time('rewrite $name', () {
    for (var r = 0; r < 600; r++) {
      for (var i = 0; i < keys.length; i++) {
        m[keys[i]] = i + r;
      }
    }
    return m.length;
  });
  time('read $name', () {
    var s = 0;
    for (var r = 0; r < 600; r++) {
      for (var i = 0; i < keys.length; i++) {
        s += m[keys[i]]!;
      }
    }
    return s;
  });
  time('miss $name', () {
    var s = 0;
    for (var r = 0; r < 600; r++) {
      for (var i = 0; i < others.length; i++) {
        if (m.containsKey(others[i])) s++;
      }
    }
    return s;
  });
  time('walk $name', () {
    var s = 0;
    for (var r = 0; r < 600; r++) {
      for (final v in m.values) {
        s += v;
      }
    }
    return s;
  });
}

void sets<K>(String name, Set<K> Function() make, List<K> keys, List<K> others) {
  time('set $name', () {
    var s = 0;
    for (var r = 0; r < 200; r++) {
      final m = make()..addAll(keys);
      for (var i = 0; i < keys.length; i++) {
        if (m.contains(keys[i])) s++;
        if (m.contains(others[i])) s++;
      }
    }
    return s;
  });
}

final class Item extends LinkedListEntry<Item> {
  final int v;
  Item(this.v);
}

Future<int> later(int x) async => x + 1;

Future<int> awaits() async {
  var s = 0;
  for (var i = 0; i < 20000; i++) {
    s += await later(i);
  }
  return s;
}

Future<int> stream() async {
  final c = StreamController<int>(sync: true);
  var s = 0;
  final done = c.stream.map((x) => x + 1).where((x) => x.isEven).listen((x) => s += x).asFuture<void>();
  for (var i = 0; i < 40000; i++) {
    c.add(i);
  }
  await c.close();
  await done;
  return s;
}

Future<void> later2(String name, Future<int> Function() f) async {
  for (var i = 0; i < 3; i++) {
    sink ^= await f();
  }
  var best = 1 << 30;
  for (var i = 0; i < 7; i++) {
    final w = Stopwatch()..start();
    sink ^= await f();
    best = min(best, w.elapsedMicroseconds);
  }
  print('$name $best');
}

void others() {
  time('StringBuffer', () {
    var s = 0;
    for (var r = 0; r < 100; r++) {
      final b = StringBuffer();
      for (var i = 0; i < 2000; i++) {
        b
          ..write(i)
          ..writeCharCode(65);
      }
      s += b.toString().length;
    }
    return s;
  });
  time('ListQueue', () {
    final q = ListQueue<int>();
    var s = 0;
    for (var r = 0; r < 300; r++) {
      for (var i = 0; i < n; i++) {
        q.add(i);
      }
      while (q.isNotEmpty) {
        s += q.removeFirst();
      }
    }
    return s;
  });
  time('SplayTreeMap', () {
    final m = SplayTreeMap<int, int>();
    var s = 0;
    for (var i = 0; i < 20000; i++) {
      m[(i * 7919) % 5003] = i;
      s += m[(i * 31) % 5003] ?? 0;
    }
    return s;
  });
  time('LinkedList', () {
    final l = LinkedList<Item>();
    for (var i = 0; i < 20000; i++) {
      l.add(Item(i));
    }
    var s = 0;
    for (var r = 0; r < 5; r++) {
      for (final x in l) {
        s += x.v;
      }
    }
    l.clear();
    return s;
  });
  final list = [for (var i = 0; i < n; i++) i];
  time('where map', () {
    var s = 0;
    for (var r = 0; r < 100; r++) {
      for (final x in list.where((x) => x.isEven).map((x) => x + 1)) {
        s += x;
      }
      s += list.map((x) => x * 2).toList().length;
    }
    return s;
  });
  time('sublist reversed', () {
    var s = 0;
    for (var r = 0; r < 200; r++) {
      for (final x in list.reversed.skip(3).take(900)) {
        s += x;
      }
    }
    return s;
  });
  final text = List.generate(200, (i) => 'key$i=${i * 3};').join();
  final re = RegExp(r'(\w+)=(\d+);');
  time('RegExp', () {
    var s = 0;
    for (var r = 0; r < 30; r++) {
      for (final m in re.allMatches(text)) {
        s += int.parse(m[2]!) + m.start;
      }
    }
    return s;
  });
  final json = jsonEncode([
    for (var i = 0; i < 300; i++) {'id': i, 'name': 'item $i', 'on': i.isEven, 'at': [i, i + 0.5]}
  ]);
  time('json', () {
    var s = 0;
    for (var r = 0; r < 5; r++) {
      s += jsonEncode(jsonDecode(json)).length;
    }
    return s;
  });
  final bytes = utf8.encode(json);
  time('utf8', () {
    var s = 0;
    for (var r = 0; r < 20; r++) {
      s += utf8.decode(bytes).length + utf8.encode(json).length;
    }
    return s;
  });
  time('Duration DateTime', () {
    var s = 0;
    final t = DateTime.utc(2024, 1, 2);
    for (var i = 0; i < 20000; i++) {
      s += t.add(Duration(minutes: i)).difference(t).inSeconds;
    }
    return s;
  });
  time('BigInt', () {
    var x = BigInt.one;
    for (var i = 1; i < 300; i++) {
      x = x * BigInt.from(i) + BigInt.two;
    }
    return x.bitLength;
  });
  time('Uri', () {
    var s = 0;
    for (var i = 0; i < 1000; i++) {
      s += Uri.parse('https://example.org:8080/a/b/$i?q=1&r=2#f').resolve('../c').path.length;
    }
    return s;
  });
  time('Random', () {
    final r = Random(7);
    var s = 0;
    for (var i = 0; i < 100000; i++) {
      s += r.nextInt(100);
    }
    return s;
  });
}

Future<void> main() async {
  final ints = [for (var i = 0; i < n; i++) i * 7], ints2 = [for (var i = 0; i < n; i++) i * 7 + 1];
  final doubles = [for (var i = 0; i < n; i++) i + 0.5], doubles2 = [for (var i = 0; i < n; i++) i + 0.25];
  final strings = [for (var i = 0; i < n; i++) 'key$i'], strings2 = [for (var i = 0; i < n; i++) 'other$i'];
  final objects = <Object>[for (var i = 0; i < n; i++) i % 3 == 0 ? i * 7 : 'key$i'];
  final objects2 = <Object>[for (var i = 0; i < n; i++) i % 3 == 0 ? i * 7 + 1 : 'other$i'];
  maps<int>('int', () => {}, ints, ints2);
  maps<double>('double', () => {}, doubles, doubles2);
  maps<String>('String', () => {}, strings, strings2);
  maps<Object>('Object', () => {}, objects, objects2);
  maps<int>('hash int', () => HashMap(), ints, ints2);
  sets<int>('int', () => {}, ints, ints2);
  sets<String>('String', () => {}, strings, strings2);
  sets<Object>('Object', () => {}, objects, objects2);
  others();
  await later2('await', awaits);
  await later2('stream', stream);
  print('sink ${sink == 12345}');
  print('END');
}
