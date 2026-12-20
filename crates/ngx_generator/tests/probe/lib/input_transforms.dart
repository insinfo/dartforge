import 'package:ngx_next/core.dart';

import 'transforms.dart';

@Component(
  selector: 'transform-kid',
  template: '',
)
class TransformKid implements OnChanges {
  @Input('on', false, booleanAttribute)
  bool enabled = false;

  @Input()
  Object? plain;

  @Input()
  set written(int value) {}

  @Input(null, false, (v) => 'a $v')
  String closure = '';

  final sig = input<int>(0, alias: 'signalled');
  final both = model<int>(0);
  final out = output<int>(alias: 'sent');

  @Output()
  final plainOut = EventEmitter<int>();

  @override
  void ngOnChanges(SimpleChanges changes) {}
}

/// Only has inputs that cannot be read.
@Component(selector: 'write-only', template: '')
class WriteOnly {
  @Input()
  set written(int value) {}
}

@Component(
  selector: 'input-transforms',
  imports: [TransformKid, Upper, Transforms, InheritsTransforms, WriteOnly],
  template: r'''
    <p upper="a" disabled size="3"></p>
    <p [upper]="s" [disabled]="n" [size]="n"></p>
    <p transforms parsed="1" only="2" signal="3"></p>
    <p transforms [parsed]="n" [only]="n" [signal]="n" #t="transforms">{{ t.number }}</p>
    <p inherits-transforms [parsed]="n" [other]="s"></p>
    <p upper transforms [upper]="s" [parsed]="n"></p>
    <transform-kid on [plain]="n" [written]="1" [closure]="s" [signalled]="n" [(both)]="n"></transform-kid>
    <transform-kid upper [on]="n" [disabled]="true" (sent)="n = $event" (plainOut)="n = 1"></transform-kid>
    <write-only [written]="n"></write-only>
    <i *upper="s"></i>
    <ng-container [upper]="s"></ng-container>
  ''',
)
class InputTransforms {
  String s = '';
  int n = 0;
}
