import 'package:ngx_next/core.dart';

import 'transforms.dart';

@Directive(
  selector: '[lazy]',
  hostDirectives: [
    HostDirective(Transforms, inputs: ['parsed: a'])
  ],
)
class LazyDirective {}

@Directive(selector: '[eager]')
class EagerDirective {}
