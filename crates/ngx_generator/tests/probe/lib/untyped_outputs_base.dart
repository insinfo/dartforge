import 'dart:async';

import 'package:ngx_next/core.dart';

class CustomEmitter extends EventEmitter<int> {}

OutputEmitterRef<int> make() => throw UnimplementedError();

@Component(
  selector: 'emitter-cmp',
  template: '',
  outputs: ['listed', 'getter: renamed', 'click', 'missing', 'focus'],
)
class Emitter {
  final listed = EventEmitter<int>();
  Stream<String> get getter => throw UnimplementedError();
  final click = CustomEmitter();
  late CustomEmitter missing;
  final focus = make();
  @Output()
  final CustomEmitter typed = CustomEmitter();
  @Output()
  final emitter = EventEmitter<int>();
  @Output()
  final custom = CustomEmitter();
  @Output()
  late final untyped = getter;
  @Output('change')
  late final mapped = listed.map((e) => e);
  @Output()
  final made = make();
}

@Directive(selector: '[ctl]')
class Ctl {
  @Input()
  Object? value;
  @Output()
  final valueChange = CustomEmitter();
  @Output()
  final touch = CustomEmitter();
}
