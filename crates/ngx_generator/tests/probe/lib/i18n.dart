import 'package:ngx_next/core.dart';

import 'children.dart';
import 'projection.dart';
import 'structural.dart';

@Component(
  selector: 'i18n-probe',
  imports: [CardBox, PlainBox, ShadowBox, ChildTwo, When],
  template: r'''
<p i18n>Hello</p>
<p i18n="site header|An introduction@@intro">Hello {{ name }}, <b class="x">you</b> have <i>{{ n }}</i> `items` \ $&#123;x&#125;</p>
<p i18n="only a description">  spaced
   out &amp; &ngsp; text  </p>
<p i18n="@@custom">{{ name // i18n(ph="the name") }} {{ name }} {{ name }}<br><img src="a.png"></p>
<div i18n><b>1</b><b>2</b><b id="z">3</b><u></u></div>
<div i18n>
  @if (n) { <b>some</b> {{ n }} } @else if (name) { named } @else { none }
  @for (x of xs; track x) { <li>{{ x }}</li> } @empty { empty }
  @switch (n) { @case (1) { one } @default { many } }
  @defer { later } @placeholder { <s>wait</s> }
</div>
<ng-container i18n>in a {{ name }} container<ng-container><b>x</b></ng-container></ng-container>
<ng-template i18n>in a template {{ name }}</ng-template>
<ng-template [when]="n" i18n="@@when">when {{ n }}</ng-template>
<p *when="n" i18n>structural {{ n }}</p>
<div i18n>outer <p *when="n">inner {{ n }}</p> <ng-template [when]="n"><b>b</b></ng-template> <br *when="n"></div>
<a title="Title" i18n-title="a title|for a link@@link" i18n-href href="x" lang="pt">link</a>
<a title="{{ n }} of {{ name }}" i18n-title [attr.lang]="name">two</a>
<a title="{{ n }}" i18n-title="one">one</a>
<a title="{{ n }} {{ n + 1 }} {{ n + 2 }}" i18n-title>three</a>
<svg><text i18n xlink:title="t" i18n-xlink:title>svg <tspan>{{ n }}</tspan></text></svg>
<child-two value="start" i18n-value [need]="1" />
<card-box i18n><h1 class="title">t {{ n }}</h1> text<p ngNonBindable>f</p></card-box>
<card-box i18n-title title="x"><b i18n>inside</b></card-box>
<div i18n><card-box><p head>h</p>rest</card-box><plain-box>lost</plain-box><shadow-box>shadow</shadow-box></div>
<pre i18n>
  pre  {{ n }}
</pre>
''',
)
class I18nProbe {
  String name = '';
  int n = 0;
  List<int> xs = [];
}

@Component(
  selector: 'i18n-box',
  template: '<p i18n>before <ng-content select="b" /> after <ng-content></ng-content></p>',
)
class I18nBox {}

@Component(selector: 'i18n-spaces', template: '<p i18n>  a  <b> b </b> </p>', preserveWhitespaces: true)
class I18nSpaces {}
