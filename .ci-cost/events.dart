import 'dart:async'; import 'dart:isolate';
Future<void> main(List<String> a) async {
  final n = int.parse(a[1]); final done = Completer<int>(); var c = 0;
  switch (a[0]) {
    case 'run': void f() { if (++c == n) done.complete(c); else Timer.run(f); } Timer.run(f);
    case 'burst': for (var i = 0; i < n; i++) Timer.run(() { if (++c == n) done.complete(c); });
    case 'many': for (var i = 0; i < n; i++) Timer(Duration(milliseconds: 1 + i * 7919 % 50), () { if (++c == n) done.complete(c); });
    case 'cancel': for (var i = 0; i < n; i++) { final t = Timer(const Duration(seconds: 9), () {}); t.cancel(); c++; } done.complete(c);
    case 'cancel2': final keep = Timer(const Duration(seconds: 99), () {}); for (var i = 0; i < n; i++) { final t = Timer(const Duration(seconds: 9), () {}); t.cancel(); c++; } keep.cancel(); done.complete(c);
    case 'future': for (var i = 0; i < n; i++) c += await Future(() => 1); done.complete(c);
    case 'await': for (var i = 0; i < n; i++) c += await Future.value(1); done.complete(c);
    case 'timeout': for (var i = 0; i < n; i++) c += await Future(() => 1).timeout(const Duration(seconds: 5)); done.complete(c);
    case 'ping':
      final r = ReceivePort(); final iso = await Isolate.spawn(echo, r.sendPort); late SendPort s;
      r.listen((m) { if (m is SendPort) { s = m; s.send(0); } else if (++c == n) { done.complete(c); r.close(); iso.kill(priority: Isolate.immediate); } else s.send(c); });
    case 'self': final r = ReceivePort(); r.listen((m) { if (++c == n) { done.complete(c); r.close(); } }); for (var i = 0; i < n; i++) r.sendPort.send(i);
  }
  print(await done.future);
}
void echo(SendPort p) { final r = ReceivePort(); p.send(r.sendPort); r.listen(p.send); }
