import 'package:ngx_next/core.dart';

@Directive(
  selector: '[a]',
  host: {'class': 'h1 h2', '[class.x]': 'v', 'style': 'color: red', '[style.width.px]': 'v'},
)
class A {
  dynamic v;
}

@Directive(selector: '[b]', host: {'[class]': 'v', '[style]': 'v'})
class B {
  dynamic v;
}

@Directive(selector: '[cls]')
class Cls {
  @Input('class')
  dynamic cls;
  @Input()
  dynamic style;
}

@Directive(selector: '[inh]', host: {'class': 'z', 'style': 'left: 1px', '[class.x]': 'v'})
class Inh extends A {}

@Directive(selector: '[both]', hostDirectives: [A, B])
class Both {}

@Component(
  selector: 'element-styling',
  imports: [A, B, Both, Cls, Inh],
  template: r'''
    <p a></p><p b></p><p both></p><p inh></p>
    <p a class="t" style="left: 1px"></p>
    <p a [class.x]="n" [style.width]="n"></p>
    <p a b [class]="d" [class.z]="n" [style]="d" class="t" style="top: 1px" #r></p>
    <p cls class="t" [class]="d" [style]="d" style="top: 1px"></p>
    <p class="a b" [class.x]="n" style="top: 1px" [style.left.px]="n"></p>
    <ng-container both></ng-container>
    <svg a class="x" [class.y]="n"></svg>
  ''',
)
class ElementStylings {
  int n = 0;
  dynamic d;
}
