// Diagnosis only (not part of ngx_next): steady-state per-operation times of
// the tree and largetable operations, many operations per sample so the
// timer resolution does not matter. Same POST protocol as main.dart.
import 'dart:convert';
import 'dart:js_interop';

import 'package:ngx_next/browser.dart';
import 'package:ngx_next/core.dart';
import 'package:web/web.dart' as web;

import '../components.dart';
import '../components.ngx.dart';

const _v1 = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K'];
const _v2 = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k'];

Future<Map<String, Object>> _case<C>(String name, ComponentDef<C> def, String tag, int ops,
    void Function(C c, ApplicationRef app, int i) op, {void Function(C c, ApplicationRef app)? setUp}) async {
  final app = await createApplication();
  final host = web.document.body!.appendChild(web.document.createElement(tag));
  final ref = app.bootstrap(def, hostElement: host);
  final c = ref.instance;
  setUp?.call(c, app);
  final samples = <double>[];
  for (var round = 0; round < _rounds; round++) {
    final sw = Stopwatch()..start();
    for (var i = 0; i < ops; i++) {
      op(c, app, i);
    }
    sw.stop();
    samples.add(sw.elapsedMicroseconds / ops);
  }
  ref.destroy();
  app.destroy();
  (host as web.Element).remove();
  // The first ones, in the order they ran, are before the code is optimized.
  final steady = samples.sublist(_warmup)..sort();
  return {'name': name, 'median': steady[steady.length ~/ 2], 'first': samples.first};
}

int _rounds = 25;
int _warmup = 5;

Future<void> main() async {
  final params = Uri.parse(web.window.location.href).queryParameters;
  _rounds = int.parse(params['iterations'] ?? '25');
  _warmup = int.parse(params['warmup'] ?? '5');
  final filter = params['filter'] ?? '';
  final results = <Map<String, Object>>[];
  Future<void> run(String name, Future<Map<String, Object>> Function() f) async {
    if (name.contains(filter)) results.add(await f());
  }

  await run('tree detect', () => _case<TreeRoot>('tree detect', TreeRootNgDef, 'tree-root', 200, (c, app, i) => app.tick(),
      setUp: (c, app) {
    c.data = buildTree(10, _v1);
    app.tick();
  }));
  await run('tree update', () => _case<TreeRoot>('tree update', TreeRootNgDef, 'tree-root', 40, (c, app, i) {
        c.data = buildTree(10, i.isEven ? _v2 : _v1);
        app.tick();
      }, setUp: (c, app) {
        c.data = buildTree(10, _v1);
        app.tick();
      }));
  await run('tree create+destroy', () => _case<TreeRoot>('tree create+destroy', TreeRootNgDef, 'tree-root', 10, (c, app, i) {
        c.data = buildTree(10, _v1);
        app.tick();
        c.data = null;
        app.tick();
      }));
  await run('table update', () => _case<LargeTableComponent>('table update', LargeTableComponentNgDef, 'largetable', 20,
          (c, app, i) {
        c.data = buildTable(200, 40, i.isEven ? 'B' : 'A');
        app.tick();
      }, setUp: (c, app) {
        c.data = buildTable(200, 40, 'A');
        app.tick();
      }));
  await run('table detect', () => _case<LargeTableComponent>('table detect', LargeTableComponentNgDef, 'largetable', 50,
          (c, app, i) => app.tick(), setUp: (c, app) {
        c.data = buildTable(200, 40, 'A');
        app.tick();
      }));
  await run('table create+destroy', () => _case<LargeTableComponent>(
          'table create+destroy', LargeTableComponentNgDef, 'largetable', 4, (c, app, i) {
        c.data = buildTable(200, 40, 'A');
        app.tick();
        c.data = const [];
        app.tick();
      }));
  // The keyed rows of the js-framework-benchmark (1k rows): the change of
  // one row and the change detection of the other 999.
  void rows(JsBenchmarkApp c, ApplicationRef app) {
    c.run();
    app.tick();
  }

  await run('rows select', () => _case<JsBenchmarkApp>('rows select', JsBenchmarkAppNgDef, 'js-bench', 200,
      (c, app, i) {
        c.select(c.data[1 + i % 2].id);
        app.tick();
      }, setUp: rows));
  await run('rows swap', () => _case<JsBenchmarkApp>('rows swap', JsBenchmarkAppNgDef, 'js-bench', 200,
      (c, app, i) {
        c.swapRows();
        app.tick();
      }, setUp: rows));
  await run('rows remove', () => _case<JsBenchmarkApp>('rows remove', JsBenchmarkAppNgDef, 'js-bench', 100,
      (c, app, i) {
        final r = c.data[3];
        c.delete(r.id);
        app.tick();
        if (i == 0 && web.document.querySelectorAll('js-bench tbody tr').length != 999) {
          throw StateError('remove did not render');
        }
        c.data.insert(3, r);
        app.tick();
      }, setUp: rows));
  await run('rows detect', () => _case<JsBenchmarkApp>('rows detect', JsBenchmarkAppNgDef, 'js-bench', 200,
      (c, app, i) => app.tick(), setUp: rows));
  for (final r in results) {
    web.console.log('${r['name']}: ${r['median']} us'.toJS);
  }
  await web.window
      .fetch('/results'.toJS, web.RequestInit(method: 'POST', body: jsonEncode({'results': results}).toJS))
      .toDart;
}
