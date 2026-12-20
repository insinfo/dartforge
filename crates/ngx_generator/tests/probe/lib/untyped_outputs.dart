import 'package:ngx_next/core.dart';
import 'untyped_outputs_base.dart';

@Directive(selector: '[ngModel]')
class Model {
  @Input()
  Object? ngModel;
  void ngControlCreate(Object host) {}
}

@Component(
  selector: 'untyped-outputs',
  template: r"""<emitter-cmp (listed)="log($event + 10)" (renamed)="log($event.length)" (click)="log($event)"
    (custom)="log($event + 20)" (untyped)="log($event)" (change)="log($event.length)" (made)="log($event + 30)"
    (missing)="log(1)" (focus)="log($event + 2)" (typed)="log($event + 3)" (emitter)="log($event + 40)"/>
  <emitter-cmp (click)="log(1)" (focus)="log(1); log(2)" (change)="log()"/>
  <i ctl [(value)]="v" (touch)="log($event)"></i><i ctl ngModel="a" (valueChange)="log($event)"></i>""",
  imports: [Emitter, Ctl, Model],
)
class UntypedOutputs {
  Object? v;
  void log([Object? event]) {}
}
