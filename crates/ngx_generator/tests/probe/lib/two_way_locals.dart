import 'package:ngx_next/core.dart';

@Directive(selector: '[two]')
class Two {
  @Input()
  Object? two;
  @Output()
  final twoChange = EventEmitter<Object?>();
}

@Component(
  selector: 'two-way-locals',
  imports: [Two],
  schemas: [customElementsSchema],
  template: r'''
    @for (x of signals; track x) { <b [(two)]="x"></b> }
    @let z = s; <b [(two)]="z"></b>
    <b [(two)]="s"></b><b [(two)]="this.s"></b><b [(two)]="d"></b><b [(two)]="d.x"></b>
    <ng-template let-q><b [(two)]="q"></b></ng-template>
    <custom-tag [(value)]="d"></custom-tag>
  ''',
)
class TwoWayLocals {
  final s = signal(1);
  List<WritableSignal<int>> signals = [];
  dynamic d;
}
