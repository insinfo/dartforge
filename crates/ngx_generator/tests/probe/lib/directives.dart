import 'package:ngx_next/core.dart';

const token = InjectionToken<String>('token');

@Directive(
  selector: '[mark], mark-it:not(.off)',
  exportAs: 'mark, other',
  providers: [Provider(token, useValue: 'x')],
)
class Mark implements AfterViewInit {
  Mark(this.element, @Optional() this.host, @Attribute('kind') this.kind);
  final ElementRef element;
  final DirectivesProbe? host;
  final String? kind;

  @Input('mark')
  Object? color;

  void ngAfterViewInit() {}
}

@Directive(selector: 'button[type=submit]')
class Submit {
  final size = input(0);
}

@Component(
  selector: 'directives-probe',
  imports: [Mark, Submit],
  template: '''
<p mark>1</p>
<p mark="red" kind="k">2</p>
<p [mark]="color" #m="mark">{{ m.color }}</p>
<mark-it #o="other">{{ o.color }}</mark-it>
<button type="submit" mark [size]="2">5</button>
<button type="button">6</button>
<ng-container mark>7</ng-container>
<ng-template mark #t>8</ng-template>
''',
)
class DirectivesProbe {
  String color = '';
}
