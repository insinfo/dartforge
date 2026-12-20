import 'dart:async';

import 'package:ngx_next/core.dart';

@Component(selector: 'child-one', template: '{{ label }}', exportAs: 'one')
class ChildOne implements OnChanges, OnInit, DoCheck, OnDestroy {
  @Input()
  String label = '';

  @Input('aliased')
  set other(int value) {}

  @Input(required: true, transform: booleanAttribute)
  bool on = false;

  @Output()
  final changed = EventEmitter<String>();

  @Output('renamed')
  final stream = StreamController<int>();

  void ngOnChanges(SimpleChanges changes) {}
  void ngOnInit() {}
  void ngDoCheck() {}
  void ngOnDestroy() {}
}

@Component(selector: 'child-two', template: '{{ value() }}')
class ChildTwo {
  final value = model('');
  final size = input(1, alias: 'width');
  final need = input.required<int>();
  final done = output<void>();
}

@Component(
  selector: 'children-probe',
  imports: [ChildOne, ChildTwo],
  template: r'''
<child-one #a="one" label="fixed" [aliased]="n" on (changed)="text = $event" (renamed)="n = $event"></child-one>
<child-one #b [label]="text" [on]="n > 1" id="second"></child-one>
<child-two [(value)]="text" [width]="n" [need]="3" (done)="finish()"></child-two>
<child-two [(value)]="state" [need]="n" (valueChange)="finish()"></child-two>
<child-two [(value)]="bag.item" width="4" [need]="state().length"></child-two>
{{ a.label }} {{ b.label }}
''',
)
class ChildrenProbe {
  String text = '';
  int n = 0;
  final state = signal('');
  dynamic bag;
  void finish() {}
}
