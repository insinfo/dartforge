// An immediate `kill` ends an isolate inside a long loop with a fixed bound (N147),
// and the chunks between two safepoints do not change the iterations.
import 'dart:async';
import 'dart:isolate';
import 'dart:typed_data';

const many = 40000000000;
var sink = 0;

void literal(int n) {
  var x = 1;
  for (var i = 0; i < 40000000000; i++) {
    x = x * 31 + i;
  }
  sink = x;
}

void local(int n) {
  var x = 1;
  for (var i = 0; i < n; i++) {
    x = x * 31 + i;
  }
  sink = x;
}

void downwards(int n) {
  var x = 1;
  for (var i = 40000000000; i >= 7; i -= 3) {
    x = x * 31 + i;
  }
  sink = x;
}

void nested(int n) {
  var x = 1;
  for (var j = 0; j < 1000000; j++) {
    for (var i = 0; i < 40000; i++) {
      x = x * 31 + i;
    }
  }
  sink = x;
}

void typed(int n) {
  final a = Float64List(1 << 20), b = Float64List(1 << 20);
  for (var j = 0; j < 1000000; j++) {
    for (var i = 0; i < a.length; i++) {
      a[i] = b[i] + j;
    }
  }
  sink = a[7].toInt();
}

void list(int n) {
  final a = List.filled(1 << 20, 1);
  var x = 1;
  for (var j = 0; j < 1000000; j++) {
    for (var i = 0; i < a.length; i++) {
      x += a[i] ^ j;
    }
  }
  sink = x;
}

int step(int x) => x.isEven ? x ~/ 2 : 3 * x + 1;

void calls(int n) {
  var x = 27;
  for (var i = 0; i < n; i++) {
    x = step(x) + 1;
  }
  sink = x;
}

void start((SendPort, void Function(int)) work) {
  work.$1.send('go');
  work.$2(many);
  work.$1.send('end');
}

Future<void> killed(String name, void Function(int) body) async {
  final port = ReceivePort();
  final isolate =
      await Isolate.spawn(start, (port.sendPort, body), onExit: port.sendPort);
  final log = [];
  await for (final message in port) {
    if (message == null) break;
    log.add(message);
    isolate.kill(priority: Isolate.immediate);
  }
  port.close();
  print('$name $log');
}

@pragma('vm:never-inline')
List<int> trips(int first, int bound) {
  var up = 0, upTo = 0, by3 = 0, down = 0, downTo = 0, stopped = -1, odd = 0;
  for (var i = first; i < bound; i++) {
    up += i ^ 5;
  }
  for (var i = first; i <= 200000; i += 7) {
    upTo += i ^ 5;
  }
  for (var i = first; i < 200001; i += 3) {
    by3++;
  }
  for (var i = bound; i > first; i--) {
    down += i ^ 5;
  }
  for (var i = bound; i >= 3; i -= 5) {
    downTo++;
  }
  for (var i = first; i < bound; i++) {
    if (i == 65536 + 9) {
      stopped = i;
      break;
    }
  }
  for (var i = first; i < bound; i++) {
    if (i.isEven) continue;
    odd++;
  }
  return [up, upTo, by3, down, downTo, stopped, odd];
}

@pragma('vm:never-inline')
List<int> limits(int max, int min) {
  var up = 0, down = 0, none = 0;
  for (var i = max - 100000; i < max; i++) {
    up++;
  }
  for (var i = min + 100000; i > min; i--) {
    down++;
  }
  for (var i = max; i < min; i++) {
    none++;
  }
  for (var i = min; i > max; i--) {
    none++;
  }
  return [up, down, none];
}

@pragma('vm:never-inline')
List<num> lists(int n) {
  final a = Float64List(n), b = Float32List(n), c = List.generate(n, (i) => i);
  for (var i = 0; i < n; i++) {
    a[i] = i * 0.5;
    b[i] = i.toDouble();
  }
  var x = 0.0, y = 0, tasks = <int Function()>[];
  for (var i = 0; i < a.length; i++) {
    x += a[i] + b[i];
  }
  for (var i = 0; i < c.length; i++) {
    y += c[i] * 3;
  }
  for (var i = 0; i < n; i++) {
    if (i % 65536 == 1) tasks.add(() => i);
  }
  return [x, y, for (final t in tasks) t()];
}

Future<int> suspended(int n) async {
  var x = 0;
  for (var i = 0; i < n; i++) {
    x += i;
    if (i % 1000 == 0) await null;
  }
  return x;
}

Future<void> main() async {
  for (final n in [0, 1, 1023, 1024, 1025, 65535, 65536, 65537, 131073]) {
    print([n, trips(0, n), trips(-70000, n - 3)]);
  }
  print(limits(0x7fffffffffffffff, -0x8000000000000000));
  for (final n in [0, 3, 65536, 65537, 140000]) {
    print(lists(n));
  }
  print(await suspended(3001));
  await killed('literal', literal);
  await killed('local', local);
  await killed('downwards', downwards);
  await killed('nested', nested);
  await killed('typed', typed);
  await killed('list', list);
  await killed('calls', calls);
}
