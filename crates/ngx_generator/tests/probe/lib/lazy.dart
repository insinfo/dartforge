import 'package:ngx_next/core.dart';

@Component(selector: 'lazy-box', template: 'lazy')
class LazyBox {}

@Pipe(name: 'lazy')
class LazyPipe {
  String transform(String v) => v;
}
