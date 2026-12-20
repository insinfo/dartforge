import 'package:ngx_next/core.dart';

@Component(
  selector: 'card-box',
  template: '''
<header><ng-content select="[head], h1.title"></ng-content></header>
<ng-content></ng-content>
<ng-content select="foot-note">default <b>{{ text }}</b></ng-content>
@if (show) { <ng-content select=".late" /> }
''',
)
class CardBox {
  String text = '';
  bool show = true;
}

@Component(selector: 'plain-box', template: '<p>none</p>')
class PlainBox {}

@Component(selector: 'pass-box', imports: [CardBox], template: '<card-box><ng-content /></card-box>')
class PassBox {}

@Component(selector: 'shadow-box', template: '<slot></slot>', encapsulation: ViewEncapsulation.shadowDom)
class ShadowBox {}

@Component(
  selector: 'projection-probe',
  imports: [CardBox, PlainBox, PassBox, ShadowBox],
  template: r'''
<card-box>
  <h1 class="title">t</h1>
  text {{ n }}
  <p head>h</p>
  <ng-container ngProjectAs="foot-note">f</ng-container>
  <div ngProjectAs=".late"><i>late</i></div>
  @if (n) { <p head>if</p> }
  @for (x of xs; track x) { <p class="late">{{ x }}</p> }
  <ng-container head><u>c</u></ng-container>
</card-box>
<card-box></card-box>
<plain-box>lost <b>{{ n }}</b></plain-box>
<pass-box><h1 class="title">through</h1></pass-box>
<shadow-box>in <b>shadow</b></shadow-box>
''',
)
class ProjectionProbe {
  int n = 0;
  List<int> xs = [];
}
