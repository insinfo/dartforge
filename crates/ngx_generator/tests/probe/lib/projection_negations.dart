import 'package:ngx_next/core.dart';

import 'structural.dart';

/// Text, ICU expressions and blocks have no tag name: only a selector made of
/// `:not()` matches them.
@Component(
  selector: 'not-span',
  template: 'a[<ng-content select=":not(span)" />]b[<ng-content select="span" />]',
)
class NotSpan {}

@Component(
  selector: 'not-wild',
  template: '<ng-content select="span" /><ng-content select=":not(b):not([x])" /><ng-content />',
)
class NotWild {}

@Component(selector: 'only-span', template: '<ng-content select="span" />')
class OnlySpan {}

@Component(
  selector: 'not-through',
  imports: [NotSpan],
  template: '<not-span><ng-content /><ng-content select="b" class="c" /></not-span>',
)
class NotThrough {}

@Component(
  selector: 'projection-negations',
  imports: [NotSpan, NotWild, OnlySpan, NotThrough, When],
  template: r'''
<not-span>text <span>span</span>{{ n }}@if (n) { <i>1</i>2 } @else { <span>3</span> }<b>b</b></not-span>
<not-span>@if (n) { <span>one</span> }@for (x of xs; track x) { {{ x }} }@switch (n) { @case (1) { <span>c</span> } }</not-span>
<not-span>@if (n) {} {n, plural, other {icu}}<p *when="n">p</p><ng-template>t</ng-template><ng-container>c</ng-container></not-span>
<not-span i18n>text <span>span</span>{{ n }}{n, plural, other {icu}}<b>b</b></not-span>
<not-span i18n>@if (n) { <span>s</span> } @defer { d }</not-span>
<not-wild>text <span>span</span><b>b</b><i x>i</i>{{ n }}</not-wild>
<not-wild i18n>text <span>span</span><b>b</b><i x>i</i>{{ n }}<ng-container><u>u</u></ng-container></not-wild>
<only-span>text <span>span</span>{{ n }}</only-span>
<only-span i18n>text <span>span</span>{{ n }}</only-span>
<not-span><p ngProjectAs=":not(:not(a))">bad</p><p ngProjectAs="span">as span</p></not-span>
<not-through>text<b>b</b></not-through>
''',
)
class ProjectionNegations {
  int n = 0;
  List<int> xs = [];
}
