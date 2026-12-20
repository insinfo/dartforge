import 'package:ngx_next/core.dart';

@Directive(selector: '[ev]')
class Ev {
  @Output()
  final click = EventEmitter<int>();
  @Output()
  final change = Stream<String>.empty();
  final input = output<int>();
  @Output('focus')
  final f = EventEmitter<String>();
  @Output()
  final custom = EventEmitter<int>();
}

@Directive(selector: '[ev2]')
class Ev2 {
  final click = output<String>();
}

@Directive(
  selector: '[ev3]',
  hostDirectives: [HostDirective(Ev, outputs: ['click: blur', 'custom'])],
)
class Ev3 {}

@Component(
  selector: 'dom-outputs',
  imports: [Ev, Ev2, Ev3],
  template: r'''
    <b ev (click)="g($event)" (change)="g($event)" (input)="g(); n = 3" (focus)="$event" (custom)="g($event)"></b>
    <b ev ev2 (click)="g($event)"></b>
    <b ev3 (blur)="g($event)" (custom)="g($event)"></b>
    <ng-container ev (click)="g($event)"></ng-container>
    @for (x of xs; track this.x) { <b ev (click)="g(x); g(g($event))"></b> }
  ''',
)
class DomOutputs {
  int n = 0;
  int x = 0;
  List<int> xs = [];
  Object? g([Object? x]) => x;
}
