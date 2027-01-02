# H61: two asynchronous actions started in the same turn, every pair: the order in which their steps interleave
import itertools
A={ # name: body of an async function with `l` the log and `n` the name; each step logs
'fv':"await Future.value(1); l('$n.1'); await Future.value(2); l('$n.2');",
'fsync':"await Future.sync(() => 1); l('$n.1'); await Future.sync(() async => 2); l('$n.2');",
'nul':"await null; l('$n.1'); await 3; l('$n.2');",
'micro':"await Future.microtask(() => l('$n.m')); l('$n.1'); await null; l('$n.2');",
'call':"Future<int> g() async { l('$n.g'); return 1; } await g(); l('$n.1'); await g(); l('$n.2');",
'callfut':"Future<int> g() async { l('$n.g'); return Future.value(1); } await g(); l('$n.1'); await g(); l('$n.2');",
'calldeep':"Future<int> h() async => 1; Future<int> g() async => h(); Future<int> k() async => await g(); await k(); l('$n.1'); await g(); l('$n.2');",
'then':"await Future.value(1).then((x) { l('$n.t'); return x; }).then((x) => l('$n.u')); l('$n.1'); await null; l('$n.2');",
'thenfut':"await Future.value(1).then((x) => Future.value(x)).then((x) => l('$n.u')); l('$n.1');",
'err':"try { await Future.error('e'); } catch (e) { l('$n.c'); } await null; l('$n.1');",
'errcall':"Future<int> g() async { throw 'e'; } try { await g(); } catch (e) { l('$n.c'); } finally { l('$n.f'); } l('$n.1');",
'errlate':"Future<int> g() async { await null; throw 'e'; } await g().catchError((e) { l('$n.c'); return 1; }); l('$n.1');",
'when':"await Future.value(1).whenComplete(() => l('$n.w')); l('$n.1'); await Future.value(1).whenComplete(() => Future.value(2)); l('$n.2');",
'wait':"await Future.wait([Future.value(1), () async { l('$n.a'); await null; l('$n.b'); return 1; }()]); l('$n.1');",
'any':"await Future.any([Future(() => 1), Future.value(2)]); l('$n.1');",
'rec':"await (Future.value(1), Future.value('a')).wait; l('$n.1'); await [Future.value(1)].wait; l('$n.2');",
'comp':"final c = Completer<int>(); scheduleMicrotask(() { l('$n.s'); c.complete(1); l('$n.d'); }); await c.future; l('$n.1');",
'compsync':"final c = Completer<int>.sync(); c.future.then((_) => l('$n.t')); scheduleMicrotask(() { l('$n.s'); c.complete(1); l('$n.d'); }); await c.future; l('$n.1');",
'compfut':"final c = Completer<int>(); c.complete(Future.value(1)); l('$n.${c.isCompleted}'); await c.future; l('$n.1');",
'comperr':"final c = Completer<int>(); c.future.ignore(); c.completeError('x'); try { await c.future; } catch (_) { l('$n.c'); }",
'synf':"await SynchronousFutureLike(l, n); l('$n.1'); await SynchronousFutureLike(l, n); l('$n.2');",
'gen':"Stream<int> g() async* { l('$n.g'); yield 1; l('$n.h'); yield 2; } await for (final x in g()) { l('$n.$x'); } l('$n.e');",
'genaw':"Stream<int> g() async* { await null; yield 1; await null; yield 2; } await for (final x in g()) { await null; l('$n.$x'); } l('$n.e');",
'genstar':"Stream<int> h() async* { yield 1; yield 2; } Stream<int> g() async* { yield* h(); l('$n.m'); yield* Stream.value(3); } await for (final x in g()) { l('$n.$x'); } l('$n.e');",
'genbrk':"Stream<int> g() async* { try { yield 1; yield 2; } finally { l('$n.f'); await null; l('$n.g'); } } await for (final x in g()) { l('$n.$x'); break; } l('$n.e');",
'generr':"Stream<int> g() async* { yield 1; throw 'e'; } try { await for (final x in g()) { l('$n.$x'); } } catch (e) { l('$n.c'); }",
'iter':"await for (final x in Stream.fromIterable([1, 2])) { l('$n.$x'); } l('$n.e');",
'futs':"await for (final x in Stream.fromFutures([Future.value(1), Future.value(2)])) { l('$n.$x'); } l('$n.e');",
'ctl':"final c = StreamController<int>(onListen: () => l('$n.ol'), onCancel: () => l('$n.oc')); c.add(1); c.add(2); l('$n.cl'); c.close().then((_) => l('$n.cd')); await for (final x in c.stream) { l('$n.$x'); } l('$n.e');",
'ctlsync':"final c = StreamController<int>(sync: true); final s = c.stream.listen((x) => l('$n.$x'), onDone: () => l('$n.d')); c.add(1); l('$n.a'); await null; c.add(2); await c.close(); l('$n.e'); await s.cancel(); l('$n.x');",
'bcast':"final c = StreamController<int>.broadcast(); c.stream.listen((x) => l('$n.a$x')); c.stream.map((x) => x * 2).listen((x) => l('$n.b$x')); c.add(1); c.add(2); await c.close(); l('$n.e');",
'strans':"l('$n.${await Stream.fromIterable([1, 2, 3]).where((x) => x != 2).map((x) => x + 1).toList()}'); l('$n.${await Stream.fromIterable([1, 2]).asyncMap((x) async => x).first}');",
'pause':"final s = Stream.fromIterable([1, 2]).listen((x) => l('$n.$x'), onDone: () => l('$n.d')); s.pause(Future.value(1).then((_) => l('$n.p'))); await s.asFuture(); l('$n.e');",
'multi':"await for (final x in Stream<int>.multi((c) { c.add(1); c.addSync(2); c.close(); })) { l('$n.$x'); } l('$n.e');",
'siter':"final i = StreamIterator(Stream.fromIterable([1, 2])); while (await i.moveNext()) { l('$n.${i.current}'); } await i.cancel(); l('$n.e');",
'timer':"await Future(() => l('$n.f')); l('$n.1'); await Future.delayed(Duration.zero, () => l('$n.g')); l('$n.2');",
'timerrun':"Timer.run(() => l('$n.r')); scheduleMicrotask(() => l('$n.s')); await Future.delayed(const Duration(milliseconds: 1)); l('$n.2');",
'timeout':"try { await Completer<int>().future.timeout(Duration.zero); } on TimeoutException { l('$n.t'); } l('$n.${await Future.value(1).timeout(const Duration(seconds: 1))}');",
'zone':"await runZoned(() async { await null; l('$n.z${Zone.current[#a]}'); }, zoneValues: {#a: 1}); l('$n.1');",
'guard':"final c = Completer<void>(); runZonedGuarded(() { Future.error('e'); scheduleMicrotask(() => throw 'm'); }, (e, _) { l('$n.$e'); if (e == 'm') c.complete(); }); await c.future; l('$n.1');",
'dowh':"var k = 0; await Future.doWhile(() async { l('$n.$k'); return ++k < 3; }); l('$n.e'); await Future.forEach([1, 2], (x) => l('$n.x$x')); l('$n.g');",
'asst':"final f = Future.value(1).asStream(); await for (final x in f) l('$n.$x'); l('$n.e'); unawaited(Future.value(3).then((x) => l('$n.$x')));",
}
L=["import 'dart:async';","class SynchronousFutureLike implements Future<int> { SynchronousFutureLike(this.l, this.n); final void Function(String) l; final String n; @override Future<R> then<R>(FutureOr<R> Function(int) f, {Function? onError}) { l('$n.then'); return Future.value(f(5)); } @override noSuchMethod(i) => throw 'nsm'; }"]
names=list(A)
for a in names: L.append(f"Future<void> {a}_(void Function(String) l, String n) async {{ {A[a]} }}")
L.append("final all = <String, Future<void> Function(void Function(String), String)>{"+', '.join(f"'{a}': {a}_" for a in names)+"};")
L.append("""void main() async {
  for (final MapEntry(key: x, value: f) in all.entries) {
    for (final MapEntry(key: y, value: g) in all.entries) {
      final b = StringBuffer(); void l(String s) { b.write(s); b.write(' '); }
      final p = f(l, 'a').then((_) => l('A')), q = g(l, 'b').then((_) => l('B')); l('-');
      await p; await q; await Future.delayed(Duration.zero); print('$x $y: $b');
    }
  }
}""")
open('t/H61.dart','w').write('\n'.join(L)+'\n'); print(len(names)**2)
